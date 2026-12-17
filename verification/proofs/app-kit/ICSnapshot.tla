--------------------------- MODULE ICSnapshot -----------------------------
EXTENDS Naturals, FiniteSets, TLC

\* Regular application subnet. target comes from ICManagement, with
\* current controllers. Snapshot visibility is independent of status.
\* image is the app projection of the binary, Wasm globals and heap,
\* stable memory, certified data and chunk store. Keep system queues,
\* permissions, clock, effects on peers and balances OUTSIDE image.
Live(target, image, version, timer, callbacks, viewers, public) ==
    [target |-> target, image |-> image, version |-> version, timer |-> timer,
     callbacks |-> callbacks, viewers |-> viewers, public |-> public,
     saved |-> {}, fresh |-> 1]

LOCAL Controls(s, who) == who \in s.target.policy.controllers
LOCAL Ids(s) == {x.id : x \in s.saved}
LOCAL Without(s, id) == {x \in s.saved : x.id # id}
LOCAL Result(s, ok) == [state |-> s, ok |-> ok]

List(s, who) ==
    LET allowed == Controls(s, who) \/ s.public \/ who \in s.viewers
    IN [ok |-> allowed, ids |-> IF allowed THEN Ids(s) ELSE {}]

\* Snapshot IDs are scoped to one owner. 0 means no replacement.
\* ready summarizes valid code, capacity, funding and other resource
\* checks. No optional uninstall. Failed replacement keeps the old ID.
Take(s, who, replace, limit, ready) ==
    LET room == IF replace = 0 THEN Cardinality(s.saved) < limit ELSE replace \in Ids(s)
        entry == [id |-> s.fresh, version |-> s.version, image |-> s.image, timer |-> s.timer]
    IN IF Controls(s, who) /\ ready /\ room
       THEN Result([s EXCEPT !.saved = Without(s, replace) \cup {entry}, !.fresh = @ + 1], TRUE)
       ELSE Result(s, FALSE)

Delete(s, who, id) ==
    IF Controls(s, who) /\ id \in Ids(s)
    THEN Result([s EXCEPT !.saved = Without(s, id)], TRUE)
    ELSE Result(s, FALSE)

\* Only snapshots made with Take, never uploaded metadata. Loading such
\* a snapshot preserves the target's CURRENT timer, even if it is zero.
\* No post-upgrade code runs. The caller must model the risk to live
\* callbacks. Stopping is a client policy, not an admission requirement.
Load(dst, src, who, id, ready) ==
    LET same == src.target.id = dst.target.id
        allowed == /\ Assert(~same \/ dst = src, "Use current state for both roles")
                   /\ src.target.subnet = dst.target.subnet
                   /\ Controls(dst, who) /\ Controls(src, who)
                   /\ id \in Ids(src) /\ ready
    IN IF allowed
       THEN LET snap == CHOOSE x \in src.saved : x.id = id
            IN Result([dst EXCEPT !.image = snap.image, !.version = @ + 1], TRUE)
       ELSE Result(dst, FALSE)
==========================================================================
