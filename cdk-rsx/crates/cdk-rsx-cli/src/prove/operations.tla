---- MODULE WorkflowOperations ----
EXTENDS @BASE@, TLC
LOCAL Ops == INSTANCE @MODULE@

\* The app can branch on each observed transition. It must handle every
\* reachable transition, including errors. Omitting an outcome is a failed
\* check even when another transition from the same state is still enabled.
VARIABLE owner
@OBSERVATION@
Nonempty(choices) ==
    IF Assert(choices # {}, "Operation model omitted a reachable transition")
    THEN choices ELSE {}
OperationInit ==
    /\ Init
    /\ owner \in Nonempty(Ops!Initial(Observation))
TaskStep ==
    /\ @NEXT@
    /\ IF vars' = vars THEN UNCHANGED owner
       ELSE owner' \in Nonempty(Ops!Advance(owner, Observation, Observation'))
@EXTERNAL@
OperationSpec == OperationInit /\ [][OperationNext]_<<vars, owner>>
====
