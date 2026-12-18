-------------------------- MODULE SequenceGraph --------------------------
EXTENDS Naturals, Sequences
Q == INSTANCE OwnerSequences

\* The same logical deque is maintained by a Queue and a Vec.
GraphInitial == <<>>
GraphActions == {<<op,x>> : op \in 1..4, x \in 0..1}
                \cup {<<op,x>> : op \in 5..8, x \in 0..3}
                \cup {<<9,0>>, <<10,0>>}
GraphLabel(a) == a
GraphProject(s) == <<Len(s)>> \o s
GraphResult(r) == r.reply
GraphInvariant(s) == Len(s) <= 3 /\ s \in Seq(0..1)
Zero(x) == x = 0

GraphStep(s, a) ==
    LET op == a[1]
        x == a[2]
        n == Len(s)
        outcome(kind, state, reply) == [kind |-> kind, state |-> state, reply |-> reply]
        ok(v) == outcome("commit", v, <<>>)
        pop(v) == outcome("commit", v.state, v.reply)
        refuse == outcome("refusal", s, <<>>)
        prefix == Q!RetireFront(s, x, Zero)
    IN IF op \in 1..3 /\ n = 3 THEN outcome("busy", s, <<>>)
       ELSE CASE op = 1 -> ok(Q!PushFront(s, x))
              [] op = 2 -> ok(Q!PushBack(s, x))
              [] op = 3 -> ok(Q!Insert(s, n \div 2, x))
              [] op = 4 -> IF n = 0 THEN refuse ELSE ok(Q!Replace(s, n \div 2, x))
              [] op = 5 -> IF x >= n THEN refuse
                      ELSE outcome("commit", Q!Remove(s, x), Q!Get(s, x))
              [] op = 6 -> outcome("commit", prefix.state, prefix.retired)
              [] op = 7 -> ok(Q!Take(s, x))
              [] op = 8 -> outcome("commit", s, Q!Get(s, x))
              [] op = 9 -> pop(Q!PopFront(s))
              [] op = 10 -> pop(Q!PopBack(s))
=============================================================================
