--------------------------- MODULE ClockDesk -----------------------------
EXTENDS Naturals, TLC
C == INSTANCE ICClock
CONSTANT Fault
VARIABLES time, sentAt, phase, copies, receipt, effects, at, late
vars == <<time, sentAt, phase, copies, receipt, effects, at, late>>
Actors == {"a","b"}
Live(a) == C!Live(time, a, 2)
Init ==
    /\ time = C!Start(Actors, 0) /\ sentAt = 0 /\ phase = "new" /\ copies = 0
    /\ receipt = "empty" /\ effects = 0 /\ at = 0 /\ late = FALSE

Tick(a) ==
    /\ time[a] < 3 /\ time' = C!Advance(time, a, time[a]+1)
    /\ UNCHANGED <<sentAt, phase, copies, receipt, effects, at, late>>

\* Each sent copy is one identical business operation expiring at 2.
\* A single sender, one receiver, up to two copies, no ordering between
\* the two clocks. After an unknown answer one retry is allowed.
Send ==
    /\ phase \in {"new","unknown"} /\ Live("a")
    /\ phase' = IF phase = "new" THEN "waiting" ELSE "retry"
    /\ copies' = copies+1 /\ sentAt' = IF phase = "new" THEN time["a"] ELSE sentAt
    /\ UNCHANGED <<time, receipt, effects, at, late>>
Unknown ==
    /\ phase = "waiting" /\ phase' = "unknown"
    /\ UNCHANGED <<time, sentAt, copies, receipt, effects, at, late>>
Receive ==
    LET eligible == Live(IF Fault = "SenderTime" THEN "a" ELSE "b")
        pay == eligible /\ receipt # "paid"
    IN /\ copies > 0 /\ copies' = copies-1
       /\ receipt' = IF pay THEN "paid" ELSE receipt
       /\ effects' = IF pay THEN effects+1 ELSE effects
       /\ at' = IF pay THEN time["b"] ELSE at
       /\ late' = (late \/ (pay /\ ~Live("a")))
       /\ UNCHANGED <<time, sentAt, phase>>

\* B publishes a final answer before pruning. Empty after pruning is
\* unknown. Model an authenticated delivered answer in one step. The
\* final facts cannot change while the answer is in flight.
Resolve ==
    LET closed == ~Live("b") \/ (Fault = "LocalRelease" /\ ~Live("a"))
    IN /\ phase \in {"unknown","retry"}
       /\ receipt = "paid" \/ (closed /\ (receipt = "empty" \/ Fault = "TrustPruned"))
       /\ phase' = IF receipt = "paid" THEN "settled" ELSE "released"
       /\ UNCHANGED <<time, sentAt, copies, receipt, effects, at, late>>
Prune ==
    /\ receipt # "pruned"
    /\ ~Live(IF Fault = "EarlyEvict" THEN "a" ELSE "b")
    /\ receipt' = "pruned"
    /\ UNCHANGED <<time, sentAt, phase, copies, effects, at, late>>
Next == (\E a \in Actors : Tick(a)) \/ Send \/ Unknown \/ Receive \/ Resolve \/ Prune \/ UNCHANGED vars

Once == effects <= 1
Held == (phase = "released" => effects = 0) /\ (phase = "settled" => effects = 1)
Deadline == effects > 0 => at < 2
Finality == phase = "released" => ~Live("b")
NeverLate == ~(late /\ phase = "settled")
NeverReverse == ~(effects = 1 /\ at < sentAt /\ phase = "waiting")
NeverAhead == ~(phase = "released" /\ Live("a") /\ copies = 1)
NeverWaiting == ~(phase = "unknown" /\ receipt = "pruned" /\ effects = 1)
NeverTwo == ~(phase = "retry" /\ copies = 2)
NeverDrained == ~(phase = "released" /\ copies = 0 /\ time["b"] = 2)
==========================================================================
