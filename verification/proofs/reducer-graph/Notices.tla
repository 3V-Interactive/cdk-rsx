------------------------------ MODULE Notices ------------------------------
EXTENDS NoticeRules
VARIABLE number
Init == number = GraphInitial
Next == \E a \in GraphActions : number' = GraphStep(number, a).state
Monotone == GraphInvariant(number)
NeverPublished == number # 3
============================================================================
