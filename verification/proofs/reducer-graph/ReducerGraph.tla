--------------------------- MODULE ReducerGraph ----------------------------
EXTENDS Integers, FiniteSets, Sequences, TLC
App == INSTANCE RG_APP_MODULE

\* Record each attempted input, including self-loops and competing outcomes
\* with the same destination. TLC deduplicates states, not these observations.
VARIABLE current

Vector(v) == IF Assert(v \in Seq(Int), "Graph coordinates must be integer tuples")
             THEN ToString(v) ELSE ""

Init ==
    /\ current = App!GraphInitial
    /\ PrintT("RG|initial|" \o Vector(App!GraphProject(current)) \o "|" \o
              ToString(Cardinality(App!GraphActions)))
    /\ \A a \in App!GraphActions : PrintT("RG|action|" \o Vector(App!GraphLabel(a)))

Apply(a) ==
    LET r == App!GraphStep(current, a)
    IN /\ current' = r.state
       /\ Assert(r.kind = "commit" \/ current' = current, "A non-commit changed state")
       /\ PrintT("RG|step|" \o Vector(App!GraphProject(current)) \o "|" \o
                 Vector(App!GraphLabel(a)) \o "|" \o r.kind \o "|" \o
                 Vector(App!GraphResult(r)) \o "|" \o Vector(App!GraphProject(current')))

Next == \E a \in App!GraphActions : Apply(a)
Invariant == App!GraphInvariant(current)
=============================================================================
