------------------------------ MODULE Notices ------------------------------
EXTENDS NoticeRules
VARIABLE register
Init == register = GraphInitial
Next == \E a \in GraphActions : register' = GraphStep(register, a).state
Monotone == GraphInvariant(register)
NeverPublished == register.last # 3
============================================================================
