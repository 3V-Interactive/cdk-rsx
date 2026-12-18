------------------------------ MODULE ICStable ------------------------------
EXTENDS Integers, Sequences, TLC
LOCAL IC == INSTANCE ICRules

\* A sparse byte image of stable or Wasm memory. Untouched bytes are
\* zero. Keep pages * PageBytes and all modeled inputs within TLC Int.
PageBytes == 65536
Memory(pages) ==
    IF Assert(pages \in Nat, "Invalid page count")
    THEN [pages |-> pages, bytes |-> <<>>] ELSE FALSE
Fits(m, start, n) ==
    LET capacity == m.pages * PageBytes
    IN /\ n \in Nat /\ start \in Nat /\ n <= capacity /\ start <= capacity - n
Load(m, start, n) ==
    IF Assert(Fits(m, start, n), "Invalid observation range")
    THEN [i \in 1..n |-> LET p == start + (i - 1)
                         IN IF p \in DOMAIN m.bytes THEN m.bytes[p] ELSE 0]
    ELSE <<>>
Store(m, start, data) ==
    LET n == Len(data)
        valid == Fits(m, start, n) /\ \A i \in 1..n : data[i] \in 0..255
    IN IF ~Assert(valid, "Invalid initial or staged bytes") \/ n = 0 THEN m
       ELSE LET region == start..(start + n - 1)
                nonzero == {p \in region : data[(p - start) + 1] # 0}
                keys == (DOMAIN m.bytes \ region) \cup nonzero
            IN [m EXCEPT !.bytes = [p \in keys |-> IF p \in region THEN data[(p - start) + 1]
                                                    ELSE m.bytes[p]]]

\* Begin with the committed image and a fresh trap flag. A trap is
\* terminal for this turn. No later operation can clear it.
Begin(stable, heap) == [stable |-> stable, heap |-> heap, trap |-> FALSE]
LOCAL Trap(t) == [t EXCEPT !.trap = TRUE]

\* Supply maxPages and the allocation decision. A capacity refusal
\* returns -1. The reviewed replica traps for insufficient cycles or
\* exceeding the reservation cap. A trapped call has no return value.
Grow(t, more, maxPages, decision) ==
    LET old == t.stable.pages
        valid == /\ {more, maxPages} \subseteq Nat /\ old <= maxPages
                 /\ decision \in {"allow", "capacity", "cycles", "reserve"}
    IN IF ~Assert(valid, "Invalid stable64 growth input") \/ t.trap
       THEN [turn |-> Trap(t), result |-> <<>>]
       ELSE IF more > maxPages - old \/ decision = "capacity"
       THEN [turn |-> t, result |-> <<-1>>]
       ELSE IF decision # "allow" THEN [turn |-> Trap(t), result |-> <<>>]
       ELSE [turn |-> [t EXCEPT !.stable.pages = old + more], result |-> <<old>>]

\* Raw stable64 calls. The replica fast path skips BOTH bounds for
\* length zero. The SDK separately validates the stable range.
LOCAL Copy(t, profile, offset, addr, n, write) ==
    LET valid == profile \in {"Spec", "Replica"} /\ {offset, addr, n} \subseteq Nat
    IN IF ~Assert(valid, "Invalid stable64 copy input") \/ t.trap THEN Trap(t)
       ELSE IF profile = "Replica" /\ n = 0 THEN t
       ELSE IF ~Fits(t.stable, offset, n) \/ ~Fits(t.heap, addr, n) THEN Trap(t)
       ELSE IF write THEN [t EXCEPT !.stable = Store(@, offset, Load(t.heap, addr, n))]
       ELSE [t EXCEPT !.heap = Store(@, addr, Load(t.stable, offset, n))]
Write(t, profile, offset, src, n) == Copy(t, profile, offset, src, n, TRUE)
Read(t, profile, dst, offset, n) == Copy(t, profile, offset, dst, n, FALSE)

\* Keep other application state in the same commit decision. An explicit
\* reject can return normally. Both query modes discard these images.
Commits(t, mode, returned, fits) ==
    /\ Assert(mode \in {"update", "query", "replicated"}, "Unknown execution mode")
    /\ mode = "update" /\ ~t.trap /\ returned /\ fits
Finish(before, t, mode, returned, fits) ==
    IC!Commit(before, t, Commits(t, mode, returned, fits), TRUE)
=============================================================================
