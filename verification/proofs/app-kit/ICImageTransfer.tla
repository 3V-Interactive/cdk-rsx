------------------------- MODULE ICImageTransfer -------------------------
EXTENDS Integers, Sequences, TLC
LOCAL S == INSTANCE ICSnapshot
LOCAL B == INSTANCE ICStable
LOCAL K == INSTANCE ICChunks

\* Use this module's Take and Load for a catalog mixing ordinary and
\* uploaded images. The base catalog supplies IDs, authority and lifecycle.
\* Timer -1 and hook "omit" mean absent. Timer 0 disables the timer.
Image(code, heap, stable, globals, certified, store) ==
    [code |-> code, heap |-> heap, stable |-> stable, globals |-> globals,
     certified |-> certified, store |-> store]
Live(target, image, version, timer, hook, callbacks, viewers, public) ==
    S!Live(target, image, version, timer, callbacks, viewers, public) @@ ("hook" :> hook)

LOCAL Get(s, id) == CHOOSE x \in s.saved : x.id = id
LOCAL Put(s, x) == [s EXCEPT !.saved = {e \in s.saved : e.id # x.id} \cup {x}]
LOCAL Result(s, ok) == [state |-> s, ok |-> ok]
LOCAL Save(s, who, replace, limit, ready, image, timer, hook, source) ==
    LET r == S!Take(s, who, replace, limit, ready)
    IN IF ~r.ok THEN r
       ELSE LET entry == [id |-> s.fresh, version |-> s.version, image |-> image,
                          timer |-> timer, hook |-> hook, source |-> source, restored |-> FALSE]
            IN Result(Put(r.state, entry), TRUE)
Take(s, who, replace, limit, ready) ==
    Save(s, who, replace, limit, ready, s.image, s.timer, s.hook, "taken")

\* Memory sizes are whole pages after validation. Code is a small
\* sequence of symbols. Keep sizes and products within TLC's Int range.
\* ready covers deployment limits, metadata encoding, rates and funding.
Metadata(size, heapPages, stablePages, globals, certified, timer, hook) ==
    [size |-> size, heap |-> heapPages, stable |-> stablePages, globals |-> globals,
     certified |-> certified, timer |-> timer, hook |-> hook]
Create(s, who, replace, limit, ready, m) ==
    LET valid == /\ {m.size, m.heap, m.stable} \subseteq Nat /\ m.size > 0
                 /\ Len(m.certified) <= 32 /\ m.timer >= -1
                 /\ m.hook \in {"omit","normal","ready","executed"}
    IN IF ~valid THEN Result(s, FALSE)
       ELSE LET zero == Image([i \in 1..m.size |-> 0], B!Memory(m.heap), B!Memory(m.stable),
                              m.globals, m.certified, K!Store(s.target.id, s.image.store.capacity))
            IN Save(s, who, replace, limit, ready, zero, m.timer, m.hook, "uploaded")

LOCAL NoRead == [ok |-> FALSE, value |-> <<>>]
LOCAL Read(v) == [ok |-> TRUE, value |-> v]
ReadMetadata(s, who, id) ==
    IF id \notin S!List(s, who).ids THEN NoRead
    ELSE LET x == Get(s, id)
             b == x.image
         IN Read([source |-> x.source, version |-> x.version, hashes |-> DOMAIN b.store.chunks,
                  meta |-> Metadata(Len(b.code), b.heap.pages, b.stable.pages,
                                    b.globals, b.certified, x.timer, x.hook)])

LOCAL Fits(b, kind, pos, n) ==
    /\ pos \in Nat /\ n \in Nat
    /\ CASE kind = "code" -> pos <= Len(b.code) /\ n <= Len(b.code) - pos
         [] kind \in {"heap","stable"} -> B!Fits(b[kind], pos, n)
         [] OTHER -> FALSE
\* Use zero-based offsets. A chunk read uses its hash in place of
\* the offset and always returns the complete chunk. Supply a valid
\* hash function on upload. charged covers the cost of the operation.
ReadData(s, who, id, kind, pos, n, charged) ==
    IF ~charged \/ id \notin S!List(s, who).ids THEN NoRead
    ELSE LET b == Get(s, id).image
         IN IF kind = "chunk" THEN IF pos \in DOMAIN b.store.chunks THEN Read(b.store.chunks[pos]) ELSE NoRead
            ELSE IF ~Fits(b, kind, pos, n) \/ n > 2000000 THEN NoRead
            ELSE IF kind = "code" THEN Read(SubSeq(b.code, pos+1, pos+n))
            ELSE Read(B!Load(b[kind], pos, n))

\* After successful load the reviewed replica freezes an uploaded
\* snapshot. The abstract upload rule tests only its source.
Write(s, who, id, kind, pos, data, digest(_), charged, room, profile) ==
    LET deny == Result(s, FALSE)
    IN IF ~Assert(profile \in {"Spec","Replica"}, "Unknown upload profile")
          \/ who \notin s.target.policy.controllers \/ id \notin S!List(s, who).ids \/ ~charged
       THEN deny
       ELSE LET x == Get(s, id)
                b == x.image
                commit(image) == Result(Put(s, [x EXCEPT !.image = image]), TRUE)
            IN IF x.source # "uploaded" \/ (profile = "Replica" /\ x.restored) THEN deny
               ELSE IF kind = "chunk" THEN
                   LET r == K!Upload(b.store, s.target, who, data, digest, charged, room)
                   IN IF r.ok THEN commit([b EXCEPT !.store = r.store]) ELSE deny
               ELSE IF ~Fits(b, kind, pos, Len(data)) THEN deny
               ELSE IF kind = "code" THEN
                   commit([b EXCEPT !.code = SubSeq(@,1,pos) \o data \o SubSeq(@,pos+Len(data)+1,Len(@))])
               ELSE commit([b EXCEPT ![kind] = B!Store(@, pos, data)])

\* Supply compatibility of the actual module, globals and memory sizes,
\* resource availability and the low-memory condition on the destination
\* with the proposed heap. The platform does not test receipt completeness.
\* For a local load use result.dst. Otherwise update both states.
\* Load returns the image before the separate replica hook refresh.
\* Use ICSystemTasks!Refresh on the destination after a successful load.
Load(dst, src, who, id, valid, low) ==
    LET r == S!Load(dst, src, who, id, valid)
        deny == [ok |-> FALSE, src |-> src, dst |-> dst]
    IN IF ~r.ok THEN deny
       ELSE LET x == Get(src, id)
                uploaded == x.source = "uploaded"
                source == Put(src, [x EXCEPT !.restored = TRUE])
                same == dst.target.id = src.target.id
                out == [r.state EXCEPT
                    !.saved = IF same THEN source.saved ELSE @,
                    !.image.store.id = dst.target.id,
                    !.timer = IF uploaded /\ x.timer # -1 THEN x.timer ELSE @,
                    !.hook = IF uploaded /\ x.hook # "omit" THEN x.hook ELSE @]
            IN IF uploaded /\ x.hook # "omit" /\ (x.hook # "normal") # low THEN deny
               ELSE [ok |-> TRUE, src |-> IF same THEN out ELSE source, dst |-> out]
==========================================================================
