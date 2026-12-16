------------------------------ MODULE Order ------------------------------
EXTENDS AsyncDelivery
\* The app chooses what the one modeled effect means: the payment peer
\* commits a charge. Its decoded success or verified reconciliation is the
\* only evidence the order canister accepts to release a shipment.
CONSTANT ShipOnAck
VARIABLE shipped
orderVars == <<vars, shipped>>

Ship ==
    /\ ~shipped
    /\ IF ShipOnAck THEN ~tx.pending ELSE task.phase = "done"
    /\ shipped' = TRUE
    /\ UNCHANGED vars

OrderNext == (Next /\ UNCHANGED shipped) \/ Ship
OrderSpec == (Init /\ shipped = FALSE) /\ [][OrderNext]_orderVars
PaidBeforeShipping == shipped => effects = 1
ConfirmationRequired == shipped => task.phase = "done"
NeverShipped == ~shipped
=============================================================================
