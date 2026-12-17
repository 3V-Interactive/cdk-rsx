------------------------------- MODULE Nested -------------------------------
EXTENDS Integers, FiniteSets, Sequences
R == INSTANCE Rechain

\* The action consists of an increasing serial, a road, and a zone.
\* A zero serial selects a separate Store method for presentation preferences.
Children == <<"count", "directory">>
Owners == <<"last">> \o Children
Initial == [last |-> 0, count |-> 0, directory |-> <<>>]
GraphInitial == [chain |-> R!Start(Initial), compact |-> 0]
Notices == {<<n,k,z>> : n \in 1..3, k \in 1..2, z \in 1..3}
GraphActions == Notices \cup {<<0,0,b>> : b \in 0..1}
GraphLabel(a) == a
GraphResult(r) == <<r.reply>>

Reduce(owner, data, a) ==
    CASE owner = "last" -> IF a[1] <= data THEN R!Refuse(1) ELSE R!Accept(a[1])
      [] owner = "count" -> R!Accept(data+1)
      [] OTHER -> IF a[3] \notin {1,2} THEN R!Refuse(2)
                  ELSE IF \E i \in DOMAIN data : data[i][2] = a[2] THEN R!Refuse(3)
                  ELSE R!Accept(Append(data,a))

Display(owner, before, a) == R!Accept(a[3])

\* The local instance stores just the business data. When history has
\* room, the recorded path must agree on every decision and resulting row.
SameDecision(s,a) ==
    LET local == R!Transition(s.chain.memory, Owners, a, Reduce, FALSE)
        recorded == R!Dispatch(s.chain, Owners, a, Reduce, TRUE, FALSE)
    IN /\ local.kind = recorded.kind
       /\ local.reason = recorded.reason
       /\ local.state = recorded.state.memory

\* Separate kit checks. Apply the same domain rules without a chain.
\* An absent zone refuses after the earlier owners have prepared. A trap
\* must discard a real change, even when compact display is already on.
LocalRollback(s) ==
    LET m == s.chain.memory
        bad == <<m.last+1, 1, 3>>
        flip == <<0, 0, 1-s.compact>>
    IN /\ R!Transition(m, Owners, bad, Reduce, FALSE) =
            [kind |-> "refusal", reason |-> 2, state |-> m]
       /\ R!Transition(s, <<"compact">>, flip, Display, TRUE) =
            [kind |-> "trap", reason |-> "", state |-> s]

GraphStep(s,a) ==
    IF a[1] = 0 THEN
        LET d == R!Transition(s, <<"compact">>, a, Display, FALSE)
        IN [kind |-> d.kind, state |-> d.state, reply |-> -1]
    ELSE LET d == R!Dispatch(s.chain, Owners, a, Reduce, TRUE, FALSE)
         IN [kind |-> d.kind, state |-> [s EXCEPT !.chain = d.state],
             reply |-> IF d.kind = "commit" THEN Len(s.chain.history) ELSE d.reason]

GraphInvariant(s) ==
    LET m == s.chain.memory
        rows == m.directory
    IN /\ s.compact \in {0,1}
       /\ \A a \in Notices : SameDecision(s,a)
       /\ LocalRollback(s)
       /\ R!Replays(Initial, Owners, Reduce, s.chain)
       /\ m.count = Len(rows)
       /\ m.last = IF rows = <<>> THEN 0 ELSE rows[Len(rows)][1]
       /\ rows = s.chain.history
       /\ \A i \in DOMAIN rows : rows[i][3] \in {1,2}
       /\ Cardinality({rows[i][2] : i \in DOMAIN rows}) = Len(rows)
       /\ \A i,j \in DOMAIN rows : i < j => rows[i][1] < rows[j][1]

\* At most two live rows by unique road. Index ties break by primary ID.
Flatten(rows) == CASE Len(rows) = 0 -> <<>>
                  [] Len(rows) = 1 -> rows[1]
                  [] OTHER -> rows[1] \o rows[2]
Index(rows, col) ==
    LET keys == [i \in DOMAIN rows |-> <<rows[i][col],rows[i][1]>>]
    IN IF Len(rows) = 2 /\ keys[1][1] > keys[2][1]
       THEN keys[2] \o keys[1] ELSE Flatten(keys)
GraphProject(s) ==
    LET m == s.chain.memory
    IN <<m.last,m.count,s.compact>> \o Flatten(m.directory) \o <<-2>> \o
       Index(m.directory,2) \o <<-2>> \o Index(m.directory,3) \o <<-2>> \o
       Flatten(s.chain.history)
============================================================================
