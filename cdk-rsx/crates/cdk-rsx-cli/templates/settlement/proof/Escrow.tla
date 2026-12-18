------------------------------ MODULE Escrow ------------------------------
EXTENDS BookRules, ICRules
CONSTANT Fault
VARIABLES phase, available, held, settled, credited, effects, receipt, withdrawn, atExpiry
vars == <<phase, available, held, settled, credited, effects, receipt, withdrawn, atExpiry>>

Funds == 100
Amount == 37
Live == Funds + 1
Init ==
    /\ phase = "Idle"
    /\ available = Funds /\ held = 0 /\ settled = 0
    /\ credited = 0 /\ effects = 0 /\ receipt = 0
    /\ withdrawn = 0 /\ atExpiry = Live

\* A second principal spends once. Taking 64 first prevents reservation.
\* Taking 37 can interleave with either remote call or a blocked workflow.
Withdraw ==
    /\ withdrawn = 0
    /\ \E n \in {37, 64} :
        /\ n <= available
        /\ withdrawn' = n /\ available' = available - n
    /\ UNCHANGED <<phase, held, settled, credited, effects, receipt, atExpiry>>

\* Record the already committed amount when the transaction expires.
\* There can be no first effect after that boundary. The receipt persists.
Expire ==
    /\ phase \notin {"Paid", "Recovered"}
    /\ atExpiry = Live /\ atExpiry' = credited
    /\ UNCHANGED <<phase, available, held, settled, credited, effects, receipt, withdrawn>>

\* The action and the reservation commit together. A trap keeps the prestate.
Reserve ==
    /\ phase = "Idle" /\ atExpiry = Live /\ available >= Amount
    /\ phase' = "Queued"
    /\ available' = available - Amount /\ held' = Amount
    /\ UNCHANGED <<settled, credited, effects, receipt, withdrawn, atExpiry>>

Send ==
    /\ phase = "Queued"
    /\ \E returns \in BOOLEAN :
        phase' = IF Dispatched(TRUE, 0, returns, TRUE) THEN "Calling" ELSE phase
    /\ UNCHANGED <<available, held, settled, credited, effects, receipt, withdrawn, atExpiry>>

\* Delivery can race the timeout or a receipt read. A duplicate delivery
\* of this fixed order returns the same receipt without crediting again.
Deliver ==
    /\ phase \in {"Calling", "Blocked", "Reading"}
    /\ atExpiry = Live \/ credited = Amount
    /\ \E returns \in BOOLEAN :
        /\ credited' = Commit(credited, Amount, returns, TRUE)
        /\ effects' = Commit(effects, IF credited = 0 THEN effects + 1 ELSE effects, returns, TRUE)
    /\ UNCHANGED <<phase, available, held, settled, receipt, withdrawn, atExpiry>>

\* A missing or malformed acknowledgment says nothing about the peer.
Unknown ==
    /\ phase = "Calling"
    /\ phase' = "Blocked"
    /\ available' = IF Fault = "Refund" THEN available + held ELSE available
    /\ held' = IF Fault = "Refund" THEN 0 ELSE held
    /\ UNCHANGED <<settled, credited, effects, receipt, withdrawn, atExpiry>>

\* Snapshot the immutable vault's answer. It can be stale by the time
\* the desk resumes, even when the vault is honest.
ReadReceipt ==
    /\ phase = "Blocked"
    /\ phase' = "Reading" /\ receipt' = credited
    /\ UNCHANGED <<available, held, settled, credited, effects, withdrawn, atExpiry>>

Finish ==
    /\ phase \in {"Calling", "Reading"}
    /\ IF phase = "Calling" THEN credited = Amount
       ELSE receipt = Amount \/ Fault = "TrustMissing"
    /\ phase' = IF phase = "Calling" THEN "Paid" ELSE "Recovered"
    /\ settled' = held /\ held' = 0
    /\ UNCHANGED <<available, credited, effects, receipt, withdrawn, atExpiry>>

KeepBlocked ==
    /\ phase = "Reading" /\ receipt # Amount
    /\ phase' = "Blocked"
    /\ UNCHANGED <<available, held, settled, credited, effects, receipt, withdrawn, atExpiry>>

Next == Withdraw \/ Expire \/ Reserve \/ Send \/ Deliver \/ Unknown \/ ReadReceipt \/ Finish \/ KeepBlocked
        \/ UNCHANGED vars
Spec == Init /\ [][Next]_vars

ExactSettlement ==
    /\ Covered(Funds, available, held, settled, withdrawn, credited)
    /\ (atExpiry # Live => credited = atExpiry)
    /\ credited = effects * Amount /\ effects <= 1
    /\ (phase \in {"Blocked", "Reading"} => held = Amount)
    /\ (phase \in {"Paid", "Recovered"} => settled = Amount)
    /\ (phase = "Recovered" => receipt = Amount)

NeverHeldAfterCredit == ~(phase = "Blocked" /\ credited = Amount)
NeverStale == ~(phase = "Reading" /\ receipt = 0 /\ credited = Amount /\ withdrawn = 37)
NeverPaid == phase # "Paid"
NeverRecovered == ~(phase = "Recovered" /\ atExpiry = Amount /\ withdrawn = 37)
==========================================================================
