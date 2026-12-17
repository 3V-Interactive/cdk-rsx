------------------------------- MODULE Nested -------------------------------
EXTENDS Integers, FiniteSets, Sequences
R == INSTANCE Rechain
L == INSTANCE OwnerLaws

\* The action consists of an increasing serial, a road, and a zone.
\* A zero serial selects a separate Store method for presentation preferences.
Children == <<"count", "directory">>
Owners == <<"last">> \o Children
Required == <<"last", "count", "directory">>
DisplayOwners == <<"compact">>
Initial == [last |-> 0, count |-> 0, directory |-> <<>>]
GraphInitial == [chain |-> R!Start(Initial), compact |-> 0]
Notices == {<<n,k,z>> : n \in 1..3, k \in 1..2, z \in 1..3}
Settings == {<<0,0,b>> : b \in 0..1}
GraphActions == Notices \cup Settings
GraphLabel(a) == a
GraphResult(r) == <<r.reply>>

Reduce(owner, data, a) ==
    CASE owner = "last" -> IF a[1] <= data THEN R!Refuse(1) ELSE R!Accept(a[1])
      [] owner = "count" -> R!Accept(data+1)
      [] owner = "directory" ->
           IF a[3] \notin {1,2} THEN R!Refuse(2)
           ELSE IF \E i \in DOMAIN data : data[i][2] = a[2] THEN R!Refuse(3)
           ELSE R!Accept(Append(data,a))

Display(owner, before, a) == R!Accept(a[3])

\* Each private law can be checked with only that owner's projection.
Private(owner, data) ==
    CASE owner = "last" -> data \in 0..3
      [] owner = "count" -> data \in 0..2
      [] owner = "directory" ->
           /\ \A i \in DOMAIN data : data[i] \in Notices /\ data[i][3] \in {1,2}
           /\ Cardinality({data[i][2] : i \in DOMAIN data}) = Len(data)
           /\ \A i,j \in DOMAIN data : i < j => data[i][1] < data[j][1]

Joint(m) ==
    /\ m.count = Len(m.directory)
    /\ m.last = IF m.directory = <<>> THEN 0 ELSE m.directory[Len(m.directory)][1]

\* Monotonicity alone permits overcounting. The joint law and one new
\* directory row together require exactly one increment.
Change(owner, old, a, next) ==
    CASE owner = "last" -> next > old /\ next = a[1]
      [] owner = "count" -> next > old
      [] owner = "directory" -> next = Append(old, a)

Together(before, a, after) ==
    /\ L!State(after, Private, Joint)
    /\ after.directory[before.count+1] = a

SetDisplay(owner, old, a, next) == owner = "compact" /\ next = a[3]
DisplayOnly(before, a, after) == after.chain = before.chain /\ after.compact \in {0,1}

GraphStep(s,a) ==
    IF a[1] = 0 THEN
        LET d == R!Transition(s, DisplayOwners, a, Display, FALSE)
        IN [kind |-> d.kind, state |-> d.state, reply |-> -1]
    ELSE LET d == R!Dispatch(s.chain, Owners, a, Reduce, TRUE, FALSE)
         IN [kind |-> d.kind, state |-> [s EXCEPT !.chain = d.state],
             reply |-> IF d.kind = "commit" THEN Len(s.chain.history) ELSE d.reason]

\* Check the actual graph result. With space available, the unlogged tree
\* must agree on every decision and resulting row.
SameDecision(s,a) ==
    LET m == s.chain.memory
        local == R!Transition(m, Owners, a, Reduce, FALSE)
        edge == GraphStep(s,a)
        recorded == [kind |-> edge.kind, state |-> edge.state.chain,
                     reason |-> IF edge.kind = "refusal" THEN edge.reply ELSE ""]
    IN /\ L!Local(m, Owners, Required, a, Reduce, FALSE, local, Change, Together)
       /\ L!Recorded(s.chain, Owners, Required, a, Reduce, TRUE, FALSE,
                     recorded, Change, Together)
       /\ local.kind = recorded.kind
       /\ local.reason = recorded.reason
       /\ local.state = recorded.state.memory
       /\ edge.state.compact = s.compact
       /\ (edge.kind = "commit" => edge.reply = Len(s.chain.history))

DisplayStep(s, a) ==
    LET edge == GraphStep(s,a)
        actual == [kind |-> edge.kind, state |-> edge.state, reason |-> ""]
    IN /\ edge.reply = -1
       /\ L!Local(s, DisplayOwners, <<"compact">>, a, Display, FALSE,
                  actual, SetDisplay, DisplayOnly)

\* An absent zone refuses after the earlier owners have prepared. A trap
\* must discard a real change, even when compact display is already on.
LocalRollback(s) ==
    LET m == s.chain.memory
        bad == <<m.last+1, 1, 3>>
        flip == <<0, 0, 1-s.compact>>
    IN /\ R!Transition(m, Owners, bad, Reduce, FALSE) =
            [kind |-> "refusal", reason |-> 2, state |-> m]
       /\ R!Transition(s, DisplayOwners, flip, Display, TRUE) =
            [kind |-> "trap", reason |-> "", state |-> s]

GraphInvariant(s) ==
    LET m == s.chain.memory
    IN /\ s.compact \in {0,1}
       /\ L!State(m, Private, Joint)
       /\ \A a \in Notices : SameDecision(s,a)
       /\ \A a \in Settings : DisplayStep(s,a)
       /\ LocalRollback(s)
       /\ R!Replays(Initial, Owners, Reduce, s.chain)
       /\ m.directory = s.chain.history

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
