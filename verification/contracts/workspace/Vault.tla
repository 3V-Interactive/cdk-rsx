------------------------------ MODULE Vault ------------------------------
EXTENDS Naturals
CONSTANT DoubleSpend
VARIABLES available, paid, refused
Init == available = 2 /\ paid = 0 /\ refused = FALSE
Next ==
    \/ /\ available > 0
       /\ available' = available - 1
       /\ paid' = paid + (IF DoubleSpend THEN 2 ELSE 1)
       /\ refused' = FALSE
    \/ /\ available = 0
       /\ refused' = TRUE
       /\ UNCHANGED <<available, paid>>
Conserved == available + paid = 2
NeverPaid == paid = 0
NeverRefused == ~refused
=========================================================================
