--------------------------- MODULE ICManagement ---------------------------
EXTENDS Naturals, TLC

\* A single managed target. Pass the currently effective subnet admins
\* (often {}), status visibility viewers and public status flag. Project
\* only the lifecycle and attached cycles, ignoring fees and other spending.
Address == "aaaaa-aa"
Policy(controllers, admins, viewers, public) ==
    [controllers |-> controllers, admins |-> admins, viewers |-> viewers, public |-> public]
Target(id, subnet, policy, balance) ==
    [id |-> id, subnet |-> subnet, policy |-> policy, balance |-> balance,
     phase |-> "running", pending |-> {}]

\* Use fresh call IDs per sender. The caller supplies authenticated kind
\* and sender separately. Assume a decoded payload, a funded execution
\* and an active subnet. Routes map effective target IDs to subnets.
Request(id, method, target, amount) ==
    [id |-> id, method |-> method, target |-> target, amount |-> amount, to |-> Address]
RoutesTo(s, routes, r) ==
    /\ r.to = Address /\ r.target = s.id
    /\ r.target \in DOMAIN routes /\ routes[r.target] = s.subnet

AcceptsCalls(s) == s.phase = "running"
CanManage(s, sender) == sender \in s.policy.controllers \cup s.policy.admins
CanRead(s, sender) ==
    CanManage(s, sender) \/ sender = s.id \/ s.policy.public \/ sender \in s.policy.viewers

LOCAL Reply(id, sender, result, refund, status) ==
    [id |-> id, sender |-> sender, result |-> result, refund |-> refund, status |-> status]
LOCAL Resolve(waiters, outcome) ==
    {Reply(w.id, w.sender, outcome, w.refund, "") : w \in waiters}
LOCAL Step(state, replies) == [state |-> state, replies |-> replies]

\* Replies here are produced by management. Delivery, caller timeouts,
\* callback traps and access to a potentially stale snapshot are separate.
\* A denied ingress represents failed admission with zero attachment.
\* Pass the target selected by the payload. A different target could
\* receive an effect, so a model wiring mistake must stop the search.
Apply(s, routes, kind, sender, r, now, timeout) ==
    LET answer(result) == Reply(r.id, sender, result, r.amount, "")
        fail(result) == Step(s, {answer(result)})
        valid == /\ r.method \in {"stop_canister", "start_canister", "canister_status", "deposit_cycles"}
                 /\ kind \in {"ingress", "canister"} /\ (kind = "ingress" => r.amount = 0)
                 /\ r.amount \in Nat /\ now \in Nat /\ timeout \in Nat
                 /\ \A w \in s.pending : w.id # r.id \/ w.sender # sender
    IN IF ~Assert(valid, "Unsupported management input or duplicate pending call") THEN fail("invalid")
       ELSE IF ~Assert(r.to = Address /\ r.target = s.id /\
                       (r.target \in DOMAIN routes => routes[r.target] = s.subnet),
                       "Management request and selected target disagree") THEN fail("invalid")
       ELSE IF kind = "ingress" /\ r.method = "deposit_cycles" THEN fail("ingressDenied")
       ELSE IF ~RoutesTo(s, routes, r) THEN fail("unrouted")
       ELSE IF r.method = "deposit_cycles" THEN
           Step([s EXCEPT !.balance = @ + r.amount], {Reply(r.id, sender, "ok", 0, "")})
       ELSE IF r.method = "canister_status" THEN
           IF CanRead(s, sender) THEN Step(s, {Reply(r.id, sender, "ok", r.amount, s.phase)})
           ELSE fail("denied")
       ELSE IF ~CanManage(s, sender) THEN fail("denied")
       ELSE IF r.method = "start_canister" THEN
           Step([s EXCEPT !.phase = "running", !.pending = {}],
                {answer("ok")} \cup Resolve(s.pending, "cancelled"))
       ELSE IF s.phase = "stopped" THEN Step(s, {answer("ok")})
       ELSE LET waiter == [id |-> r.id, sender |-> sender, refund |-> r.amount, deadline |-> now + timeout]
            IN Step([s EXCEPT !.phase = "stopping", !.pending = @ \cup {waiter}], {})

\* Supply both sets of open target work after response processing.
\* The reviewed replica checks readiness before expiring individual
\* management waiters. Even the last timeout leaves the target stopping.
EndRound(s, contexts, callbacks, now) ==
    IF s.phase # "stopping" THEN Step(s, {})
    ELSE IF contexts = {} /\ callbacks = {} THEN
        Step([s EXCEPT !.phase = "stopped", !.pending = {}], Resolve(s.pending, "ok"))
    ELSE LET expired == {w \in s.pending : now >= w.deadline}
         IN Step([s EXCEPT !.pending = @ \ expired], Resolve(expired, "timeout"))
==========================================================================
