--------------------------- MODULE StopDuringHttp --------------------------
EXTENDS Naturals, TLC
M == INSTANCE ICManagement
H == INSTANCE ICHttpOutcall
IC == INSTANCE ICRules
CONSTANT Fault

\* A controller stops a desk with an outstanding HTTPS GET. The environment
\* chooses whether to restart before delivery and whether its callback traps.
\* As in the installed probe, no stop timeout occurs in these short runs.
VARIABLES step, target, cancel, trap, marker, during, outcome
vars == <<step, target, cancel, trap, marker, during, outcome>>
Routes == [key \in {"desk"} |-> "app"]
Manage(s, who, id, method, now) ==
    M!Apply(s, Routes, "ingress", who, M!Request(id, method, "desk", 0), now, 5)
Results(replies, id) == {r.result : r \in {r \in replies : r.id = id}}

\* Symbolic costs and committee size. The installed mock supplies the
\* successful outcome directly. No claim about real node participation.
Ticket == H!Begin(H!Request("GET", 24, 1024), H!Subnet(4, 3), 10)
Answer == H!Decide(Ticket, [i \in Ticket.nodes |-> "ok"], 1, "ready")
NoCleanup(old) == old

Init ==
    /\ step = "idle"
    /\ target = M!Target("desk", "app", M!Policy({"owner"}, {}, {}, FALSE), 0)
    /\ marker = 0 /\ during = "" /\ outcome = {}
    /\ cancel \in BOOLEAN /\ trap \in BOOLEAN

Send ==
    LET denied == Manage(target, "other", 0, "stop_canister", 0)
    IN /\ step = "idle"
       /\ Results(denied.replies, 0) = {"denied"} /\ denied.state = target
       /\ M!AcceptsCalls(target) /\ IC!Dispatched(TRUE, 0, TRUE, TRUE) /\ Ticket.admitted
       /\ marker' = IC!Commit(marker, 1, TRUE, TRUE)
       /\ step' = "sent"
       /\ UNCHANGED <<target, cancel, trap, during, outcome>>

Stop ==
    LET request == Manage(target, "owner", 1, "stop_canister", 0)
        busy == IF Fault = "DropOutstanding" THEN {} ELSE {1}
        end == M!EndRound(request.state, busy, busy, 1)
    IN /\ step = "sent" /\ request.replies = {}
       /\ target' = end.state
       /\ step' = "stopping"
       /\ UNCHANGED <<cancel, trap, marker, during, outcome>>

Choose ==
    LET start == Manage(target, "owner", 2, "start_canister", 1)
    IN /\ step = "stopping"
       /\ target' = IF cancel THEN start.state ELSE target
       /\ during' = target'.phase
       /\ outcome' = IF cancel /\ Fault # "LoseCancellation" THEN Results(start.replies, 1) ELSE {}
       /\ step' = "waiting"
       /\ UNCHANGED <<cancel, trap, marker>>

Deliver ==
    LET run == Fault # "BlockResponse" \/ M!AcceptsCalls(target)
        end == M!EndRound(target, {}, {}, 2)
    IN /\ step = "waiting" /\ Answer = "ok"
       /\ marker' = IC!HandleResponse(marker, 2, NoCleanup, run,
                                       ~trap \/ Fault = "KeepTrappedWrite", FALSE)
       /\ target' = end.state
       /\ outcome' = outcome \cup Results(end.replies, 1)
       /\ step' = "finished"
       /\ UNCHANGED <<cancel, trap, during>>

Next == Send \/ Stop \/ Choose \/ Deliver \/ (step = "finished" /\ UNCHANGED vars)
Drains == step = "stopping" => target.phase = "stopping" /\ target.pending # {} /\ ~M!AcceptsCalls(target)
Resolved == step = "finished" =>
    /\ outcome = {IF cancel THEN "cancelled" ELSE "ok"}
    /\ target.phase = IF cancel THEN "running" ELSE "stopped"
    /\ target.pending = {}
CallbackWrite == step = "finished" => marker = (IF trap THEN 1 ELSE 2)
NeverDrained == ~(step = "finished" /\ ~cancel /\ ~trap)
NeverCancelled == ~(step = "finished" /\ cancel /\ ~trap)
NeverTrapStop == ~(step = "finished" /\ ~cancel /\ trap)
NeverTrapRestart == ~(step = "finished" /\ cancel /\ trap)

\* Compare observable projections only. A successful start after a completed
\* stop permits the probe to read the marker without writing it.
Trace == step # "finished" \/ PrintT(<<"DESK", cancel, trap, during, target.phase, marker>>)
=============================================================================
