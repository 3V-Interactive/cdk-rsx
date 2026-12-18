------------------------------ MODULE Escrow ------------------------------
EXTENDS Naturals, ICRules
CONSTANT RefundUnknown
VARIABLES phase, available, held, settled, credited, effects
vars == <<phase, available, held, settled, credited, effects>>

Funds == 100
Amount == 37
Init ==
    /\ phase = "Idle"
    /\ available = Funds /\ held = 0 /\ settled = 0
    /\ credited = 0 /\ effects = 0

\* The action and the reservation commit together. A trap leaves Init.
Reserve ==
    /\ phase = "Idle"
    /\ phase' = "Calling"
    /\ available' = Funds - Amount /\ held' = Amount
    /\ UNCHANGED <<settled, credited, effects>>

\* Delivery can race the timeout. A retransmission of this fixed order
\* returns the same receipt without crediting again.
Deliver ==
    /\ phase \in {"Calling", "Blocked"}
    /\ \E returns \in BOOLEAN :
        /\ credited' = Commit(credited, Amount, returns, TRUE)
        /\ effects' = Commit(effects, IF credited = 0 THEN effects + 1 ELSE effects, returns, TRUE)
    /\ UNCHANGED <<phase, available, held, settled>>

\* A missing or malformed acknowledgment says nothing about the peer.
Unknown ==
    /\ phase = "Calling"
    /\ phase' = "Blocked"
    /\ available' = IF RefundUnknown THEN available + held ELSE available
    /\ held' = IF RefundUnknown THEN 0 ELSE held
    /\ UNCHANGED <<settled, credited, effects>>

\* An exact reply or an authenticated read of the immutable receipt
\* proves the peer effect. Recheck that this order is still pending.
Confirm ==
    /\ phase \in {"Calling", "Blocked"}
    /\ credited = Amount
    /\ phase' = "Paid" /\ settled' = held /\ held' = 0
    /\ UNCHANGED <<available, credited, effects>>

Next == Reserve \/ Deliver \/ Unknown \/ Confirm \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars

ExactSettlement ==
    /\ available + held + settled = Funds
    /\ credited = effects * Amount /\ effects <= 1
    /\ settled <= credited /\ credited <= held + settled
    /\ (phase = "Blocked" => held = Amount)
    /\ (phase = "Paid" => settled = Amount)

NeverHeldAfterCredit == ~(phase = "Blocked" /\ credited = Amount)
NeverPaid == phase # "Paid"
==========================================================================
