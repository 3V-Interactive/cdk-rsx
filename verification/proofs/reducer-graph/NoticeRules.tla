------------------------------ MODULE NoticeRules ------------------------------
EXTENDS Naturals
\* The first coordinate is a notice number. The second selects an example
\* text pair. 0 = ordinary, 1..4 = invalid, 5 = both exactly at their limits.
GraphActions == {<<n, text>> : n \in 0..3, text \in 0..5}
\* Skipping numbers is legal. The last number does not tell us how many
\* notices were accepted or what index the next successful append returns.
GraphInitial == [last |-> 0, count |-> 0]
Refused(s, why) == [kind |-> "refusal", state |-> s, reply |-> why]
GraphStep(s, a) ==
    IF a[1] = 0 \/ a[2] \in 1..4 THEN Refused(s, 1)
    ELSE IF a[1] <= s.last THEN Refused(s, 2)
    ELSE [kind |-> "commit", state |-> [last |-> a[1], count |-> s.count + 1],
          reply |-> s.count]

GraphLabel(a) == a
GraphResult(result) == <<result.reply>>
GraphProject(s) == <<s.last, s.count>>
GraphInvariant(s) ==
    /\ s.last \in 0..3
    /\ s.count \in 0..s.last
    /\ \A a \in GraphActions :
          LET r == GraphStep(s, a)
          IN IF r.kind = "commit"
             THEN r.state.last > s.last /\ r.state.count = s.count + 1
             ELSE r.state = s

============================================================================
