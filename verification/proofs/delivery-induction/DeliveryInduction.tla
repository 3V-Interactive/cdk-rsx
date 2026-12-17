------------------------ MODULE DeliveryInduction ------------------------
EXTENDS Order

\* Domain describes candidates for the invariant. There is no state or
\* action constraint on the successor. If the next attempt or effect count
\* exceeds the domain, Closed fails on its predecessor.
Domain ==
    /\ call \in [phase : {"idle", "cleaned", "refused", "sent", "received", "stranded"},
                 late : BOOLEAN]
    /\ tx \in [pending : BOOLEAN, charged : BOOLEAN]
    /\ rx \in [stored : BOOLEAN, queued : BOOLEAN, firstLate : BOOLEAN]
    /\ task \in [phase : {"calling", "blocked", "done"}, attempts : {1},
                 awaiting : BOOLEAN, uncertain : BOOLEAN, resolved : BOOLEAN]
    /\ effects \in 0..1
    /\ recovery \in {"none", "cleaned", "replayed"}
    /\ shipped \in BOOLEAN

Physical ==
    /\ tx.charged = (IC!Live(call) \/ call.phase = "stranded")
    /\ ~tx.pending => call.phase = "idle"
    /\ (~tx.pending \/ call.phase \in {"received", "cleaned", "stranded"}) => rx.stored
    /\ call.late => tx.pending /\ call.phase \in {"idle", "refused", "sent"}

Receipt ==
    \* A frame accepted at the peer is either queued or already applied.
    \* Merely limiting the current effect count cannot rule out a second Apply.
    /\ rx.stored = (rx.queued \/ effects = 1)
    /\ rx.queued => effects = 0
    /\ rx.firstLate => rx.stored

Workflow ==
    /\ task.uncertain = (task.phase = "blocked")
    /\ task.awaiting => task.phase # "done"
    /\ task.resolved => task.phase = "done"
    /\ task.phase = "calling" => task.awaiting
    /\ ~task.awaiting => effects = 1
    /\ shipped => task.phase = "done"

Inductive == Domain /\ Physical /\ Receipt /\ Workflow

\* These are the original public properties of AsyncDelivery and Order.
Consequences ==
    /\ AtMostOnce
    /\ NoBlindRetry
    /\ CallbackAccounting
    /\ TrapPreservesFrame
    /\ AckRequiresReceipt
    /\ OutcomeRequiresEffect
    /\ RequestOrder
    /\ PaidBeforeShipping
    /\ ConfirmationRequired

Base == Init /\ shipped = FALSE
Hold == UNCHANGED orderVars
\* [OrderNext]_orderVars includes stuttering. TLC checks Closed on every
\* state that satisfies Inductive, even those unreachable from Base.
Step == OrderNext \/ Hold
Closed == ~ENABLED (Step /\ ~Inductive')
NoManualRetry == ~ENABLED ManualRetry

\* Negative cases and a reachability witness, never assumed in the proof.
ShippedInitially == Init /\ shipped = TRUE
WithoutReceipt == Domain /\ Physical /\ Workflow /\ Consequences
EffectPreserved == ~ENABLED (Step /\ ~AtMostOnce')
NeverRecoveredShipment == ~(recovery = "replayed" /\ ~tx.pending /\ task.resolved /\ shipped)
=======================================================================
