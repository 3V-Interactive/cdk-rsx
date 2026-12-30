----------------------------- MODULE WakeDesk -----------------------------
EXTENDS Naturals, Sequences, TLC
T == INSTANCE ICSystemTasks
CONSTANT Fault
VARIABLES mode, profile, phase, sys, app, pending, delayed, index, hooks
vars == <<mode, profile, phase, sys, app, pending, delayed, index, hooks>>

\* One durable order. Timer classes are inactive (0), due (1), future
\* (9). The first timer only schedules another wake, which can run
\* before or after a heartbeat acting on this order.
Modes == {"settle", "cancel", "lost", "repair", "trap", "reply", "paid"}
Tasks == {"timer", "heartbeat", "low"}
Deferred == mode \in {"lost", "repair"}
Aborted == mode \in {"trap", "reply"}
BeatFirst == app.previous = 1
Samples == <<"equal", "low", "still", "clear", "again", "reset", "stopped", "cleared", "zero">>
Threshold == <<65536, 65537, 65538, 65536, 65537, 0, 65537, 0, 0>>

Init ==
    /\ mode \in Modes \cup {"memory", "freeze", "hookTrap", "absent"}
    /\ profile \in {"Spec", "Replica"}
    /\ mode = "absent" => profile = "Replica"
    /\ phase = CASE mode \in Modes -> "armed" [] mode = "absent" -> "missing" [] OTHER -> "settings"
    /\ sys = CASE mode \in Modes -> T!SetTimer(T!New, 1).state
               [] mode = "absent" -> T!Refresh(T!SetTimer(T!New, 1).state, 2, 1, 2)
               [] OTHER -> T!New
    /\ app = [due |-> 1, runs |-> 0, effects |-> 0, previous |-> 0]
    /\ pending = {} /\ delayed = FALSE /\ index = 0 /\ hooks = 0

\* Skipping a round is distinct from starting and trapping. In the
\* installed path we use an immediate first round and no missed turns.
Skip ==
    /\ phase = "armed" /\ ~delayed
    /\ T!Eligible(sys, Tasks, 1, FALSE, TRUE) = {}
    /\ T!Eligible(sys, Tasks, 1, TRUE, FALSE) = {}
    /\ delayed' = TRUE
    /\ sys' = IF Fault = "DropDue" THEN T!New ELSE sys
    /\ UNCHANGED <<mode, profile, phase, app, pending, index, hooks>>

Prime ==
    /\ phase = "armed"
    /\ "timer" \in T!Eligible(sys, Tasks, IF delayed THEN 2 ELSE 1, TRUE, TRUE)
    /\ LET entry == T!Enter(sys, "timer")
           armed == T!SetTimer(entry, 1)
           result == T!Finish(entry, armed.state, app, [app EXCEPT !.runs = 1], {}, TRUE, TRUE, FALSE)
       IN /\ armed.previous = 0 /\ app' = result.app /\ sys' = result.state
    /\ pending' = T!Eligible(sys', Tasks, 3, TRUE, TRUE)
    /\ phase' = "drive"
    /\ UNCHANGED <<mode, profile, delayed, index, hooks>>

\* The spec checks current eligibility on each invocation. The replica
\* can queue both tasks at the same time. Pick either order once.
Choices ==
    IF profile = "Spec" \/ Fault = "RecheckQueue"
    THEN T!Eligible(sys, Tasks, 3, TRUE, TRUE) \cap pending
    ELSE T!Queued(sys, pending, TRUE, TRUE)

Beat ==
    /\ "heartbeat" \in Choices
    /\ LET entry == T!Enter(sys, "heartbeat")
           read == T!SetTimer(entry, 0)
           live == app.due = 1
           next == IF ~live THEN 0 ELSE IF Deferred THEN 9
                   ELSE IF mode \in {"cancel", "paid"} THEN 0 ELSE 1
           arm == IF live /\ Deferred THEN 9
                  ELSE IF mode = "cancel" THEN 0 ELSE read.previous
           change == [app EXCEPT !.due = next, !.previous = read.previous,
                         !.effects = IF live /\ mode = "paid" THEN @ + 1 ELSE @]
           set == T!SetTimer(read.state, arm)
           result == T!Finish(entry, set.state, app, change, {}, TRUE, TRUE, FALSE)
       IN /\ set.previous = 0 /\ sys' = result.state /\ app' = result.app
    /\ pending' = pending \ {"heartbeat"}
    /\ UNCHANGED <<mode, profile, phase, delayed, index, hooks>>

Fire ==
    /\ "timer" \in Choices
    /\ LET entry == T!Enter(sys, "timer")
           settle == app.due = 1 \/ (Fault = "IgnoreJob" /\ mode # "paid")
                     \/ (Fault = "PayTwice" /\ mode = "paid")
           change == [app EXCEPT !.runs = @ + 1, !.due = IF settle THEN 0 ELSE @,
                         !.effects = IF settle THEN @ + 1 ELSE @]
           rearm == Aborted \/ (mode = "repair" /\ change.due = 9 /\ Fault # "LoseRepair")
           stage == T!SetTimer(entry, IF rearm THEN 9 ELSE 0)
           result == T!Finish(entry, stage.state, app, change, {}, mode # "trap", TRUE,
                             mode = "reply" /\ Fault # "AllowReply")
       IN /\ stage.previous = 0
          /\ sys' = IF Fault = "UndoConsumption" /\ Aborted THEN sys ELSE result.state
          /\ app' = IF Fault = "KeepWrite" /\ Aborted THEN change ELSE result.app
    /\ pending' = pending \ {"timer"}
    /\ UNCHANGED <<mode, profile, phase, delayed, index, hooks>>

\* A later heartbeat can repair a missed wake using the saved job.
\* No requirement that this opportunity ever occurs.
Recover ==
    /\ phase = "done" /\ app.due # 0 /\ sys.timer = 0
    /\ "heartbeat" \in T!Eligible(sys, Tasks, 4, TRUE, TRUE)
    /\ sys' = T!SetTimer(T!Enter(sys, "heartbeat"), app.due).state
    /\ phase' = "recovered"
    /\ UNCHANGED <<mode, profile, app, pending, delayed, index, hooks>>

\* One-page heap, two-page limit. Threshold equality does not fire.
\* Finally set both limit and threshold to zero with a nonempty heap.
Pressure(s, i) ==
    LET limit == IF Samples[i] = "zero" /\ Fault # "DisableZero" THEN 0 ELSE 131072
    IN T!Refresh(s, limit, 65536, Threshold[i] + (IF Fault = "Inclusive" THEN 1 ELSE 0))
Settings ==
    /\ phase = "settings"
    /\ index' = index + 1
    \* Let a ready hook be popped before restarting. A hook left ready
    \* would run after restart and change the observed count.
    /\ LET ready == Pressure(sys, index')
           running == Samples[index'] # "stopped"
       IN sys' = IF "skipLow" \in T!Eligible(ready, Tasks, 1, running, TRUE)
                 THEN T!Enter(ready, "skipLow") ELSE ready
    /\ phase' = IF sys'.hook # "ready" THEN "sample"
                ELSE IF mode = "freeze" /\ index' = 2 THEN "blocked" ELSE "hook"
    /\ UNCHANGED <<mode, profile, app, pending, delayed, hooks>>
Block ==
    /\ phase = "blocked" /\ T!Eligible(sys, Tasks, 1, TRUE, FALSE) = {}
    /\ sys' = IF profile = "Replica" THEN T!FailedPrepay(sys) ELSE sys
    /\ phase' = "frozen"
    /\ UNCHANGED <<mode, profile, app, pending, delayed, index, hooks>>
Callback ==
    /\ phase = "frozen"
    /\ sys' = Pressure(sys, index) /\ phase' = "hook"
    /\ UNCHANGED <<mode, profile, app, pending, delayed, index, hooks>>
Hook ==
    /\ phase = "hook" /\ T!Eligible(sys, Tasks, 1, TRUE, TRUE) = {"low"}
    /\ LET entry == T!Enter(sys, "low")
           result == T!Finish(entry, entry, hooks, hooks + 1, {}, mode # "hookTrap", TRUE, FALSE)
       IN /\ sys' = Pressure(IF Fault = "RepeatHook" THEN T!New ELSE result.state, index)
          /\ hooks' = result.app
    /\ phase' = "sample"
    /\ UNCHANGED <<mode, profile, app, pending, delayed, index>>

Advance(p) == /\ phase' = p
              /\ UNCHANGED <<mode, profile, sys, app, pending, delayed, index, hooks>>
Missing ==
    /\ phase = "missing" /\ T!Eligible(sys, {"timer"}, 1, TRUE, TRUE) = {"skipLow"}
    /\ phase' = "popped"
    /\ sys' = IF Fault = "StickReady" THEN sys ELSE T!Enter(sys, "skipLow")
    /\ UNCHANGED <<mode, profile, app, pending, delayed, index, hooks>>
Next ==
    \/ Skip \/ Prime
    \/ /\ phase = "drive"
       /\ (Beat \/ Fire \/ (Choices = {} /\ Advance("done")))
    \/ Recover
    \/ Settings \/ Block \/ Callback \/ Hook \/ Missing
    \/ phase = "sample" /\ index < Len(Samples) /\ Advance("settings")
    \/ (phase \in {"done", "recovered", "popped"} \/ (phase = "sample" /\ index = Len(Samples))) /\ UNCHANGED vars

NoHandler == phase = "popped" => hooks = 0 /\ T!Eligible(sys, {"timer"}, 1, TRUE, TRUE) = {"timer"}
Active == phase = "armed" => sys.timer = 1
Once == app.effects <= 1
Authorized == BeatFirst /\ (Deferred \/ mode = "cancel") => app.effects = 0
Atomic == Aborted /\ phase = "done" => app.effects = 0 /\ app.due = 1 /\ app.runs = 1
Consumed == Aborted /\ phase = "done" => sys.timer = 0
Queued == phase = "done" /\ ~Aborted =>
    app.runs = IF profile = "Spec" /\ BeatFirst /\ (Deferred \/ mode = "cancel") THEN 1 ELSE 2
Rearm == phase = "done" /\ BeatFirst /\ mode = "repair" => sys.timer = 9 /\ app.due = 9
Edge == phase = "sample" =>
    /\ sys.hook = IF index \in {1, 4, 6, 8} THEN "normal" ELSE "executed"
    /\ hooks = IF mode = "hookTrap" THEN 0 ELSE <<0, 1, 1, 1, 2, 2, 2, 2, 3>>[index]

NeverDelayed == ~(delayed /\ phase = "done" /\ mode = "settle" /\ app.effects = 1)
NeverTrap == ~(mode = "trap" /\ phase = "done" /\ sys.timer = 0)
NeverReply == ~(mode = "reply" /\ phase = "done" /\ app.effects = 0)
NeverCancelled == ~(mode = "cancel" /\ BeatFirst /\ phase = "done" /\ app.runs = 2)
NeverLost == ~(Deferred /\ BeatFirst /\ phase = "done" /\ app.due = 9 /\ sys.timer = 0)
NeverRepair == ~(mode = "repair" /\ BeatFirst /\ phase = "done" /\ app.runs = 2 /\ sys.timer = 9)
NeverRecovery == ~(mode = "trap" /\ phase = "recovered" /\ sys.timer = 1)
NeverPaid == ~(mode = "paid" /\ BeatFirst /\ phase = "done" /\ app.effects = 1)
NeverFrozen == ~(phase = "frozen" /\ sys.hook = "normal")
NeverRecheck == ~(mode = "freeze" /\ phase = "sample" /\ index = 2 /\ hooks = 1 /\ profile = "Replica")
NeverAgain == ~(phase = "sample" /\ hooks = 2)
NeverZero == ~(phase = "sample" /\ Samples[index] = "zero" /\ hooks = 3)
NeverHookTrap == ~(mode = "hookTrap" /\ phase = "sample" /\ index = 3 /\ hooks = 0)
NeverMissing == ~(phase = "popped" /\ sys.hook = "executed" /\ sys.timer = 1)

\* Compare the installed heartbeat-first schedule and memory samples.
Trace ==
    /\ (profile = "Replica" /\ phase = "done" /\ BeatFirst /\ ~delayed =>
          PrintT(<<"WAKE", mode, app.due, app.runs, app.effects, sys.timer>>))
    /\ (profile = "Replica" /\ phase = "sample" /\ mode = "memory" =>
          PrintT(<<"LOW", Samples[index], hooks>>))
============================================================================
