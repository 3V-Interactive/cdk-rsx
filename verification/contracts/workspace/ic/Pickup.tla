----------------------------- MODULE Pickup -----------------------------
EXTENDS ICRules
CONSTANT ReleaseOnTimeout
VARIABLES stock, picked, call
vars == <<stock, picked, call>>

\* One store reserves one item. A second canister records pickup.
\* The store cannot see picked directly. Each action is a separate turn.
Init == stock = "Available" /\ picked = FALSE /\ call = "Idle"

\* A sending trap rolls back both the hold and the outbound request.
Reserve ==
    /\ call = "Idle"
    /\ \E returns \in BOOLEAN :
        /\ stock' = Commit(stock, "Held", returns, TRUE)
        /\ call' = IF Dispatched(TRUE, 0, returns, TRUE) THEN "Pending" ELSE call
    /\ UNCHANGED picked

\* The peer may still commit after the caller received an unknown outcome.
PickupItem ==
    /\ call \in {"Pending", "Unknown"}
    /\ ~picked
    /\ \E returns \in BOOLEAN : picked' = Commit(picked, TRUE, returns, TRUE)
    /\ UNCHANGED <<stock, call>>

\* The callback runs on the store. A trap there cannot undo pickup.
KeepHold(old) == old
Confirm ==
    /\ call = "Pending" /\ picked
    /\ \E returns \in BOOLEAN :
        stock' = HandleResponse(stock, "Sold", KeepHold, TRUE, returns, TRUE)
    /\ call' = "Closed"
    /\ UNCHANGED picked

Timeout ==
    /\ call = "Pending"
    /\ stock' = IF ReleaseOnTimeout THEN "Available" ELSE "Held"
    /\ call' = "Unknown"
    /\ UNCHANGED picked

\* An authenticated receipt for this item is durable and never revoked.
Recover ==
    /\ call \in {"Unknown", "Closed"} /\ stock = "Held" /\ picked
    /\ stock' = "Sold"
    /\ UNCHANGED <<picked, call>>

Next == Reserve \/ PickupItem \/ Confirm \/ Timeout \/ Recover \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars
SafeStock == (picked => stock # "Available") /\ (stock = "Sold" => picked)

NeverSold == stock # "Sold"
NeverUncertain == ~(picked /\ call = "Unknown" /\ stock = "Held")
NeverTrapped == ~(picked /\ call = "Closed" /\ stock = "Held")
NeverRecovered == ~(call = "Unknown" /\ stock = "Sold")
=========================================================================
