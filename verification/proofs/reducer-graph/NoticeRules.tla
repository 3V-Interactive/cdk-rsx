------------------------------ MODULE NoticeRules ------------------------------
EXTENDS Naturals
\* The first coordinate is a notice number. The second selects an example
\* text pair. 0 = ordinary, 1..4 = invalid, 5 = both exactly at their limits.
GraphInitial == 0
GraphActions == {<<n, text>> : n \in 0..3, text \in 0..5}
Refused(last, why) == [kind |-> "refusal", state |-> last, reason |-> why]
GraphStep(last, a) ==
    IF a[1] = 0 \/ a[2] \in 1..4 THEN Refused(last, 1)
    ELSE IF a[1] <= last THEN Refused(last, 2)
    ELSE [kind |-> "commit", state |-> a[1], reason |-> 0]

GraphLabel(a) == a
GraphResult(result) == <<result.reason>>
GraphProject(last) == <<last>>
GraphInvariant(last) ==
    /\ last \in 0..3
    /\ \A a \in GraphActions :
          LET r == GraphStep(last, a)
          IN IF r.kind = "commit" THEN r.state > last ELSE r.state = last

============================================================================
