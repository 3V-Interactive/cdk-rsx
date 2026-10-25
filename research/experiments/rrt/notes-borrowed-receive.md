# Borrowed Reactor receive experiment

Source `8a896e8f` (implementation `7d7e0d47`, fixture fixes `eb622508` and
`8a896e8f`) is based on `3b9eae19`. The normal receiver decodes borrowed route,
body, reply and operation fields from its existing argument buffer. It still
owns the segment/frame metadata vectors. Accepted frames use the existing
SavedFrame/ByteSlot representation and copy their bytes before returning.
No argument reference crosses a handler or await, and no packet-backed inbox,
new persistence format or alternate wire reader is introduced.

Owned DTOs remain the producer contract. A doc-hidden borrowed view uses the
same field and variant order. Tests compare exact producer/view encoded bytes
for all payload variants, validate field pointers inside the request, and reject
bad framing, truncation, trailing bytes and exhausted bounds. A persistence test
overwrites both source buffers, then exercises partial ACK, duplicate retry,
Later/Blocked, resume and newer-reader recovery. Authorization, per-frame budget
checks, sequence prefixes and reader gating are unchanged.

The byte/node/depth limits and decoder are unchanged. Smaller borrowed metadata
values reduce conservative allocation accounting compared with owned Strings
and Vecs; this is not identical accounting geometry or zero total allocation.
No additional canonicalization or full-packet parser runs.

Focused evidence is in `rrt/tmp/perf-round9/rrt-borrowed-receive/`: 106 Reactor/Takt
tests pass in `native-02/gate-1.log`; `native-03` passes the probe native check.
All 678 guarded source inputs remain unchanged during each gate. Only the probe's
borrowed pattern match changed after the passing test run; that exact reuse is
recorded. The earlier test-helper privacy and probe assertion compile failures
are preserved. Full locked/offline native and Wasm metadata resolve successfully.
Actual Wasm, lifecycle and matched Heavy16 qualification remain pending.
