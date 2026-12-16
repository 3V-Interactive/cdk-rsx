------------------------ MODULE TransactionExpiry ------------------------
EXTENDS Naturals, Sequences
CONSTANT Bug
VARIABLES now, ring, phase, effects, suppressed, refused
vars == <<now, ring, phase, effects, suppressed, refused>>

\* Each name denotes one complete immutable request, including its body,
\* business identity and original deadline. A is the tracked transaction.
Ids == {"A", "B", "C"}
Origin(id) == IF id = "C" THEN 1 ELSE 0
Expires(id) == Origin(id) + 2
Live(id) == Origin(id) <= now /\ now < Expires(id)
Stored(id) == \E i \in 1..Len(ring) : ring[i] = id
Space == IF Len(ring) < 2 THEN TRUE ELSE Bug = "DropLive" \/ now >= Expires(Head(ring))
Insert(id) == Append(IF Len(ring) < 2 THEN ring ELSE Tail(ring), id)

Init ==
    /\ now = 0 /\ ring = <<>> /\ phase = "Sent"
    /\ effects = 0 /\ suppressed = FALSE /\ refused = FALSE

Tick ==
    /\ now < 3 /\ now' = now + 1
    /\ UNCHANGED <<ring, phase, effects, suppressed, refused>>

\* An attempt can disappear or commit without a usable reply. The caller
\* cannot distinguish those outcomes. Every retry carries exactly A.
InFlight == phase \in {"Sent", "Retry"}
Lost ==
    /\ InFlight /\ phase' = "Unknown"
    /\ UNCHANGED <<now, ring, effects, suppressed, refused>>
QueueRetry ==
    /\ phase = "Unknown" /\ Live("A") /\ phase' = "Retry"
    /\ UNCHANGED <<now, ring, effects, suppressed, refused>>

\* Receipt lookup, capacity check and effect share one receiver step.
\* The expiry decision uses receiver time here, even after a queued retry.
Receive ==
    /\ InFlight /\ UNCHANGED <<now, refused>>
    /\ IF Bug # "SkipExpiry" /\ ~Live("A")
       THEN \* Observe expiry of a retry without a receipt. The result is
            \* independent of whether the caller's original attempt applied.
            /\ phase' = IF phase = "Retry" /\ ~Stored("A")
                        THEN IF now = Expires("A") THEN "AtExpiry" ELSE "Late"
                        ELSE "Unknown"
            /\ UNCHANGED <<ring, effects, suppressed>>
       ELSE /\ phase' = "Unknown"
            /\ IF Stored("A")
               THEN /\ suppressed' = TRUE /\ UNCHANGED <<ring, effects>>
               ELSE /\ UNCHANGED suppressed
                    /\ IF Space
                       THEN /\ ring' = Insert("A") /\ effects' = effects + 1
                       ELSE UNCHANGED <<ring, effects>>

\* Other live requests compete for the same two FIFO slots. Record pressure
\* only when admission would displace A. A refusal consumes no slot.
Compete(id) ==
    /\ Live(id) /\ ~Stored(id)
    /\ UNCHANGED <<now, phase, effects, suppressed>>
    /\ IF Space
       THEN /\ ring' = Insert(id) /\ UNCHANGED refused
       ELSE /\ refused' = (refused \/ Head(ring) = "A") /\ UNCHANGED ring

Hold == UNCHANGED vars
Next == Tick \/ Lost \/ QueueRetry \/ Receive \/ Compete("B") \/ Compete("C") \/ Hold

Rings == {<<>>} \cup {<<x>> : x \in Ids}
         \cup ({<<x, y>> : x, y \in Ids} \ {<<x, x>> : x \in Ids})
AtMostOnce == effects <= 1
Inductive ==
    /\ now \in 0..3 /\ ring \in Rings
    /\ phase \in {"Sent", "Unknown", "Retry", "AtExpiry", "Late"}
    /\ suppressed \in BOOLEAN /\ refused \in BOOLEAN
    /\ effects \in 0..1
    /\ Stored("A") => effects = 1
    /\ (effects = 1 /\ Live("A")) => Stored("A")

\* Check the actual successors without filtering them by the candidate.
Closed == ~ENABLED (Next /\ ~Inductive')
NoExpiredEffect == ~ENABLED (Next /\ now >= Expires("A") /\ effects' > effects)

\* These two witnesses include a lost result, duplicate suppression, capacity
\* refusal, reuse by C and a retry rejected after A's receipt is gone.
Reused == suppressed /\ refused /\ effects = 1 /\ ring = <<"B", "C">>
NeverAtExpiry == ~(Reused /\ phase = "AtExpiry")
NeverLate == ~(Reused /\ phase = "Late")
\* The same late rejection and final receipts with no effect at all.
NeverLateUnapplied == ~(effects = 0 /\ ring = <<"B", "C">> /\ phase = "Late")
=============================================================================
