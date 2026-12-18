---------------------------- MODULE OwnerTrace ----------------------------
EXTENDS OwnerObservations

\* Cursor zero checks installation. Advance exactly one observed call per step.
\* A clock advance must preserve the projection before the call (checked in
\* the installed driver). Previous contains the prior observed query results.
VARIABLES cursor, previous

BeginTrace == /\ cursor = 0
              /\ previous = ObservedInitial

ReadNext ==
    \/ /\ cursor < Len(ObservedSteps)
       /\ cursor' = cursor + 1
       /\ previous' = IF cursor = 0 THEN ObservedInitial ELSE ObservedSteps[cursor].rows
    \/ /\ cursor = Len(ObservedSteps)
       /\ UNCHANGED <<cursor, previous>>

MatchesOwner ==
    IF cursor = 0 THEN Initial(previous)
    ELSE LET s == ObservedSteps[cursor]
         IN Step(previous, s.role, s.method, s.args, s.kind, s.answer, s.rows)

\* The expected patch is never supplied to Step. As a sensitivity check,
\* replace each scheduled commit's entire poststate by its prestate.
RejectsLostWrite ==
    IF cursor \in CommitIndices
    THEN LET s == ObservedSteps[cursor]
         IN ~Step(previous, s.role, s.method, s.args, s.kind, s.answer, previous)
    ELSE TRUE
=============================================================================
