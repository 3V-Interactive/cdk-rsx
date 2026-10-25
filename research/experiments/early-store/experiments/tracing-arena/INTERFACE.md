# Minimal shared prototype interface (19 October 2026)

The first executable comparison is nonmoving full-heap **incremental** mark/sweep over typed chunks. It is not a production generational collector, a KEEP implementation or a replacement root-upgrade API. Those omissions stay explicit. One allocator and one arena serve representation and tracing; there is no parallel application heap or per-edge ledger. Tests/benchmarks include all collection needed to reach the expected final live count.

Reactor owns `src/arena.rs` and storage/scoped-access tests. SDK owns `src/trace.rs`, `src/gc.rs` and collector tests. Reactor may adjust internal names once, by agreement; no production source changes.

## Names shared with the collector

`arena::ObjectId` is a Copy/Eq/Hash opaque local word, with a null representation and a checked allocation generation. This native prototype mints generations from one process-global32-bit nonce and returns Capacity on exhaustion; this is not a persisted identity design. A copied local word alone is not an application access capability. Qualified boundary handles include arena identity; a cached module capability validates its anchor at command entry, independently of the actor root's location. Opaque services still bind once. Raw collector methods below are crate-private infrastructure.

`trace::TypeId = u32`; arena header stores that ID. `trace::TypeDescriptor` contains alignment, fixed size (or array stride), and compiled reference offsets. First prototype supports pointer-free fixed/blob payloads, fixed pointer-offset records, and repeated pointer-offset arrays. Null children are ignored. Enum/conditional/upgrade plans are not yet implemented. A leaf's payload is never scanned byte by byte.

The collector needs these Arena operations (all fallible on invalid/corrupt IDs; `Result<T>` uses the arena's error type):

```
gc_slot_count(&self) -> usize
// O(1) next slot; absent/free slots yield None. No scan of unused address space.
gc_object_at(&self, slot: usize) -> Option<ObjectId>
gc_type(&self, id: ObjectId) -> Result<TypeId>
gc_descriptor(&self, type_id: TypeId) -> Result<TypeDescriptor>
gc_payload_len(&self, id: ObjectId) -> Result<u64>
gc_read_link(&self, id: ObjectId, byte_offset: u64) -> Result<ObjectId>

gc_mark(&self, id: ObjectId) -> Result<(u64 /*epoch*/, bool /*black*/)>
gc_set_mark(&mut self, id: ObjectId, epoch: u64, black: bool) -> Result<()>
gc_rescan(&self, id: ObjectId) -> Result<bool>
gc_set_rescan(&mut self, id: ObjectId, value: bool) -> Result<()>
gc_free(&mut self, id: ObjectId) -> Result<()>

gc_begin_cycle(&mut self) -> Result<(u64 /*arena identity*/, u64 /*monotonic epoch*/)>
gc_check_cycle(&self, identity: u64, epoch: u64) -> Result<()>
gc_end_cycle(&mut self, identity: u64, epoch: u64) -> Result<()>
gc_pop_dirty(&mut self) -> Option<ObjectId>
gc_root_count(&self) -> usize
gc_root_at(&self, index: usize) -> Option<ObjectId>
```

If arena already has a distinct statically checked metadata view, grouping the getters is fine; do not introduce another generic descriptor lookup. The arena implementation must preserve its ordinary generation/type/module admission on scoped access. Generation exhaustion fails instead of accepting an old ID; the current process-global mint is native-only.

## O(1) mutation publication, not edge accounting

While `gc_active` is true, every successful scoped edit and new allocation publishes its **source object ID** to an arena-owned dirty queue once (one `dirty_enqueued` bit per object). Additional edits before that queue entry is consumed do not append. Root attachment publishes its new target similarly. No old/new pointer comparison, reference enumeration, rank check, inbound count or outgoing tree is performed. Outside collection this full-heap prototype needs no dirty queue; remembered cards for future minor collections are a separate unimplemented policy.

`gc_pop_dirty` clears that object's queued bit; it may return a stale entry whose generation no longer exists, which the collector skips. Collector metadata writes/free do not themselves publish mutation barriers. App edits cannot interleave inside a collector slice or a loan. Allocations/growth cannot run while a typed payload loan is outstanding.

The collector always consumes pending dirty entries **before any sweep frees**. A white source becomes grey; a black source becomes grey and is queued; a grey source sets `rescan=true`. A partially scanned grey source is rescanned from cursor zero after its current scan finishes. This explicitly covers writes to an earlier field of a partially scanned object. If a dirty source appears during sweep, marking resumes before any later sweep step. Newborn objects remain protected for their command; they do not become dangling merely because not yet attached.

## Collector state and budgets

`Arena` owns the authoritative monotonic epoch and sole active-cycle claim. `Collector` caches that identity/epoch and owns phase, root cursor, grey queue, one active `(ObjectId, TraceCursor)`, sweep slot cursor and cumulative work counters. Each root/dirty-queue pop, object start/finish, pointer word and sweep slot consumes a work unit. A slice returns at the supplied budget. Large pointer arrays keep an integer cursor, not a Rust stack. Initially this state is an owned Rust structure: native tests interrupt and resume the same continuation, but that is **not** a claim of persisted IC KEEP. Collector is not Clone, cannot step a different arena, and a second active collector is rejected. Replacing an idle collector obtains a fresh Arena epoch. A later implementation must encode structural trace plans and all phase/frontier/cursor state, never Rust function pointers or vtables.

A complete major collection remains O(allocated slots + live references), cumulatively. The proposed 500 GiB design uses a sparse allocation/chunk index, pointer-free leaf skipping, nursery segments, remembered dirty cards and separately budgeted old-region majors. It never scans all stable bytes per call. Generational policy, region-cycle progress, real stable64 I/O and retained/stable cross-domain barriers are not in the first comparison and must not be reported as implemented.

## Lifetime boundary

Module detach/reparent authority is a coarse anchor/region operation, finalized at the command boundary so detach+reattach remains composable. Private object aliases/cycles use tracing. Exact last-object-alias weak-handle death at every old Store Write boundary is not obtained from generation checks; the new scoped API must not pretend otherwise. Foreign-arena/module injection and detached-anchor admission are required negative tests. Safe business code sees scoped typed values through bound services, not root-path forwarding closures or an unrestricted `read(local_word)` capability.

Catalog identity: Arena owns the one immutable descriptor table; `Collector::new()` takes no independently supplied table. It fetches a descriptor from the arena when an object is first grey, and caches that immutable descriptor/extent only for that nonmoving active scan.

Native API safety limit: pointer-bearing `Frame::allocate/edit` and raw array publications are explicitly unsafe trusted-author infrastructure. Every child ID must come from a checked live same-module handle. Safe leaf-only methods, qualified outer handles and typed loans are implemented; a fully safe generated/branded persistent-link publication API is not. A foreign embedded Copy ObjectId cannot be ruled out merely by checking the outer handle, so no such qualification is claimed.

The unsafe `ArenaValue` author also assigns a catalog-unique concrete Rust representation to each type ID, including valid-bit invariants. Two incompatible Rust types cannot share an ID merely because their size, alignment and traced offsets match. This is a trusted-author static obligation; checking those geometric properties at a loan cannot prove Rust value validity.

Progress limit: whole-object replay can starve under perpetual edits to a large partially scanned object. The small-node churn comparison makes progress at its stated schedule; it is not a general pacing/frontier-reserve proof. Native Vec/VecDeque capacity growth is not bounded by the step's operation counter. Paged fixed-growth frontier/cards, allocation pacing and persisted-state encoding remain required for production IC bounds.
