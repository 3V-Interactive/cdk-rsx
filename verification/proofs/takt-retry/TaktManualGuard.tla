---- MODULE TaktManualGuard ----
EXTENDS BoundWorkflow

\* The downstream checker supplies the same accepted slot sets as the
\* source-linked Kani harness. These are all inputs to the *local* guard,
\* including valuations that Init and the application's routes may exclude.
CONSTANT AcceptReadOnly, AcceptIdempotent, AcceptReconcile
Slot == (IF pending THEN 4 ELSE 0) + (IF hasExpiry THEN now ELSE 0)
Accepted == Slot \in (CASE safety = "ReadOnly" -> AcceptReadOnly
                        [] safety = "Idempotent" -> AcceptIdempotent
                        [] safety = "Reconcile" -> AcceptReconcile)

ManualInit ==
    /\ node \in Remotes
    /\ safety \in AllowedModes(node)
    /\ hasExpiry \in BOOLEAN
    /\ retryAvailable \in BOOLEAN
    /\ pending \in BOOLEAN
    /\ now \in Times
    /\ offer = now
    /\ phase = "Manual"
    /\ issuedAt = 0
    /\ effects = IF safety = "ReadOnly" THEN 0 ELSE 1

ManualNext == Retry \/ (phase \in {"Issued", "Denied"} /\ UNCHANGED vars)
ManualSpec == ManualInit /\ [][ManualNext]_vars
ManualRefinement ==
    IF phase = "Manual" THEN CanIssue = Accepted
    ELSE /\ phase = (IF Accepted THEN "Issued" ELSE "Denied")
         /\ issuedAt = (IF Accepted THEN now ELSE 0)
====
