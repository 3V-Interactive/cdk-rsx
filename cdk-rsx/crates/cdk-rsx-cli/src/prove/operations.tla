---- MODULE WorkflowOperations ----
EXTENDS WorkflowLifecycle, TLC
LOCAL Ops == INSTANCE @MODULE@

\* The app can branch on each observed transition. It must handle every
\* reachable transition, including errors. Omitting an outcome is a failed
\* check even when another transition from the same state is still enabled.
VARIABLE owner
Observation ==
    [node |-> node, name |-> task.name, kind |-> task.kind, phase |-> phase,
     visit |-> visit, attempt |-> attempt, transport |-> transport, safety |-> safety,
     committed |-> committed, waited |-> waited, route |-> route, retry |-> retry,
     logical |-> Logical, physical |-> physical, pending |-> pending,
     retained |-> retained, physicalSlots |-> PhysicalSlots,
     interleaved |-> interleaved, saved |-> saved, issued |-> issued,
     uncertain |-> uncertain, result |-> result, expired |-> expired,
     resolvedThrough |-> resolvedThrough, effects |-> effects]
Nonempty(choices) ==
    IF Assert(choices # {}, "Operation model omitted a reachable transition")
    THEN choices ELSE {}
OperationInit ==
    /\ Init
    /\ owner \in Nonempty(Ops!Initial(Observation))
OperationNext ==
    /\ Next
    /\ IF vars' = vars THEN UNCHANGED owner
       ELSE owner' \in Nonempty(Ops!Advance(owner, Observation, Observation'))
OperationSpec == OperationInit /\ [][OperationNext]_<<vars, owner>>
====
