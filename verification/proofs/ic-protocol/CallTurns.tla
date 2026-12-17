---------------------------- MODULE CallTurns -----------------------------
EXTENDS Naturals
IC == INSTANCE ICRules
CONSTANT Bug
VARIABLES path, phase, image, intervened, response, peer, effects, late, callbacks,
          alarm, funded, started, completed
vars == <<path, phase, image, intervened, response, peer, effects, late, callbacks,
          alarm, funded, started, completed>>

\* Local image = application value, held physical slot, open Store loan.
\* path, phase, response and counters are also used as trace observations.
Init ==
    /\ path = "none" /\ phase = "entry" /\ image = <<0,0,FALSE>>
    /\ intervened = FALSE /\ response = "none" /\ peer = "idle" /\ effects = 0
    /\ late = FALSE /\ callbacks = 0
    /\ alarm = FALSE /\ funded = "empty" /\ started = 0 /\ completed = 0

\* The fixture writes once before the poll. ReadyThenTrap acquires and
\* drops a Store loan, awaits an immediately ready future and traps within
\* the same message. Error returns an ordinary business error after writing.
\* Both TrapAfterPerform and Budget construct an outbound request.
Entry(mode) ==
    /\ phase = "entry"
    /\ LET performed == mode \in {"Dispatch", "TrapAfterPerform", "Budget", "Refused"}
           status == IF mode = "Refused" THEN 2 ELSE 0
           outgoing == performed /\ status = 0
           returns == mode \notin {"ReadyThenTrap", "TrapAfterPerform"}
           proposed == <<1, IF outgoing THEN 1 ELSE 0,
                         IC!EndScope(TRUE, Bug # "LeakLoan" \/ ~outgoing)>>
           result == IC!Commit(image, proposed, returns, mode # "Budget")
       IN /\ path' = mode
          /\ image' = CASE Bug = "ReadyCommits" /\ mode = "ReadyThenTrap" -> proposed
                        [] Bug = "RollbackError" /\ mode = "Error" -> image
                        [] OTHER -> result
          /\ phase' = IF IC!Dispatched(performed, status, returns, mode # "Budget")
                       \/ (Bug = "LeakedDispatch" /\ mode = "TrapAfterPerform")
                       \/ (Bug = "CallbackOnRefusal" /\ mode = "Refused")
                      THEN "queued" ELSE "finished"
    /\ UNCHANGED <<peer, intervened, response, effects, late, callbacks, alarm,
                    funded, started, completed>>

\* Another caller can update the same record before the callback.
OtherUpdate ==
    /\ phase \in {"queued", "peerWait", "callback"} /\ ~intervened
    /\ image' = [image EXCEPT ![1] = @ + 10] /\ intervened' = TRUE
    /\ UNCHANGED <<peer, path, phase, response, effects, late, callbacks, alarm,
                    funded, started, completed>>

\* A single peer turn can write and explicitly reject. Trapping instead
\* discards the write made by this same turn.
Peer(result) ==
    /\ phase = "queued"
    /\ effects' = IC!Commit(effects, effects + 1, result # "peerTrap", TRUE)
    /\ response' = result /\ phase' = "callback"
    /\ UNCHANGED <<peer, path, image, intervened, late, callbacks, alarm,
                    funded, started, completed>>

\* The peer may instead commit a write and dispatch a downstream call.
\* It has not yet replied to the original sender. The call context now
\* has exactly one outstanding callback.
PeerSuspend ==
    /\ phase = "queued"
    /\ peer' = "waiting" /\ phase' = "peerWait"
    /\ effects' = IC!Commit(effects, effects + 1, TRUE, TRUE)
    /\ UNCHANGED <<path, image, intervened, response, late, callbacks,
                    alarm, funded, started, completed>>

\* That one callback traps without cleanup. Only its tentative increment
\* rolls back. The last outstanding callback is gone, so the system
\* rejects the original call unless it already expired at the sender.
PeerCallbackTrap ==
    /\ peer = "waiting"
    /\ LET expired == phase # "peerWait"
           prior == IF Bug = "RewindPeer" THEN 0 ELSE effects
       IN /\ effects' = IC!Commit(prior, effects + 1, FALSE, TRUE)
          /\ peer' = IF expired /\ callbacks = 1 THEN "afterUnknown" ELSE "trapped"
          /\ response' = IF expired THEN response ELSE "peerCallbackTrap"
          /\ phase' = IF expired /\ Bug # "RedeliverLate" THEN phase ELSE "callback"
    /\ UNCHANGED <<path, image, intervened, late, callbacks, alarm,
                    funded, started, completed>>

\* In contrast to Refused, the caller committed the dispatch. The IC
\* rejects the request before the peer executes its application code.
SystemReject ==
    /\ phase = "queued" /\ phase' = "callback" /\ response' = "systemReject"
    /\ UNCHANGED <<peer, path, image, intervened, late, effects, callbacks, alarm,
                    funded, started, completed>>

\* Expire before delivery (drop or late commit), during an open peer
\* context, or while the response is in transit. No second callback.
Expire(mayArrive) ==
    /\ phase \in {"queued", "peerWait"}
       \/ (phase = "callback" /\ response \in {"reply","reject","peerTrap","systemReject","peerCallbackTrap"})
    /\ mayArrive => phase = "queued"
    /\ phase' = "callback" /\ response' = "unknown" /\ late' = mayArrive
    /\ UNCHANGED <<peer, path, image, intervened, effects, callbacks, alarm,
                    funded, started, completed>>

LateCommit ==
    /\ late /\ phase \in {"callback", "returned", "cleaned", "stranded", "skipped"}
    /\ late' = FALSE /\ effects' = effects + 1
    /\ response' = IF callbacks = 1 THEN "unknownThenEffect" ELSE "effectAfterExpiry"
    /\ callbacks' = IF Bug = "SecondCallback" /\ callbacks > 0 THEN callbacks + 1
                    ELSE callbacks
    /\ UNCHANGED <<peer, path, phase, image, intervened, alarm,
                    funded, started, completed>>

\* The callback's +100 sentinel would commit only on normal return.
\* A separate +200 marks successful cleanup. A cleanup trap retains the slot.
Cleanup(before) == <<before[1] + 200, 0, FALSE>>
Handle(result) ==
    /\ phase = "callback"
    /\ LET tentative == <<image[1] + 100, 0, FALSE>>
           base == IF Bug = "CleanupReadsTrap" THEN tentative ELSE image
       IN image' = IC!HandleResponse(base, tentative, Cleanup, TRUE,
                                     result = "returned", result = "cleaned")
    /\ callbacks' = callbacks + 1 /\ phase' = result
    /\ UNCHANGED <<peer, path, intervened, response, effects, late, alarm,
                    funded, started, completed>>

\* Replica branch: execution costs rose since dispatch, and the sender
\* cannot top up the prepayment. The response is consumed without Wasm.
\* Even successful cleanup code cannot run on this branch.
SkipCallback ==
    /\ phase = "callback" /\ phase' = "skipped"
    /\ image' = IC!HandleResponse(image, image, Cleanup, Bug = "CleanupOnSkip", FALSE, TRUE)
    /\ UNCHANGED <<peer, path, intervened, response, effects, late, callbacks, alarm,
                    funded, started, completed>>

\* The empty balance first prevents hook scheduling. A partial top-up
\* enables three timer ticks. The first hook can run but cannot pay for a
\* self-call. The second body traps after a committed dispatch. Successful
\* cleanup permits a third tick. The clock advances only via ScheduleTimer.
ArmTimer ==
    /\ phase = "entry" /\ path' = "timer"
    /\ phase' = "armed" /\ alarm' = TRUE
    /\ UNCHANGED <<peer, image, intervened, response, effects, late, callbacks,
                    funded, started, completed>>
ScheduleTimer ==
    /\ phase = "armed" /\ alarm /\ (funded # "empty" \/ Bug = "FreeHook")
    /\ phase' = "hook" /\ alarm' = FALSE
    /\ UNCHANGED <<peer, path, image, intervened, response, effects, late, callbacks,
                    funded, started, completed>>
DeclineSelfCall ==
    /\ phase = "hook" /\ funded = "hookOnly"
    /\ phase' = "backoff" /\ alarm' = TRUE
    /\ UNCHANGED <<peer, path, image, intervened, response, effects, late, callbacks,
                    funded, started, completed>>
TopUp ==
    /\ (phase = "armed" /\ funded = "empty") \/ phase = "backoff"
    /\ funded' = IF funded = "empty" THEN "hookOnly" ELSE "selfCall"
    /\ phase' = "armed"
    /\ started' = IF Bug = "TopUpRunsCode" THEN started + 1 ELSE started
    /\ UNCHANGED <<peer, path, image, intervened, response, effects, late, callbacks,
                    alarm, completed>>
StartTimer ==
    /\ phase = "hook" /\ funded = "selfCall"
    /\ phase' = "timerPending" /\ started' = started + 1
    /\ image' = <<0, 1, FALSE>>
    /\ UNCHANGED <<peer, path, intervened, response, effects, late, callbacks,
                    alarm, funded, completed>>
TimerCallback ==
    /\ phase = "timerPending"
    /\ LET trap == started = 1
       IN /\ completed' = IC!Commit(completed, completed + 1, ~trap, TRUE)
          /\ alarm' = trap /\ phase' = IF trap THEN "armed" ELSE "timerDone"
    /\ callbacks' = callbacks + 1 /\ image' = <<0, 0, FALSE>>
    /\ UNCHANGED <<peer, path, intervened, response, effects, late, funded, started>>

Rest ==
    /\ phase \in {"finished", "returned", "stranded", "cleaned", "skipped", "timerDone"}
    /\ ~late /\ peer # "waiting" /\ UNCHANGED vars
Next ==
    \/ \E mode \in {"Ready", "Error", "Refused", "ReadyThenTrap",
                     "TrapAfterPerform", "Budget", "Dispatch"} : Entry(mode)
    \/ OtherUpdate \/ SystemReject \/ PeerSuspend \/ PeerCallbackTrap
    \/ \E result \in {"reply", "reject", "peerTrap"} : Peer(result)
    \/ \E b \in BOOLEAN : Expire(b)
    \/ LateCommit \/ SkipCallback
    \/ \E result \in {"returned", "cleaned", "stranded"} : Handle(result)
    \/ ArmTimer \/ ScheduleTimer \/ DeclineSelfCall \/ TopUp
    \/ StartTimer \/ TimerCallback \/ Rest

Spec == Init /\ [][Next]_vars
LocalAtomicity ==
    /\ path \in {"ReadyThenTrap", "TrapAfterPerform", "Budget"} =>
        (phase = "finished" /\ image = <<0,0,FALSE>> /\ callbacks = 0)
    /\ path \in {"Ready", "Error", "Refused"} =>
        (phase = "finished" /\ image = <<1,0,FALSE>> /\ callbacks = 0)
NoEscapedLoan == ~image[3]
OneResponse ==
    /\ path # "timer" => callbacks = IF phase \in {"returned","cleaned","stranded"} THEN 1 ELSE 0
    /\ effects <= 1
    /\ response = "reject" => effects = 1
    /\ response \in {"peerTrap","systemReject"} => effects = 0
PeerCommit ==
    /\ peer # "idle" => effects = 1
    /\ peer = "afterUnknown" => response = "unknown"
CallbackIsolation ==
    path = "Dispatch" =>
    /\ image[1] = 1 + (IF intervened THEN 10 ELSE 0)
                    + (CASE phase = "returned" -> 100 [] phase = "cleaned" -> 200 [] OTHER -> 0)
    /\ image[2] = IF phase \in {"cleaned", "returned"} THEN 0 ELSE 1
TimerRecovery ==
    path = "timer" =>
    /\ alarm = (phase \in {"armed", "backoff"})
    /\ phase = "hook" => funded # "empty"
    /\ started = callbacks + image[2]
    /\ completed = IF phase = "timerDone" THEN 1 ELSE 0
    /\ phase = "timerDone" => started = 2

NeverReady == path # "Ready"
NeverReadyRollback == path # "ReadyThenTrap"
NeverBusinessError == path # "Error"
NeverRefused == path # "Refused"
NeverSystemReject == ~(response = "systemReject" /\ phase = "returned" /\ callbacks = 1)
NeverDroppedCall == path # "TrapAfterPerform"
NeverExhausted == path # "Budget"
NeverInterleaved == ~(intervened /\ response = "reply" /\ phase = "returned")
NeverRejectEffect == ~(response = "reject" /\ phase = "returned" /\ effects = 1)
NeverPeerTrap == ~(response = "peerTrap" /\ phase = "returned")
NeverPeerCallbackTrap == ~(response = "peerCallbackTrap" /\ phase = "returned" /\ effects = 1)
NeverExpiredContext == ~(peer = "afterUnknown" /\ phase = "returned" /\ effects = 1)
NeverSkippedCallback == ~(phase = "skipped" /\ response = "reply" /\ intervened)
NeverCleanup == ~(intervened /\ response = "reply" /\ phase = "cleaned")
NeverDoubleTrap == ~(intervened /\ response = "reject" /\ phase = "stranded")
NeverUnknownWithoutEffect == ~(response = "unknown" /\ phase = "returned" /\ effects = 0 /\ ~late)
NeverUnknownWithEffect == ~(response = "unknown" /\ phase = "returned" /\ effects = 1)
NeverEffectAfterCallback == ~(response = "unknownThenEffect" /\ phase = "returned")
NeverTimerRecovery == ~(phase = "timerDone" /\ started = 2 /\ completed = 1)
=============================================================================
