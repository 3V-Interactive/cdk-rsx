\* node identifies the step just taken, cursor the state at each slot.
Observation ==
    [node |-> node, name |-> State(node).name, kind |-> State(node).kind,
     phase |-> phase, committed |-> committed, cursor |-> cursor, progress |-> progress,
     used |-> used, remaining |-> remaining, joined |-> joined, rejected |-> rejected,
     continuation |-> Continuation, branches |-> Branches,
     names |-> [i \in Slots |-> Task(i).name],
     safety |-> [i \in Slots |-> Safety(i)]]
