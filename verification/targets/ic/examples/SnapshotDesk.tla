--------------------------- MODULE SnapshotDesk ---------------------------
EXTENDS Naturals, TLC
S == INSTANCE ICSnapshot
M == INSTANCE ICManagement
CONSTANT Fault
VARIABLES step, a, peer, check
vars == <<step, a, peer, check>>

\* A single immutable request, key 7 expiring at receiver time 2.
\* A takes and loads a backup only while stopped and fully drained.
\* B retains a receipt until expiry and does not roll back with A.
Image(n) == [heap |-> n, stable |-> n, key |-> 7, expires |-> 2]
Subject(id, subnet, owner) ==
    LET m == M!Target(id, subnet, M!Policy({owner}, {}, {}, FALSE), 10)
    IN S!Live([m EXCEPT !.phase = "stopped"], Image(0), 1, 3, {}, {"reader"}, FALSE)

Init ==
    /\ step = "pending" /\ a = Subject("a", "s", "owner")
    /\ peer = [calls |-> 0, effects |-> 0, seen |-> {}] /\ check = ""
Backup ==
    LET r == S!Take(a, "owner", 0, 1, TRUE)
    IN /\ step = "pending" /\ r.ok /\ a' = r.state /\ step' = "saved"
       /\ UNCHANGED <<peer, check>>

\* Each Pay abstracts a successful start, one round trip, and a
\* completed stop. Only version monotonicity at load is used below.
Pay ==
    LET applied == a.image.key \in peer.seen /\ Fault # "NoReceipt"
    IN /\ step \in {"saved", "restored"}
       /\ a' = [a EXCEPT !.version = @ + 5, !.image = Image(1), !.timer = 4]
       /\ peer' = [peer EXCEPT !.calls = @ + 1, !.seen = @ \cup {a.image.key},
                               !.effects = IF applied THEN @ ELSE @ + 1]
       /\ step' = IF step = "saved" THEN "paid" ELSE "replayed"
       /\ UNCHANGED check

Restore ==
    LET r == S!Load(a, a, "owner", 1, TRUE)
    IN /\ step = "paid" /\ r.ok /\ step' = "restored"
       /\ a' = [r.state EXCEPT !.timer = IF Fault = "RewindTimer" THEN 3 ELSE @,
                              !.version = IF Fault = "RewindVersion" THEN 1 ELSE @]
       /\ peer' = IF Fault = "RewindPeer" THEN [peer EXCEPT !.effects = 0] ELSE peer
       /\ UNCHANGED check

\* Alternative delayed delivery. B has already discarded its receipt.
AfterExpiry ==
    LET now == 2
        refuse == now >= a.image.expires /\ Fault # "SkipExpiry"
    IN /\ step = "restored" /\ step' = "expired"
       /\ peer' = [peer EXCEPT !.seen = {}, !.calls = @ + 1,
                               !.effects = IF refuse THEN @ ELSE @ + 1]
       /\ UNCHANGED <<a, check>>

\* Check transfer using live source/destination permissions, including
\* a destination with a live callback. The snapshot owner may change
\* controllers between taking and loading. Listing confers no write right.
Transfer(actor, subnet, revoked, otherOwner) ==
    LET src == IF revoked THEN [a EXCEPT !.target.policy.controllers = {}] ELSE a
        target == Subject("b", subnet, IF otherOwner THEN "other" ELSE actor)
        dst == [target EXCEPT !.image = Image(1), !.timer = 8, !.version = 9,
                  !.target.phase = "running", !.callbacks = {11}]
        source == IF Fault = "TrustViewer" THEN [src EXCEPT !.target.policy.controllers = {actor}] ELSE src
        receiver == IF Fault = "IgnoreDestination" /\ otherOwner /\ actor = "owner" /\ ~revoked /\ subnet = "s"
                    THEN [dst EXCEPT !.target.policy.controllers = {actor}] ELSE dst
        r == S!Load(receiver, source, actor, 1, TRUE)
        ok == actor = "owner" /\ subnet = "s" /\ ~revoked /\ ~otherOwner
        expected == IF ok THEN [dst EXCEPT !.image = Image(0), !.version = 10] ELSE dst
    IN /\ step = "saved"
       /\ step' = "transfer"
       /\ check' = IF r.ok # ok \/ r.state # expected THEN "wrong"
                   ELSE IF ok THEN "moved" ELSE IF revoked THEN "revoked"
                   ELSE IF actor = "reader" THEN "viewer" ELSE IF subnet # "s" THEN "otherSubnet"
                   ELSE "destinationDenied"
       /\ a' = r.state /\ UNCHANGED peer

Replace(ready) ==
    LET old == S!List(a, "reader")
        r == S!Take(a, "owner", 1, 1, ready)
        kept == IF ~ready /\ Fault = "DeleteFirst" THEN S!Delete(a, "owner", 1).state ELSE r.state
        id == IF ready THEN 2 ELSE 1
        gone == S!Delete(kept, "owner", id)
        valid == /\ old.ok /\ old.ids = {1} /\ ~S!List(a, "other").ok
                 /\ ~S!Take(a, "owner", 0, 1, TRUE).ok
                 /\ ~S!Take(a, "reader", 1, 1, TRUE).ok
                 /\ ~S!Delete(a, "reader", 1).ok
                 /\ r.ok = ready /\ S!List(kept, "owner").ids = {id}
                 /\ (ready \/ kept = a)
                 /\ gone.ok /\ ~S!Load(gone.state, gone.state, "owner", id, TRUE).ok
    IN /\ step = "paid" /\ step' = "replace" /\ a' = kept /\ UNCHANGED peer
       /\ check' = IF ~valid THEN "wrong" ELSE IF ready THEN "new" ELSE "old"

Next == Backup \/ Pay \/ Restore \/ AfterExpiry
        \/ (\E who \in {"owner", "reader"}, sub \in {"s", "t"}, lost, other \in BOOLEAN :
              Transfer(who, sub, lost, other))
        \/ (\E ready \in BOOLEAN : Replace(ready))
        \/ (step \in {"replayed", "expired", "transfer", "replace"} /\ UNCHANGED vars)

Once == peer.effects <= 1
LocalOnly == step = "restored" =>
    /\ a.image = Image(0) /\ a.timer = 4 /\ a.version > 6 /\ a.target.phase = "stopped"
    /\ peer.effects = 1 /\ peer.seen = {7}
SafeRetry == step = "replayed" => a.image = Image(1) /\ peer.calls = 2 /\ peer.effects = 1
CurrentAuthority == step = "transfer" => check # "wrong"
NoLostBackup == step = "replace" => check # "wrong"
NeverReplay == ~(step = "replayed" /\ peer.calls = 2 /\ peer.effects = 1)
NeverExpired == ~(step = "expired" /\ peer.seen = {} /\ peer.effects = 1)
NeverTransfer == ~(check = "moved" /\ a.callbacks = {11})
NeverRevoked == check # "revoked"
NeverViewer == check # "viewer"
NeverOffSubnet == check # "otherSubnet"
NeverDestinationDenied == check # "destinationDenied"
NeverReplaced == check # "new"
NeverKept == check # "old"
Trace == step \notin {"pending", "paid", "restored", "replayed"} \/
         PrintT(<<"BACKUP", step, a.image.heap, a.image.stable, a.timer, peer.calls, peer.effects>>)
==========================================================================
