----------------------------- MODULE ICChunks -----------------------------
EXTENDS Naturals, FiniteSets, Sequences, TLC
LOCAL I == INSTANCE ICInstall

\* Ordinary or rented subnet, excluding Cloud Engine admin permissions.
\* Store identity and capacity in distinct chunks. Supply the current
\* ICManagement target at each call. Every byte string is a sequence.
ChunkBytes == 1048576
LOCAL NoChunks == [h \in {} |-> <<>>]
Store(id, capacity) == [id |-> id, capacity |-> capacity, chunks |-> NoChunks]
Fits(length) == length \in 0..ChunkBytes
LOCAL Access(store, owner, who) ==
    /\ Assert(store.id = owner.id /\ store.capacity \in Nat, "Wrong store or capacity")
    /\ (who = owner.id \/ who \in owner.policy.controllers)
List(store, owner, who) ==
    LET ok == Access(store, owner, who)
    IN [ok |-> ok, hashes |-> IF ok THEN DOMAIN store.chunks ELSE {}]
Clear(store, owner, who) ==
    IF Access(store, owner, who)
    THEN [ok |-> TRUE, store |-> [store EXCEPT !.chunks = NoChunks]]
    ELSE [ok |-> FALSE, store |-> store]

\* Supply one trusted digest operator for uploads and assembly. charged
\* includes the cost of checking duplicates. room applies to new entries.
Upload(store, owner, who, bytes, digest(_), charged, room) ==
    LET h == digest(bytes)
        keys == DOMAIN store.chunks
        reject == [ok |-> FALSE, store |-> store, hashes |-> {}]
        accept(s) == [ok |-> TRUE, store |-> s, hashes |-> {h}]
    IN IF ~Access(store, owner, who) \/ ~charged \/ ~Fits(Len(bytes)) THEN reject
       ELSE IF h \in keys THEN
           IF Assert(store.chunks[h] = bytes, "Chunk digest collision") THEN accept(store) ELSE reject
       ELSE IF ~room \/ Cardinality(keys) >= store.capacity THEN reject
       ELSE accept([store EXCEPT !.chunks = [k \in keys \cup {h} |->
                        IF k = h THEN bytes ELSE store.chunks[k]]])

\* source is {} for the default (target) or {storeId}. The same sender
\* must control the target AND have store access on the same subnet.
Request(targetId, source, hashes, expected, mode, arg) ==
    [target |-> targetId, source |-> source, hashes |-> hashes,
     expected |-> expected, mode |-> mode, arg |-> arg]
Capture(store, owner, target, who, request, maxChunks) ==
    LET bound == /\ request.target = target.id /\ maxChunks \in Nat
                 /\ IF request.source = {} THEN owner.id = target.id ELSE request.source = {owner.id}
                 /\ (owner.id = target.id => owner = target)
        allowed == /\ Assert(bound, "Wrong chunked deployment target or source")
                   /\ Access(store, owner, who) /\ who \in target.policy.controllers
                   /\ owner.subnet = target.subnet /\ Len(request.hashes) <= maxChunks
    IN [ok |-> allowed, chunks |-> IF allowed THEN store.chunks ELSE NoChunks,
        target |-> target, sender |-> who, request |-> request]

\* Snapshot the store once per uninterrupted install attempt. An earlier
\* list is not a reservation. Later clears cannot change captured bytes.
\* The ordered list can repeat a hash and can omit other stored chunks.
RECURSIVE Join(_, _)
Join(chunks, hashes) ==
    IF hashes = <<>> THEN <<>> ELSE chunks[Head(hashes)] \o Join(chunks, Tail(hashes))

\* programs maps assembled bytes to valid ICInstall code projections.
\* Model final effects only. A replica can run pre-upgrade before a hash
\* failure and roll its writes back. Do not infer the cost or diagnostics.
Install(plan, old, digest(_), programs, profile, pre(_), start(_), init(_, _), post(_, _), fits(_)) ==
    LET q == plan.request
        reject(reason) == [outcome |-> reason, image |-> old]
        invokeInit(s) == init(s, q.arg)
        invokePost(s) == post(s, q.arg)
    IN IF ~plan.ok THEN reject("accessOrLimit")
       ELSE IF \E i \in DOMAIN q.hashes : q.hashes[i] \notin DOMAIN plan.chunks THEN reject("missing")
       ELSE LET bytes == Join(plan.chunks, q.hashes)
            IN IF digest(bytes) # q.expected THEN reject("hash")
               ELSE IF bytes \notin DOMAIN programs THEN reject("invalidCode")
               ELSE I!Apply(old, plan.target, plan.sender, q.mode, programs[bytes], profile,
                            pre, start, invokeInit, invokePost, fits)
=============================================================================
