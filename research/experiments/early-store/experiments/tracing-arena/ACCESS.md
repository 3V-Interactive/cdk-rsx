# Direct access representation contract (draft)

This is a mechanism prototype, separate from the selected Store. Reactor owns
storage and scoped access; SDK owns tracing and collection. Both use one arena.

The hot path should be a checked module capability, a compact typed object link,
and an ordinary borrow of the stored record. It must not lower/lift a whole
record, build old/new reference multisets, or consult the generic resource graph.
Changing an object dirties its containing object or card once for the collector.

Module anchors are coarse public authority. A service binds its opaque anchor
once; each command validates that anchor's namespace, generation and attachment.
An internal link is not independent application authority. A boundary handle must
carry enough namespace/anchor information to reject a handle from another arena.
Compact local words may be used only under an admitted anchor. No application
root-path forwarding closures are required.

Object identities need nonwrapping reuse generations. A generation check proves
that an allocation has not been reused; it does not prove root reachability.
Current Store retires detached objects at its Write boundary. A delayed tracing
collector needs an explicit weak-handle and resurrection rule instead of claiming
that merely allocated objects retain those exact old semantics. Detached module
anchors must stop authorizing new commands immediately, independently of sweep.

Storage is initially nonmoving packed segments. Every object has a small private
header for type/layout, generation, owner/region and collector state. Native
segment addresses are transient; only offsets/keys are saved. Segment growth
does not relocate existing payloads, and no allocator or collector operation can
run while a typed loan is active. A moving implementation would need to change
the relocation/loan proof, not cache old native pointers.

`with` lends an immutable typed record and `edit` an exclusive typed record to a
callback whose result cannot borrow it. The callback cannot allocate, collect,
reenter the same arena or cross an await. Payload initialization and alignment
must establish valid Rust values before a typed loan. The type contract excludes
allocator pointers, interior mutability and Drop behavior; trusted layout/trace
implementations describe every pointer field exactly. Padding must remain
initialized when a byte extent is exposed or copied.

A static type table supplies payload size/alignment, persistent contract identity
and a bounded trace function. A saved type-table/root contract is admitted before
typed access after reopen/KEEP; Rust TypeId and function addresses are not saved
schema authority. Changing layout requires an explicit checked root conversion
or rejection. The first native prototype does not itself qualify an IC upgrade.

Collector access is exclusive and outside typed loans. Trace cursors count both
visited edges and bytes/headers. Large variable arrays must resume at a cursor;
pointer-free blobs are leaves. Birth roots, dirty cards and module detachment
are shared with the collector. Complete workload comparisons include all final
trace, sweep and allocator work until the same live graph remains.

The first workload should cover wide Node-shaped scalar edits, immutable body
replacement, live aliases, detach/reattach within a command, stale reuse and
complete bounded cleanup. Compare the selected Store, this arena, and an ordinary
heap. State differing collection algorithms and every omitted persistence,
query, rollback, large-stable-memory or upgrade guarantee beside the numbers.
