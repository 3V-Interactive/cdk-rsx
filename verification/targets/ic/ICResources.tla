---------------------------- MODULE ICResources ----------------------------
EXTENDS Naturals, TLC
LOCAL M == INSTANCE ICManagement
LOCAL API == INSTANCE ICSystemAPI

\* target is an ICManagement target with its MAIN balance. image projects
\* all state lost on uninstall (code, heap, stable, certified data, timer,
\* chunks and logs). snapshots and callback IDs are sets. unanswered
\* contains only contexts owed an answer, each with its remaining refund.
Live(target, reserved, cap, image, snapshots, unanswered, callbacks) ==
    IF Assert(target.balance \in Nat /\ reserved \in 0..cap, "Invalid resource balances")
    THEN [target |-> target, reserved |-> reserved, cap |-> cap, image |-> <<image>>,
          snapshots |-> snapshots, unanswered |-> unanswered, callbacks |-> callbacks,
          deleted |-> {}]
    ELSE target
Installed(s) == s.image # <<>>
Total(s) == s.target.balance + s.reserved
LOCAL Sub(a, b) == IF a > b THEN a - b ELSE 0

\* Supply actual resource quotes in a consistent unit. limit is the gross
\* freezing limit, before deducting reserves. Frozen distinguishes a
\* deficit from exact coverage even when both report zero liquid cycles.
Frozen(s, limit) == Total(s) < limit
Liquid(s, limit) == Sub(s.target.balance, Sub(limit, s.reserved))
CanStart(s, limit, prepay) ==
    /\ Installed(s) /\ M!AcceptsCalls(s.target) /\ ~Frozen(s, limit)
    /\ prepay \in 0..Liquid(s, limit)

\* Independent replica heap gate. At update entry use the current heap,
\* and at Wasm growth check the proposed size. Both values are bytes.
\* A zero setting disables only this gate. Other availability, allocation
\* and cycle checks still apply to callbacks, system tasks and queries.
HeapAllowed(mode, used, limit) ==
    IF Assert(mode \in API!Contexts /\ used \in Nat /\ limit \in Nat, "Invalid heap check")
    THEN mode \notin {"s","I","U"} \/ limit = 0 \/ used <= limit ELSE FALSE

\* Resource gate at growth, after other debits. Response execution
\* bypasses the freezing test, never the main balance or reservation cap.
\* If this fails, roll back the enclosing application turn as well.
Grow(s, amount, newLimit, response) ==
    LET ok == /\ Installed(s) /\ amount \in 0..s.target.balance
              /\ s.reserved + amount <= s.cap
              /\ response \/ ~Frozen(s, newLimit)
    IN [ok |-> ok, state |-> IF ok THEN [s EXCEPT !.target.balance = @ - amount,
                                                   !.reserved = @ + amount] ELSE s]

\* Keep callbacks until delivery. A deleted context prevents invoking
\* even newly installed code. "depleted" also means release allocations,
\* clear recent history and drop all snapshots. The caller handles version
\* increments, history bookkeeping and delivery of synthetic rejects.
LOCAL Result(s, kind, rejected) == [state |-> s, kind |-> kind, rejected |-> rejected]
LOCAL Remove(s, depleted) ==
    LET empty == [s EXCEPT !.image = <<>>, !.unanswered = {}, !.deleted = s.callbacks,
                           !.snapshots = IF depleted THEN {} ELSE @]
    IN Result(empty, IF depleted THEN "depleted" ELSE "uninstalled", s.unanswered)

\* Already routed and otherwise admissible uninstall_code. Supply the
\* authenticated actor and the fixed governance principal independently.
Uninstall(s, who, profile, governance) ==
    LET allowed == M!CanManage(s.target, who) \/ (profile = "Replica" /\ who = governance)
    IN IF Assert(profile \in {"Spec", "Replica"}, "Unknown uninstall profile") /\ allowed
       THEN Remove(s, FALSE) ELSE Result(s, "denied", {})

\* Successful resource payments draw reserves first. The reviewed replica
\* runs this at an eligible billing round. An unaffordable bill uninstalls
\* and burns the remainder. Exact payment may leave both balances zero.
Charge(s, due) ==
    LET paid == [s EXCEPT !.reserved = Sub(@, due),
                         !.target.balance = Sub(@, Sub(due, s.reserved))]
    IN IF Assert(due \in Nat, "Invalid resource bill") /\ due <= Total(s)
       THEN Result(paid, "paid", {}) ELSE Remove(paid, TRUE)

\* In the abstract rules depletion and uninstallation can be separate
\* steps. Drain with Charge(s, n) for n <= Total(s), then allow this at 0.
AtZero(s) ==
    IF Assert(Total(s) = 0, "Depletion requires both balances zero")
    THEN Remove(s, TRUE) ELSE Result(s, "invalid", {})

\* Guaranteed response, no paused execution. credit includes returned
\* attachment and unused transmission allowance. Compare current and
\* prepaid execution quotes AFTER that credit, without the freezing floor.
\* "run" is entry only. Settle unused execution and commit or roll back
\* the application separately. Skips retain at most the fixed message fee.
Receive(s, id, credit, prepaid, required, fee) ==
    LET cash == s.target.balance + credit + prepaid
        skip == id \in s.deleted \/ ~Installed(s)
        run == ~skip /\ cash >= required
        cost == IF run THEN required ELSE IF prepaid > fee THEN fee ELSE prepaid
        next == [s EXCEPT !.callbacks = @ \ {id}, !.deleted = @ \ {id},
                         !.target.balance = cash - cost]
    IN IF Assert(id \in s.callbacks /\ {credit, prepaid, required, fee} \subseteq Nat,
                 "Unknown callback or invalid response costs")
       THEN [state |-> next, kind |-> IF skip THEN "deleted" ELSE IF run THEN "run" ELSE "shortfall"]
       ELSE s
============================================================================
