------------------------------ MODULE Escrow ------------------------------
EXTENDS Naturals, ICRules
CONSTANT Fault
VARIABLES phase, available, held, settled, credited, effects, receipt
vars == <<phase, available, held, settled, credited, effects, receipt>>

Funds == 100
Amount == 37
Init ==
    /\ phase = "Idle"
    /\ available = Funds /\ held = 0 /\ settled = 0
    /\ credited = 0 /\ effects = 0 /\ receipt = 0

\* The action and the reservation commit together. A trap leaves Init.
Reserve ==
    /\ phase = "Idle"
    /\ phase' = "Queued"
    /\ available' = Funds - Amount /\ held' = Amount
    /\ UNCHANGED <<settled, credited, effects, receipt>>

Send ==
    /\ phase = "Queued"
    /\ \E returns \in BOOLEAN :
        phase' = IF Dispatched(TRUE, 0, returns, TRUE) THEN "Calling" ELSE phase
    /\ UNCHANGED <<available, held, settled, credited, effects, receipt>>

\* Delivery can race the timeout or a receipt read. A duplicate delivery
\* of this fixed order returns the same receipt without crediting again.
Deliver ==
    /\ phase \in {"Calling", "Blocked", "Reading"}
    /\ \E returns \in BOOLEAN :
        /\ credited' = Commit(credited, Amount, returns, TRUE)
        /\ effects' = Commit(effects, IF credited = 0 THEN effects + 1 ELSE effects, returns, TRUE)
    /\ UNCHANGED <<phase, available, held, settled, receipt>>

\* A missing or malformed acknowledgment says nothing about the peer.
Unknown ==
    /\ phase = "Calling"
    /\ phase' = "Blocked"
    /\ available' = IF Fault = "Refund" THEN available + held ELSE available
    /\ held' = IF Fault = "Refund" THEN 0 ELSE held
    /\ UNCHANGED <<settled, credited, effects, receipt>>

\* Snapshot the immutable vault's answer. It can be stale by the time
\* the desk resumes, even when the vault is honest.
ReadReceipt ==
    /\ phase = "Blocked"
    /\ phase' = "Reading" /\ receipt' = credited
    /\ UNCHANGED <<available, held, settled, credited, effects>>

Finish ==
    /\ phase \in {"Calling", "Reading"}
    /\ IF phase = "Calling" THEN credited = Amount
       ELSE receipt = Amount \/ Fault = "TrustMissing"
    /\ phase' = IF phase = "Calling" THEN "Paid" ELSE "Recovered"
    /\ settled' = held /\ held' = 0
    /\ UNCHANGED <<available, credited, effects, receipt>>

KeepBlocked ==
    /\ phase = "Reading" /\ receipt # Amount
    /\ phase' = "Blocked"
    /\ UNCHANGED <<available, held, settled, credited, effects, receipt>>

Next == Reserve \/ Send \/ Deliver \/ Unknown \/ ReadReceipt \/ Finish \/ KeepBlocked
        \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars

ExactSettlement ==
    /\ available + held + settled = Funds
    /\ credited = effects * Amount /\ effects <= 1
    /\ settled <= credited /\ credited <= held + settled
    /\ (phase \in {"Blocked", "Reading"} => held = Amount)
    /\ (phase \in {"Paid", "Recovered"} => settled = Amount)
    /\ (phase = "Recovered" => receipt = Amount)

NeverHeldAfterCredit == ~(phase = "Blocked" /\ credited = Amount)
NeverStale == ~(phase = "Reading" /\ receipt = 0 /\ credited = Amount)
NeverPaid == phase # "Paid"
NeverRecovered == phase # "Recovered"
==========================================================================
