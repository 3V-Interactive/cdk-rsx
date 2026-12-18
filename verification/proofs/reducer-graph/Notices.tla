------------------------------ MODULE Notices ------------------------------
EXTENDS NoticeRules
CONSTANT AcceptDuplicate
VARIABLES register, refused
Init == register = GraphInitial /\ refused = FALSE
Next == \E a \in GraphActions :
    LET r == GraphStep(register, a)
        duplicate == AcceptDuplicate /\ a[1] = register.last /\ a[1] > 0 /\ a[2] \in {0, 5}
    IN /\ register' = IF duplicate THEN [register EXCEPT !.count = @ + 1] ELSE r.state
       /\ refused' = (r.kind = "refusal" /\ ~duplicate)
Monotone == GraphInvariant(register)
NeverPublished == register.last # 3
NeverRefused == ~refused
============================================================================
