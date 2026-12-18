------------------------------ MODULE BookRules ------------------------------
EXTENDS Naturals
\* Both the asynchronous design and the owner comparison use this rule.
Covered(funds, free, held, paid, drawn, credit) ==
    /\ free + held + paid + drawn = funds
    /\ paid <= credit /\ credit <= paid + held

\* Public calls at stable observation points. A submit below includes the
\* vault's committed credit and the withheld acknowledgement. Reconcile
\* includes the matching receipt, resolution and completed local settle.
\* A deadline label of 0 on submit is expired. 1 and 2 are distinct live times.
Setup == <<0,0,0,0>>
Recover == <<3,0,0,0>>
GraphActions == {Setup, <<1,7,37,0>>, <<1,7,37,1>>, <<1,7,38,1>>, <<1,8,26,2>>,
                 <<2,0,37,0>>, <<2,0,64,0>>, Recover}
GraphInitial == [free |-> 0, held |-> 0, paid |-> 0, drawn |-> 0, id |-> 0,
                 amount |-> 0, deadline |-> 0, credit |-> 0, peer |-> 0,
                 value |-> 0, until |-> 0, blocked |-> 0]
FundsOf(s) == s.free + s.held + s.paid + s.drawn
CommitCall(s) == [kind |-> "commit", state |-> s, reply |-> 1]
DenyCall(s) == [kind |-> "refusal", state |-> s, reply |-> 0]
GraphStep(s, a) ==
    CASE a = Setup /\ FundsOf(s) = 0 ->
             CommitCall([s EXCEPT !.free = 100])
      [] a[1] = 1 /\ s.held = 0 /\ a[2] > s.id /\ a[3] \in 1..s.free /\ a[4] > 0 ->
             CommitCall([s EXCEPT !.free = @ - a[3], !.held = a[3], !.id = a[2],
                                  !.amount = a[3], !.deadline = a[4], !.credit = @ + a[3],
                                  !.peer = a[2], !.value = a[3], !.until = a[4], !.blocked = 1])
      [] a[1] = 2 /\ s.drawn = 0 /\ a[3] \in 1..s.free ->
             CommitCall([s EXCEPT !.free = @ - a[3], !.drawn = a[3]])
      [] a = Recover /\ s.blocked = 1 ->
             CommitCall([s EXCEPT !.paid = @ + s.held, !.held = 0, !.blocked = 0])
      [] OTHER -> DenyCall(s)

GraphLabel(a) == a
GraphResult(result) == <<result.reply>>
GraphProject(s) == <<s.free, s.held, s.paid, s.drawn, s.id, s.amount, s.deadline,
                     s.credit, s.peer, s.value, s.until, s.blocked>>
GraphInvariant(s) ==
    /\ Covered(IF s = GraphInitial THEN 0 ELSE 100, s.free, s.held, s.paid, s.drawn, s.credit)
    /\ <<s.id, s.amount, s.deadline>> = <<s.peer, s.value, s.until>>
    /\ s.credit = s.paid + s.held
    /\ (s.blocked = 1) = (s.held > 0)
=============================================================================
