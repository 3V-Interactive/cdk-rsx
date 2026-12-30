-------------------------- MODULE ICSystemTasks --------------------------
EXTENDS Naturals, TLC
LOCAL IC == INSTANCE ICRules

\* One canister. The timer belongs to the canister, not to an individual
\* job. Keep the durable job queue in application state. Zero cancels.
New == [timer |-> 0, hook |-> "normal"]
SetTimer(s, deadline) ==
    IF Assert(deadline \in Nat, "Expected a natural timestamp")
    THEN [previous |-> s.timer, state |-> [s EXCEPT !.timer = deadline]]
    ELSE s
Due(s, now) == s.timer # 0 /\ now >= s.timer

\* Refresh after applying execution results, even on rollback or no
\* growth, and after settings changes. Give the effective heap
\* limit in bytes used for hook comparison. A zero input is a literal
\* limit here, not the growth policy's "unlimited" convention.
Refresh(s, limit, used, threshold) ==
    LET low == limit < used + threshold
    IN IF Assert({limit, used, threshold} \subseteq Nat, "Invalid heap size")
       THEN [s EXCEPT !.hook = IF ~low THEN "normal" ELSE IF @ = "normal" THEN "ready" ELSE @]
       ELSE s

\* These are opportunities, with no bound or fairness assumption. A
\* response can still be handled while a hook is waiting for funding.
\* The replica pops a ready hook before checking the running status.
Eligible(s, exports, now, running, funded) ==
    IF ~funded THEN {}
    ELSE IF s.hook = "ready" THEN IF running /\ "low" \in exports THEN {"low"} ELSE {"skipLow"}
    ELSE IF ~running THEN {}
    ELSE exports \cap ({"heartbeat"} \cup (IF Due(s, now) THEN {"timer"} ELSE {}))

\* Optional replica scheduling detail. At the start of the round capture
\* eligible timer and heartbeat tasks. The scheduler may skip both. Remove
\* each started task, discard any remainder at round end. While both are
\* queued, a heartbeat may change the deadline before the timer starts.
Queued(s, remaining, running, funded) ==
    IF ~running \/ ~funded \/ s.hook = "ready" THEN {}
    ELSE remaining \cap {"heartbeat", "timer"}

\* The reviewed replica forgets a popped hook on a failed prepayment.
\* Recheck the condition with Refresh after the next relevant execution.
FailedPrepay(s) ==
    IF s.hook = "ready" THEN [s EXCEPT !.hook = "normal"] ELSE s

\* Select a task from Eligible or Queued. Consumption precedes Wasm
\* execution, so its rollback image already has the timer or hook spent.
\* The replica pops even a missing low hook. End skipLow at Enter
\* without running Wasm or changing any application state.
Enter(s, task) ==
    CASE task = "timer" -> [s EXCEPT !.timer = 0]
      [] task = "heartbeat" -> s
      [] task \in {"low","skipLow"} /\ s.hook = "ready" -> [s EXCEPT !.hook = "executed"]

\* Apply SetTimer to the entry image to form the proposal. No task can
\* reply or reject. Pass successful call_perform IDs as sent. Only
\* committed dispatches create callback obligations.
Finish(entry, proposal, old, updated, sent, returned, fits, answered) ==
    LET ok == returned /\ fits /\ ~answered
    IN [state |-> IC!Commit(entry, proposal, ok, TRUE),
        app |-> IC!Commit(old, updated, ok, TRUE),
        calls |-> IF ok THEN sent ELSE {}]
===========================================================================
