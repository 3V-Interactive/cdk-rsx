---------------------------- MODULE OwnerChecks ---------------------------
EXTENDS Nested
VARIABLE app

Init == app = GraphInitial
Preference(a) == a \in Settings /\ app' = GraphStep(app, a).state
Publish(a) == a \in Notices /\ app' = GraphStep(app, a).state
Next == \E a \in GraphActions : Preference(a) \/ Publish(a)

\* Include modes outside the native graph without adding graph edges.
\* There is no admission gate on the local path. On the recorded path
\* the first business refusal precedes admission, which precedes a trap.
Modes(a, admitted, trap) ==
    LET m == app.chain.memory
        local == R!Transition(m, Owners, a, Reduce, trap)
        recorded == R!Dispatch(app.chain, Owners, a, Reduce, admitted, trap)
        refusal == IF a[1] <= m.last THEN 1 ELSE IF a[3] = 3 THEN 2
                   ELSE IF a[2] \in {m.directory[i][2] : i \in DOMAIN m.directory}
                        THEN 3 ELSE 0
    IN /\ L!Local(m, Owners, Required, a, Reduce, trap, local, Change, Together)
       /\ L!Recorded(app.chain, Owners, Required, a, Reduce, admitted, trap,
                     recorded, Change, Together)
       /\ local.kind = IF refusal # 0 THEN "refusal" ELSE IF trap THEN "trap" ELSE "commit"
       /\ local.reason = IF refusal # 0 THEN refusal ELSE ""
       /\ recorded.kind = IF refusal = 0 /\ ~admitted THEN "busy" ELSE local.kind
       /\ recorded.reason = local.reason
       /\ recorded.state.memory = IF admitted THEN local.state ELSE m

\* These malformed declarations must fail even when the same error
\* occurs in the required sequence. Also try losing just one child.
InvalidTrees ==
    LET m == app.chain.memory
    IN /\ ~L!Wiring(m, <<>>, <<>>)
       /\ ~L!Wiring(m, <<"count", "count">>, <<"count", "count">>)
       /\ ~L!Wiring(m, <<"missing">>, <<"missing">>)
       /\ ~L!Wiring(m, <<"last", "count">>, Required)

First == <<1,1,1>>
Second == <<2,2,2>>
MissingZone == <<2,1,3>>
Empty == app.compact = 1 /\ app.chain.history = <<>>
Populated == app.compact = 1 /\ app.chain.history = <<First>>

\* Overcounting satisfies every private state and change law on the first
\* notice. Use the same faulty reducer as the reference to isolate the
\* joint obligation from any disagreement with the supplied implementation.
Overcount(owner, mine, a) ==
    IF owner = "count" /\ mine = 0 THEN R!Accept(2) ELSE Reduce(owner, mine, a)
Overcounted == R!Dispatch(app.chain, Owners, First, Overcount, TRUE, FALSE)
PrivateOnly ==
    LET after == Overcounted.state.memory
    IN Empty =>
       /\ Overcounted.kind = "commit"
       /\ R!Frame(app.chain, Owners, First, Overcounted)
       /\ \A key \in DOMAIN Initial :
            /\ Private(key, after[key])
            /\ Change(key, Initial[key], First, after[key])
       /\ after.count = 2 /\ after.directory = <<First>> /\ ~Joint(after)

\* Extend the replay image with a passive fourth slice. The joint law
\* for notices says nothing about this slice, so the frame must cover it.
WithNeighbor ==
    LET m == app.chain.memory
        image == [key \in DOMAIN m \cup {"neighbor"} |->
                      IF key = "neighbor" THEN 7 ELSE m[key]]
    IN [app.chain EXCEPT !.memory = image]
NoticeOnly(before, a, after) == Joint(after)
AdjacentResult == R!Dispatch(WithNeighbor, Owners, Second, Reduce, TRUE, FALSE)
AdjacentLaw(actual) ==
    L!Recorded(WithNeighbor, Owners, Required, Second, Reduce, TRUE, FALSE,
               actual, Change, NoticeOnly)

Safety ==
    /\ GraphInvariant(app)
    /\ \A a \in Notices, admitted, trap \in BOOLEAN : Modes(a, admitted, trap)
    /\ InvalidTrees
    /\ PrivateOnly
    /\ AdjacentLaw(AdjacentResult)

\* A false "never" needs a real path from Init. The directory refuses
\* after a nontrivial prefix, despite no space and an armed trap.
NeverCommitted == ~(app.compact = 1 /\ app.chain.history = <<First, Second>>)
NeverStopped ==
    LET firstTwo == R!Transition(app.chain.memory, <<"last","count">>, MissingZone, Reduce, FALSE)
        late == R!Dispatch(app.chain, Owners, MissingZone, Reduce, FALSE, TRUE)
        busy == R!Dispatch(app.chain, Owners, Second, Reduce, FALSE, TRUE)
        trap == R!Dispatch(app.chain, Owners, Second, Reduce, TRUE, TRUE)
    IN ~(Populated /\ firstTwo.kind = "commit" /\ firstTwo.state.count = 2
         /\ late.kind = "refusal" /\ late.reason = 2
         /\ busy.kind = "busy" /\ trap.kind = "trap"
         /\ late.state = app.chain /\ busy.state = app.chain /\ trap.state = app.chain)

\* Each control must violate its own invariant after at least one step.
PrivateLaw ==
    Populated => L!State([app.chain.memory EXCEPT !.directory[1][3] = 3], Private, Joint)

JointLaw ==
    Empty => L!Recorded(app.chain, Owners, Required, First, Overcount, TRUE, FALSE,
                        Overcounted, Change, Together)

\* Swap a valid zone in only the child. Serial, total, row count and zone
\* membership still agree. Only the child's common-action law can detect it.
WrongZone(owner, mine, a) ==
    IF owner = "directory" THEN Reduce(owner, mine, [a EXCEPT ![3] = 2])
    ELSE Reduce(owner, mine, a)
WellFormed(before, a, after) == L!State(after, Private, Joint)
ChildLaw ==
    LET m == app.chain.memory
        actual == R!Transition(m, Owners, First, WrongZone, FALSE)
    IN Empty => L!Local(m, Owners, Required, First, WrongZone, FALSE,
                        actual, Change, WellFormed)

OwnerOrder ==
    LET swapped == <<"last", "directory", "count">>
        actual == R!Dispatch(app.chain, swapped, First, Reduce, TRUE, FALSE)
    IN Empty => L!Recorded(app.chain, swapped, Required, First, Reduce, TRUE, FALSE,
                           actual, Change, Together)

LocalFrame ==
    LET flip == <<0,0,0>>
        result == R!Transition(app, DisplayOwners, flip, Display, FALSE)
        leak == [result EXCEPT !.state.chain.memory.count = 0]
    IN Populated => L!Local(app, DisplayOwners, <<"compact">>, flip, Display, FALSE,
                            leak, SetDisplay, DisplayOnly)

RecordedFrame ==
    Populated => AdjacentLaw([AdjacentResult EXCEPT !.state.memory.neighbor = 8])

RefusalOrder ==
    LET result == R!Dispatch(app.chain, Owners, MissingZone, Reduce, FALSE, TRUE)
        wrong == [result EXCEPT !.kind = "busy", !.reason = ""]
    IN Populated => L!Recorded(app.chain, Owners, Required, MissingZone, Reduce, FALSE, TRUE,
                               wrong, Change, Together)

LocalRefusal ==
    LET m == app.chain.memory
        result == R!Transition(m, Owners, MissingZone, Reduce, FALSE)
        leak == [result EXCEPT !.state.count = 2]
    IN Populated => L!Local(m, Owners, Required, MissingZone, Reduce, FALSE,
                            leak, Change, Together)

BusyFrame ==
    LET result == R!Dispatch(app.chain, Owners, Second, Reduce, FALSE, FALSE)
        leak == [result EXCEPT !.state.memory.last = 2]
    IN Populated => L!Recorded(app.chain, Owners, Required, Second, Reduce, FALSE, FALSE,
                               leak, Change, Together)

TrapFrame ==
    LET result == R!Dispatch(app.chain, Owners, Second, Reduce, TRUE, TRUE)
        leak == [result EXCEPT !.state.history = Append(@, Second)]
    IN Populated => L!Recorded(app.chain, Owners, Required, Second, Reduce, TRUE, TRUE,
                               leak, Change, Together)
===========================================================================
