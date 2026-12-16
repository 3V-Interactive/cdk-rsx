--------------------------- MODULE ChatDelivery ---------------------------
EXTENDS WorkflowData

\* Check the business rule for every generated task under Reconcile.
\* A separate coverage run requires this operation to reach manual refusal.
Delivery == task.pointer = "/States/DeliverRemote"
MatchingOperation == Delivery => task.operation = "ops.remote"
NoSecondDelivery == (Delivery /\ safety = "Reconcile") => issuedAt = 0
NeverRefusedDelivery ==
    ~(Delivery /\ ~pending /\ safety = "Reconcile" /\ phase = "Denied")
=============================================================================
