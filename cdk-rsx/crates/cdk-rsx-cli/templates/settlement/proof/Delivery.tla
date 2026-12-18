----------------------------- MODULE Delivery -----------------------------
EXTENDS WorkflowData
Selected == task.pointer = "/States/Credit"
NoSecondAttempt == (Selected /\ safety = "Reconcile") => issuedAt = 0
NeverRefused == ~(Selected /\ ~pending /\ safety = "Reconcile" /\ phase = "Denied")
==========================================================================
