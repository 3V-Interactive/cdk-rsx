--------------------------- MODULE ProvisionDesk ---------------------------
EXTENDS Naturals, Sequences, FiniteSets
P == INSTANCE ICProvision
M == INSTANCE ICManagement
IC == INSTANCE ICRules
CONSTANT Fault
VARIABLES phase, mode, fleet, book, evidence, log
vars == <<phase, mode, fleet, book, evidence, log>>

Paid == P!Subnet("app", {}, 2)
Free == P!Subnet("app", {"admin"}, 0)
Default == P!Settings({}, {})
\* Duplicates count towards the vector limit even though rights form a set.
TooLong == {[i \in 1..11 |-> "dao"]}
Factories == {"normal", "joint", "delegate", "empty", "overflow", "poor", "remote", "admin", "guest"}
Init ==
    /\ phase = "start" /\ mode \in Factories /\ fleet = P!Empty
    /\ book = {} /\ evidence = "none" /\ log = [result |-> ""]

Provision ==
    /\ phase = "start"
    /\ LET ingress == mode \in {"admin", "guest"}
           sender == IF ingress THEN mode ELSE "factory"
           origin == IF ingress THEN "ingress" ELSE IF mode = "remote" THEN "remote" ELSE "local"
           owners == CASE mode = "overflow" -> TooLong
                       [] mode = "empty" -> {<<>>}
                       [] mode = "joint" -> {<<"factory", "dao">>}
                       [] mode \in {"delegate", "admin"} -> {<<"dao">>}
                       [] OTHER -> {}
           p == P!Settings(IF Fault = "EmptyDefaults" /\ mode = "empty" THEN {} ELSE owners, {})
           r == P!Create(fleet, IF ingress THEN Free ELSE Paid, origin, sender, "child",
                         IF ingress THEN 0 ELSE IF mode = "poor" THEN 1 ELSE 12,
                         p, IF ingress THEN 0 ELSE 1, TRUE)
       IN /\ phase' = IF r.outcome = "ok" THEN "created" ELSE "refused"
          /\ fleet' = r.state
          /\ log' = [result |-> r.outcome, refund |-> r.refund, fee |-> r.fee]
    /\ UNCHANGED <<mode, book, evidence>>

\* Creation has committed. A trapping factory callback can lose the ID.
\* The second creation in the fault uses exactly the same arguments.
Observe(trap) ==
    /\ phase = "created" /\ (trap => mode = "normal")
    /\ book' = IC!Commit(book, {"child"}, ~trap, TRUE)
    /\ phase' = IF trap THEN "unknown" ELSE "ready"
    /\ UNCHANGED <<mode, fleet, log, evidence>>
Resolve(proof) ==
    /\ phase = "unknown"
    /\ LET matched == proof = "bound" \/ Fault = "TrustId"
       IN /\ book' = IF matched THEN {"child"} ELSE {}
          /\ phase' = IF matched THEN "ready" ELSE "held"
    /\ evidence' = proof
    /\ fleet' = IF Fault = "BlindCreate"
                THEN P!Create(fleet, Paid, "local", "factory", "retry", 12, Default, 1, TRUE).state
                ELSE fleet
    /\ UNCHANGED <<mode, log>>

\* Try to transfer control, drop it, or change only the allocation.
\* The subnet admin that created on behalf of dao cannot change settings.
Changes == {"transfer", "drop", "compute", "full", "invalid"}
Change(op) ==
    /\ phase = "ready"
    /\ LET caller == IF mode = "admin" THEN "admin" ELSE "factory"
           who == IF Fault = "AdminSettings" /\ mode = "admin" THEN "dao" ELSE caller
           patch == P!Settings(CASE op = "compute" /\ Fault = "ResetOmitted" -> {<<"factory">>}
                                 [] op = "compute" -> {}
                                 [] op = "drop" -> {<<>>}
                                 [] op = "invalid" -> TooLong
                                 [] OTHER -> {<<"dao">>}, {25})
           r == P!Update(fleet, "child", who, 0, patch, 0, op # "full")
       IN /\ fleet' = IF Fault = "Partial" /\ mode = "normal" /\ op = "full"
                      THEN [r.state EXCEPT !.live["child"].compute = 25] ELSE r.state
          /\ log' = [op |-> op, result |-> r.outcome, bump |-> r.bump, before |-> fleet]
    /\ phase' = "changed" /\ UNCHANGED <<mode, book, evidence>>

Stale ==
    /\ phase = "changed" /\ mode = "normal" /\ log.op = "transfer"
    /\ LET sender == IF Fault = "StaleAuthority" THEN "dao" ELSE "factory"
           r == P!Update(fleet, "child", sender, 1, P!Settings({<<"factory">>}, {}), 0, TRUE)
       IN /\ fleet' = r.state /\ log' = [result |-> r.outcome, refund |-> r.refund]
    /\ phase' = "stale" /\ UNCHANGED <<mode, book, evidence>>

Stop(sender) ==
    /\ phase = "changed"
    /\ LET target == fleet.live["child"].target
           routes == [i \in {"child"} |-> "app"]
           request == M!Request(1, "stop_canister", "child", 0)
           kind == IF sender = "admin" THEN "ingress" ELSE "canister"
           stop == M!Apply(target, routes, kind, sender, request, 0, 3)
           done == M!EndRound(stop.state, {}, {}, 1)
       IN /\ done.state.phase = "stopped"
          /\ fleet' = [fleet EXCEPT !.live["child"].target = done.state]
    /\ phase' = "stopped" /\ UNCHANGED <<mode, book, evidence, log>>

Delete(sender, queued) ==
    /\ phase \in {"changed", "stopped"}
    /\ LET target == fleet.live["child"].target
           canDelete == sender \in target.policy.controllers \/ (mode = "admin" /\ sender = "admin")
           ready == phase = "stopped" /\ ~queued
           r == P!Delete(fleet, "child", sender, 0, ~queued \/ Fault = "IgnoreQueue")
       IN /\ fleet' = r.state
          /\ log' = [result |-> r.outcome, allowed |-> canDelete, ready |-> ready,
                     queued |-> queued, stopped |-> phase = "stopped", before |-> fleet,
                     refund |-> IF Fault = "PayDeleter" THEN r.discarded ELSE r.refund,
                     discarded |-> r.discarded, sender |-> sender]
    /\ phase' = "removed" /\ UNCHANGED <<mode, book, evidence>>

Next ==
    \/ Provision \/ (\E trap \in BOOLEAN : Observe(trap))
    \/ \E proof \in {"bound", "unrelated"} : Resolve(proof)
    \/ \E op \in Changes : Change(op)
    \/ Stale
    \/ \E sender \in {"factory", "dao", "admin"} : Stop(sender) \/ (\E q \in BOOLEAN : Delete(sender, q))
    \/ /\ phase \in {"held", "refused", "removed", "stale"} /\ UNCHANGED vars

Dispatch ==
    /\ \A p \in {"Spec", "Replica"} : P!Dispatch(p, {4}, 4) = "send" /\ P!Dispatch(p, {}, 4) = "send"
    /\ P!Dispatch("Spec", {3}, 4) = "rollback" /\ P!Dispatch("Replica", {3}, 4) = "reject"
Created == phase \in {"refused", "created"} =>
    /\ (phase = "refused") = (mode \in {"poor", "guest", "overflow", "remote"})
    /\ IF phase = "refused" THEN
           /\ fleet = P!Empty /\ log.fee = 0
           /\ log.refund = CASE mode = "poor" -> 1 [] mode = "guest" -> 0 [] OTHER -> 12
       ELSE LET child == fleet.live["child"]
            IN /\ child.target.phase = "running" /\ log.refund = 0
               /\ child.target.policy.controllers = CASE mode = "empty" -> {}
                                                      [] mode = "normal" -> {"factory"}
                                                      [] mode = "joint" -> {"factory", "dao"}
                                                      [] OTHER -> {"dao"}
               /\ <<log.fee, child.target.balance, child.reserved>> =
                  IF mode = "admin" THEN <<0,0,0>> ELSE <<2,9,1>>
OneChild == Cardinality(fleet.used) <= 1
Recorded == (evidence = "unrelated" => book = {}) /\ (phase = "unknown" => book = {})
Settings == phase = "changed" =>
    LET ok == mode \in {"normal", "joint"} /\ log.op \notin {"invalid", "full"}
    IN /\ (log.result = "ok") = ok /\ log.bump = ok
       /\ IF ~ok THEN fleet = log.before
          ELSE /\ fleet.live["child"].compute = 25
               /\ fleet.live["child"].target.policy.controllers =
                  CASE log.op = "compute" -> log.before.live["child"].target.policy.controllers
                    [] log.op = "drop" -> {} [] OTHER -> {"dao"}
Revoked == phase = "stale" =>
    /\ log.result = "denied" /\ log.refund = 1 /\ fleet.live["child"].target.policy.controllers = {"dao"}
Deletion == phase = "removed" =>
    /\ (log.result = "ok") = (log.allowed /\ log.ready) /\ log.refund = 0
    /\ IF log.result = "ok"
       THEN /\ DOMAIN fleet.live = {} /\ ~P!Fresh(fleet, "child") /\ P!Fresh(fleet, "retry")
            /\ log.discarded = IF mode = "admin" THEN 0 ELSE 10
       ELSE fleet = log.before /\ log.discarded = 0

NeverLost == ~(phase = "unknown" /\ DOMAIN fleet.live = {"child"} /\ book = {})
NeverResolved == ~(phase = "ready" /\ evidence = "bound" /\ book = {"child"})
NeverHeld == ~(phase = "held" /\ book = {})
NeverDelegate == ~(phase = "changed" /\ mode = "delegate" /\ log.result = "denied")
NeverJoint == ~(phase = "changed" /\ log.op = "compute" /\ mode = "joint" /\ log.result = "ok")
NeverDropped == ~(phase = "changed" /\ log.op = "drop" /\ log.result = "ok"
                   /\ fleet.live["child"].target.policy.controllers = {})
NeverRevoked == ~(phase = "stale" /\ log.result = "denied")
NeverAtomic == ~(phase = "changed" /\ log.result = "resources")
NeverLong == ~(phase = "refused" /\ mode = "overflow" /\ log.result = "settings")
NeverQueued == ~(phase = "removed" /\ log.stopped /\ log.queued /\ log.result = "busy")
NeverAdmin == ~(phase = "removed" /\ log.sender = "admin" /\ log.result = "ok")
NeverDiscard == ~(phase = "removed" /\ log.result = "ok" /\ log.discarded = 10)
============================================================================
