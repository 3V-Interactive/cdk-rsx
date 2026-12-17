--------------------------- MODULE OwnerOrdered ---------------------------
EXTENDS Naturals, Sequences, FiniteSets, TLC

\* A map is a finite function. A set supplies its keys directly. Use
\* sequences of length zero or one for optional values and cursors.
Empty == [k \in {} |-> k]
Read(m, k) == IF k \in DOMAIN m THEN <<m[k]>> ELSE <<>>
Put(m, k, v) == [j \in DOMAIN m \cup {k} |-> IF j = k THEN v ELSE m[j]]
Remove(m, k) == [j \in DOMAIN m \ {k} |-> m[j]]
Edit(m, k, v) == IF k \in DOMAIN m THEN Put(m, k, v) ELSE m
Rows(m, ks) == [i \in DOMAIN ks |-> <<ks[i], m[ks[i]]>>]

\* Check separately on the whole key universe, including absent bounds
\* and deleted cursors. Before(x,y) means x is visited strictly before y.
StrictOrder(keys, Before(_, _)) ==
    /\ \A x \in keys : ~Before(x, x)
    /\ \A x, y \in keys : x # y => Before(x, y) # Before(y, x)
    /\ \A x, y, z \in keys : Before(x, y) /\ Before(y, z) => Before(x, z)

Unbounded == <<>>
Included(k) == <<k, TRUE>>
Excluded(k) == <<k, FALSE>>
BoundsOK(Before(_, _), low, high) ==
    IF low = Unbounded \/ high = Unbounded THEN TRUE
    ELSE Before(low[1], high[1]) \/ (low[1] = high[1] /\ (low[2] \/ high[2]))
Range(keys, Before(_, _), low, high) ==
    LET Inside(k) ==
            /\ low = Unbounded \/ Before(low[1], k) \/ (low[2] /\ k = low[1])
            /\ high = Unbounded \/ Before(k, high[1]) \/ (high[2] /\ k = high[1])
    IN IF Assert(BoundsOK(Before, low, high), "Invalid ordered range bounds")
       THEN {k \in keys : Inside(k)} ELSE {}

LOCAL Remaining(keys, Before(_, _), cursor) ==
    IF cursor = <<>> THEN keys ELSE {k \in keys : Before(cursor[1], k)}
LOCAL Least(keys, Before(_, _)) ==
    CHOOSE x \in keys : \A y \in keys : x = y \/ Before(x, y)
First(keys, Before(_, _)) ==
    IF keys = {} THEN <<>> ELSE <<Least(keys, Before)>>

\* The cursor is exclusive. A page may start after a key that no longer
\* exists. A zero limit is a read of zero keys, even on a nonempty book.
Page(keys, Before(_, _), cursor, limit) ==
    LET RECURSIVE Scan(_, _)
        Scan(rest, n) ==
            IF n = 0 \/ rest = {} THEN <<>>
            ELSE LET k == Least(rest, Before)
                 IN <<k>> \o Scan(rest \ {k}, n - 1)
    IN IF Assert(limit \in Nat /\ Len(cursor) <= 1, "Invalid page request")
       THEN Scan(Remaining(keys, Before, cursor), limit) ELSE <<>>

\* Independent of the selection algorithm. Check the returned sequence is
\* the exact prefix by cardinality, strict ordering and the unvisited cut.
PageOK(keys, Before(_, _), cursor, limit, observed) ==
    LET rest == Remaining(keys, Before, cursor)
        seen == {observed[i] : i \in DOMAIN observed}
    IN /\ limit \in Nat /\ Len(cursor) <= 1
       /\ Len(observed) = (IF Cardinality(rest) < limit THEN Cardinality(rest) ELSE limit)
       /\ seen \subseteq rest /\ Cardinality(seen) = Len(observed)
       /\ \A i, j \in DOMAIN observed : i < j => Before(observed[i], observed[j])
       /\ \A x \in seen, y \in rest \ seen : Before(x, y)
============================================================================
