--------------------------- MODULE ResourceDesk ----------------------------
EXTENDS Naturals, TLC
R == INSTANCE ICResources
M == INSTANCE ICManagement
CONSTANT Fault
VARIABLES profile, s, step, funded, lost, reason, delivery, effects, check
vars == <<profile, s, step, funded, lost, reason, delivery, effects, check>>

\* An order desk awaits a guaranteed response. Its peer has made a
\* final payment decision. The initial main balance excludes the prepaid
\* callback. A separate sponsor can deposit ten units exactly once.
Target == M!Target("desk", "north", M!Policy({"ops"}, {}, {"viewer"}, FALSE), 5)
Customer == {[id |-> "buyer", refund |-> 2]}
Initial == R!Live(Target, 3, 5, "order7", {"backup"}, Customer, {"peer"})
Limit == 6
Init ==
    /\ profile \in {"Spec", "Replica"} /\ s = Initial /\ step = "start"
    /\ funded = "none" /\ lost = FALSE /\ reason = "" /\ delivery = ""
    /\ effects \in {0, 1} /\ check = ""

\* A spec debit may exhaust both balances, enabling a separate AtZero.
\* The replica uninstalls immediately on a shortfall at billing.
Bill(n) ==
    LET total == R!Total(s)
        amount == IF profile = "Spec" /\ n > total THEN total ELSE n
        due == IF Fault = "EraseFrozen" /\ n = 3 THEN total + 1 ELSE amount
        r == R!Charge(s, due)
        gone == profile = "Replica" /\ n > total
        left == IF n >= total THEN 0 ELSE total - n
        reserve == IF n >= 3 THEN 0 ELSE 3 - n
        ok == /\ r.state.reserved = reserve /\ r.state.target.balance + reserve = left
              /\ r.rejected = (IF gone THEN Customer ELSE {})
              /\ r.kind = (IF gone THEN "depleted" ELSE "paid")
    IN /\ step = "start" /\ step' = "ready"
       /\ s' = CASE Fault = "SpendMain" /\ n = 1 -> [s EXCEPT !.target.balance = @ - 1]
                 [] Fault = "KeepBackup" /\ gone -> [r.state EXCEPT !.snapshots = s.snapshots]
                 [] OTHER -> r.state
       /\ lost' = gone /\ reason' = r.kind
       /\ check' = IF ok /\ s'.reserved = reserve THEN "" ELSE "billing"
       /\ UNCHANGED <<profile, funded, delivery, effects>>

Deplete ==
    /\ step = "ready" /\ profile = "Spec" /\ R!Installed(s) /\ R!Total(s) = 0
    /\ LET r == R!AtZero(s)
       IN /\ s' = r.state /\ lost' = TRUE /\ reason' = r.kind
          /\ check' = IF r.rejected = Customer THEN "" ELSE "billing"
    /\ UNCHANGED <<profile, step, funded, delivery, effects>>

Manual(actor) ==
    LET who == IF Fault = "TrustViewer" /\ actor = "viewer" THEN "ops" ELSE actor
        r == R!Uninstall(s, who, profile, "governance")
        allowed == actor = "ops" \/ (actor = "governance" /\ profile = "Replica")
        ok == /\ r.rejected = (IF allowed THEN Customer ELSE {})
              /\ r.kind = (IF allowed THEN "uninstalled" ELSE "denied")
              /\ r.state.target = s.target /\ r.state.reserved = 3
    IN /\ step = "start" /\ step' = "ready"
       /\ s' = r.state /\ lost' = allowed /\ reason' = actor
       /\ check' = IF ok THEN "" ELSE "authority"
       /\ UNCHANGED <<profile, funded, delivery, effects>>

Fund ==
    LET q == M!Request(1, "deposit_cycles", "desk", 10)
        r == M!Apply(s.target, ("desk" :> "north"), "canister", "sponsor", q, 0, 0)
    IN /\ step \in {"start", "ready"} /\ funded = "none"
       /\ funded' = IF step = "start" THEN "before" ELSE IF lost THEN "late"
                    ELSE IF R!Frozen(s, Limit) THEN "thaw" ELSE "after"
       /\ s' = [s EXCEPT !.target = r.state,
                     !.image = IF Fault = "Revive" /\ lost THEN Initial.image ELSE @]
       /\ check' = IF s'.target.balance = s.target.balance + 10 THEN "" ELSE "billing"
       /\ UNCHANGED <<profile, step, lost, reason, delivery, effects>>

\* An explicit successful fresh install preserves deleted callback IDs.
\* Project no other changes or installation fees in this fixture.
Fresh ==
    /\ step = "ready" /\ lost /\ funded # "none" /\ step' = "fresh"
    /\ s' = [s EXCEPT !.image = <<"emptyDesk">>,
                      !.deleted = IF Fault = "ForgetDeleted" THEN {} ELSE @]
    /\ UNCHANGED <<profile, funded, lost, reason, delivery, effects, check>>

Deliver(cost) ==
    LET r == R!Receive(s, "peer", IF Fault = "DropRefund" THEN 0 ELSE 1, 2, cost, 1)
        cash == s.target.balance + 1 + 2
        run == ~lost /\ cash >= cost
        frozen == run /\ R!Frozen(s, Limit) /\ cash - cost + s.reserved < Limit
        actual == IF Fault = "BlockFrozen" /\ run /\ R!Frozen(s, Limit) THEN "shortfall" ELSE r.kind
        ok == /\ actual = (IF lost THEN "deleted" ELSE IF run THEN "run" ELSE "shortfall")
              /\ r.state.target.balance = cash - (IF run THEN cost ELSE 1)
              /\ r.state.callbacks = {} /\ r.state.reserved = s.reserved
    IN /\ step \in {"ready", "fresh"} /\ step' = "end" /\ s' = r.state
       /\ delivery' = IF step = "fresh" THEN "newCode" ELSE IF frozen THEN "frozen" ELSE actual
       /\ check' = IF ok THEN "" ELSE "response"
       /\ UNCHANGED <<profile, funded, reason, lost, effects>>

\* After reinstall a client resubmits the same order. No local record
\* survives to tell the desk whether the peer charged. Require external
\* reconciliation before allowing any additional non-idempotent effect.
Resubmit(unpaid) ==
    /\ step = "fresh" /\ step' = "end"
    /\ unpaid => effects = 0
    /\ effects' = IF unpaid \/ Fault = "RetryLost" THEN effects + 1 ELSE effects
    /\ delivery' = IF unpaid THEN "retry" ELSE "held"
    /\ UNCHANGED <<s, profile, funded, reason, lost, check>>

Probe ==
    LET quoted == IF Fault = "SpendReserve" THEN R!Total(s) ELSE R!Liquid(s, Limit)
        canPay == R!Installed(s) /\ quoted >= 2
    IN /\ step = "ready" /\ step' = "end"
       /\ check' = IF canPay = R!CanStart(s, Limit, 2) THEN "" ELSE "admission"
       /\ UNCHANGED <<s, profile, funded, reason, lost, delivery, effects>>

\* Independent allocation probe in an executing turn. A response may
\* finish frozen. Both paths still have to fund the new reservation.
Grow(amount, response) ==
    LET limit == 9
        input == IF Fault = "NoCap" /\ response /\ amount = 3 THEN [s EXCEPT !.cap = 7] ELSE s
        r == R!Grow(input, amount, limit, response \/ Fault = "SkipFloor")
        ok == /\ r.ok = (amount = 2 /\ response)
              /\ IF r.ok THEN r.state.reserved = 5 /\ r.state.target.balance = 3
                 ELSE r.state = s
    IN /\ step = "start" /\ funded = "none" /\ step' = "growth" /\ s' = r.state
       /\ reason' = IF r.ok THEN "reserved" ELSE IF response THEN "cap" ELSE "frozen"
       /\ check' = IF ok THEN "" ELSE "growth"
       /\ UNCHANGED <<profile, funded, lost, delivery, effects>>

\* The callback doubles the heap without changing the configured limit.
\* Hold the unrelated resource gates open and recheck the next update.
Heap ==
    LET page == 65536
        allowed == R!HeapAllowed(IF Fault = "CapCallback" THEN "U" ELSE "Ry", 2*page, page)
        used == IF allowed THEN 2*page ELSE page
        ok == /\ allowed /\ R!HeapAllowed("U", page, page)
              /\ ~R!HeapAllowed("U", IF Fault = "StaleHeap" THEN page ELSE used, page)
              /\ R!HeapAllowed("U", used, 0) /\ R!HeapAllowed("U", used, 2*page)
              /\ \A m \in {"G","T","RQ","NRQ","CQ","F","Rt","C"} : R!HeapAllowed(m, used, page)
              /\ ~R!HeapAllowed("I", used, page)
    IN /\ step = "start" /\ funded = "none" /\ step' = "growth"
       /\ check' = IF ok THEN "" ELSE "growth"
       /\ reason' = "callbackGrowth"
       /\ UNCHANGED <<profile, s, funded, lost, delivery, effects>>

Next ==
    \/ \E n \in {1, 2, 3, 7, 8, 9} : Bill(n)
    \/ \E actor \in {"ops", "viewer", "governance"} : Manual(actor)
    \/ Deplete \/ Fund \/ Fresh \/ Probe \/ Heap
    \/ \E unpaid \in BOOLEAN : Resubmit(unpaid)
    \/ \E cost \in {2, 5} : Deliver(cost)
    \/ \E amount \in {2, 3}, response \in BOOLEAN : Grow(amount, response)
    \/ step \in {"end", "growth"} /\ UNCHANGED vars

Accounting == check # "billing"
Authority == check # "authority"
Growth == check # "growth"
Response == check # "response"
Integrity ==
    /\ (lost => s.image \in {<<>>, <<"emptyDesk">>} /\ s.unanswered = {})
    /\ (~lost => s.image = Initial.image)
    /\ s.snapshots = (IF reason = "depleted" THEN {} ELSE Initial.snapshots)
Once == effects <= 1
Admission ==
    /\ check # "admission" /\ R!Liquid(s, Limit) <= s.target.balance
    /\ R!Frozen(s, Limit) = (R!Total(s) < Limit)
    /\ R!CanStart(s, Limit, 2) = (s.image # <<>> /\ s.target.balance >= 2 /\ R!Total(s) >= 8)

NeverEdge == ~(step = "ready" /\ R!Total(s) = 6 /\ R!Liquid(s, Limit) = 0 /\ ~R!Frozen(s, Limit))
NeverThaw == ~(step = "ready" /\ funded = "thaw" /\ R!CanStart(s, Limit, 2))
NeverSaved == ~(step = "ready" /\ funded = "before" /\ R!Total(s) = 9 /\ R!Installed(s))
NeverLost == ~(step = "ready" /\ reason = "depleted" /\ funded = "late" /\ R!Total(s) = 10)
NeverZero == ~(step = "ready" /\ profile = "Replica" /\ R!Total(s) = 0 /\ R!Installed(s))
NeverGov == ~(step = "ready" /\ reason = "governance" /\ lost)
NeverCallback == delivery # "frozen"
NeverShortfall == delivery # "shortfall"
NeverRetired == delivery # "newCode"
NeverSafeRetry == ~(delivery = "retry" /\ effects = 1)
NeverReserved == reason # "reserved"
NeverCap == reason # "cap"
NeverGrowth == ~(reason = "callbackGrowth" /\ check = "")
============================================================================
