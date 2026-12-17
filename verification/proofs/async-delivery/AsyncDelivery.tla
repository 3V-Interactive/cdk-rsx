--------------------------- MODULE AsyncDelivery ---------------------------
EXTENDS Naturals
IC == INSTANCE ICCall
Frame == INSTANCE ReactorFrame
Remote == INSTANCE TaktRemote

CONSTANTS Bug, CleanupCanTrap
VARIABLES call, tx, rx, task, effects, recovery
vars == <<call, tx, rx, task, effects, recovery>>

Init ==
    /\ call = IC!Initial /\ tx = Frame!Sender /\ rx = Frame!Receiver
    /\ task = Remote!Calling /\ effects = 0 /\ recovery = "none"

\* A local refusal does not install a callback. A retry sends the existing
\* frame, without going through the workflow's manual retry gate.
Perform(ok) ==
    /\ tx.pending /\ IC!Ready(call)
    /\ call' = IC!Perform(call, ok)
    /\ tx' = IF ok THEN Frame!Reserve(tx) ELSE tx
    /\ recovery' = IF ok /\ recovery = "cleaned" THEN "replayed" ELSE recovery
    /\ UNCHANGED <<rx, task, effects>>

Receive ==
    /\ call.phase = "sent"
    /\ call' = IF Bug = "Overtake" THEN [call EXCEPT !.phase = "received"]
               ELSE IC!Received(call)
    /\ rx' = Frame!Receive(rx, FALSE, Bug = "ForgetPrefix")
    /\ UNCHANGED <<tx, task, effects, recovery>>

LateReceive ==
    /\ call.late
    /\ call' = IC!LateArrival(call)
    /\ rx' = Frame!Receive(rx, TRUE, Bug = "ForgetPrefix")
    /\ UNCHANGED <<tx, task, effects, recovery>>

Unknown ==
    /\ IC!Live(call)
    /\ \E late \in BOOLEAN :
        /\ late => call.phase = "sent"
        /\ call' = IC!Unknown(call, late)
    /\ tx' = Frame!Release(tx)
    /\ UNCHANGED <<rx, task, effects, recovery>>

Ack ==
    /\ call.phase = "received"
    /\ call' = IC!Returned(call)
    /\ tx' = Frame!Ack(tx)
    /\ UNCHANGED <<rx, task, effects, recovery>>

Trap ==
    /\ call.phase = "received"
    /\ \E ok \in BOOLEAN :
        /\ ok \/ CleanupCanTrap
        /\ call' = IC!Trapped(call, ok)
        /\ tx' = IC!Rollback(tx, Frame!Ack(tx), Frame!Release, ok, Bug = "CommitTrap")
        /\ recovery' = IF ok /\ effects = 1 THEN "cleaned" ELSE recovery
    /\ UNCHANGED <<rx, task, effects>>

\* Peer business work and the reverse reply are independent of ACK delivery.
Apply ==
    /\ rx.queued
    /\ rx' = Frame!Dispatch(rx)
    /\ effects' = effects + 1
    /\ UNCHANGED <<call, tx, task, recovery>>

Deadline ==
    /\ task.phase = "calling"
    /\ task' = Remote!Deadline(task)
    /\ tx' = IF Bug = "FreeOnTimeout" THEN Frame!Release(tx) ELSE tx
    /\ UNCHANGED <<call, rx, effects, recovery>>

BusinessReply ==
    /\ effects > 0 /\ task.awaiting
    /\ \E decoded \in BOOLEAN : task' = Remote!Reply(task, decoded, Bug = "BlindRetry")
    /\ UNCHANGED <<call, tx, rx, effects, recovery>>

Reconcile ==
    /\ task.phase = "blocked" /\ ~task.awaiting /\ effects = 1
    \* An external operator supplies the correct evidence for this operation.
    /\ task' = Remote!Resolve(task)
    /\ UNCHANGED <<call, tx, rx, effects, recovery>>

ManualRetry ==
    /\ Remote!CanRetry(task)
    /\ task' = Remote!Retry(task)
    /\ UNCHANGED <<call, tx, rx, effects, recovery>>

\* An unsuccessful cleanup leaves a stranded local charge in this model.
\* Keep deadlock checking on. Allow rest only at explicit stopping points.
Rest ==
    /\ ~call.late /\ ~rx.queued
    /\ ~tx.pending \/ call.phase = "stranded"
    /\ ~task.awaiting
    /\ UNCHANGED vars

Next == Perform(TRUE) \/ Perform(FALSE) \/ Receive \/ LateReceive
        \/ Unknown \/ Ack \/ Trap \/ Apply \/ Deadline \/ BusinessReply
        \/ Reconcile \/ ManualRetry \/ Rest
Spec == Init /\ [][Next]_vars

AtMostOnce == effects <= 1
NoBlindRetry == task.attempts = 1
CallbackAccounting == tx.charged = (IC!Live(call) \/ call.phase = "stranded")
TrapPreservesFrame == call.phase \in {"cleaned", "stranded"} => tx.pending
AckRequiresReceipt == ~tx.pending => rx.stored
OutcomeRequiresEffect == ~task.awaiting => effects = 1
RequestOrder == call.late => tx.pending /\ call.phase \in {"idle", "refused", "sent"}

\* These deliberately false invariants are separate reachability queries.
NeverReplayed == ~(recovery = "replayed" /\ ~tx.pending /\ effects = 1)
NeverCleanedAfterEffect == ~(recovery = "cleaned" /\ ~tx.charged)
NeverStranded == call.phase # "stranded"
NeverBlocked == ~(task.phase = "blocked" /\ ~task.awaiting /\ ~tx.pending)
NeverTimedOutLive == ~(task.phase = "blocked" /\ task.awaiting /\ IC!Live(call))
NeverReplyBeforeAck == ~(task.phase = "done" /\ call.phase = "received" /\ tx.pending)
NeverLateCommit == ~(rx.firstLate /\ effects = 1)
\* From the same overlap, either the delayed copy is first or it is
\* discarded before the retry executes. Neither outcome is mandatory.
NeverRetryRace ==
    ~(call.phase = "sent" /\ call.late /\ ~rx.stored
      /\ ENABLED (LateReceive /\ rx'.firstLate /\ call'.phase = "sent")
      /\ ENABLED (Receive /\ ~rx'.firstLate /\ ~call'.late))
NeverRefused == call.phase # "refused"
NeverReconciled == ~task.resolved

\* Successful sends, receives and ACKs may have intermittent opportunities.
\* A blocked business result is observable progress, not successful delivery.
Scheduled == Spec /\ SF_vars(Perform(TRUE)) /\ SF_vars(Receive)
                  /\ WF_vars(Apply) /\ WF_vars(BusinessReply)
FairSpec == Scheduled /\ SF_vars(Ack)
EventuallyClassified == <> (~tx.pending /\ ~task.awaiting /\ task.phase \in {"blocked", "done"})
=============================================================================
