# Independent optimized-source review — 2026-10-27

No source correctness blocker was found in the reviewed compact Store directory
or bounded Hylix writeback cache. This is approval of the bounded source review,
not performance selection or actual-target qualification. No Cargo, compilation,
tests, servers, source edits or delegation were performed by this reviewer.

Reviewed identities:

- Store isolated `c1cf80fceea18b7befd8c205645abc7a8e685f99`, primary integration
  `a15bb97beafbe284cf8bc60f21b2ff3b877e2040`.
- Hylix isolated `c1c8a29` (16-entry write-through cache/scalar helpers), followed
  by frozen writeback commit `56c7c4361b12caac9a46acbb1a96ebf190c1bb89`, both
  based on the reviewed `73fed5d` allocator.
- Frozen Hylix `arena.rs` SHA-256:
  `3e03ad8a526ab0e16fa54c4570af9ce2595bbedc5e769257bf222d07efd63c0b`.
- Primary Store `backend.rs` SHA-256:
  `4a8791c9706dbfd7def2f02f515f25956d0d00a719e4379ffda078c4a35544a1`.

## Store compact directory

The directory replaces its redundant root namespace with the private free head,
retaining full u64 root slot and generation fields. `root()` reconstructs the
namespace from the directory; generation zero still produces canonical
Identity::NONE. The representation fits the original 64-byte native allocation
budget, with a compile-time size assertion on 64-bit targets. Root slot/generation
and slot-vector offsets retain their original placement.

The omitted namespace is proved at the sole publication path, rather than
revalidated on every read. `Context::make_root` is the only caller of set_root.
It first checks the ticket's scope, resolves the reference through this Store's
namespace/generation checks, checks DETACHED state and absence of another root,
then publishes. Conversion preserves the existing root identity. No foreign
root can reach publication through that path. All slot/generation widths and
free-list count bounds remain unchanged; no high-bit truncation is introduced.

New tests exercise a root that is not the first allocated identity, canonical
empty-root behavior, child survival, reopen and a deliberately injected foreign
identity carrying the local frame brand. The foreign candidate is rejected before
publication and retired while the foreign Store remains intact. No product
fallback, namespace runtime check or compatibility reader was added.

PhysicalDirectory and MODULE_POLICY continue to enter source/layout admission.
This is a new pre-release layout, not permission to reopen the former directory
under changed code. The initial Heavy16 artifact and its KEEP results do not
qualify this revision.

## Hylix bounded cache and authority

The direct-mapped 16-entry cache has exact u64 descriptor-address keys. Slot
selection uses low address bits; a wasm32 usize conversion does not alter that
modulo-16 result. A static bound limits cache storage to 1,280 bytes, with no
heap map or unbounded metadata scan. The descriptor remains a protected stable
authority; the cache stores only its current decoded value.

The writeback invariant is coherent:

1. An exact cache hit returns the latest decoded descriptor, including pending
   mutation in the current writable frame.
2. An immutable miss never evicts a dirty colliding entry. It reads through the
   coherent WorkingSet without replacing pending authority. A nonresident
   descriptor cannot have lost pending state: its earlier mutable eviction
   flushed it first.
3. Mutable replacement flushes the old dirty descriptor through persist before
   replacing the key. The dirty bit is cleared only after successful publication
   into the WorkingSet. New state is then cached and marked dirty.
4. Frame finish publishes every dirty descriptor, then the decoded anchor, then
   finishes the WorkingSet. Only clean decoded metadata survives a successful
   committed frame.

WorkingSet coherence also covers different dirty descriptors sharing one stable
metadata segment: each full-descriptor edit preserves the segment's other bytes,
including earlier descriptor edits. WorkingSet eviction flushes its own dirty
bytes before reuse. No caller bypasses the cache to interpret a descriptor's
stale underlying bytes; the direct buffered read helper is test-only.

Unscoped mutation remains synchronous: save_slab writes immediately and leaves
the cached entry clean. A supported transition to inactive WorkingSet cannot
retain a dirty descriptor: successful finish clears bits, and discard clears
both entries and bits. Queries begin from clean committed state, may fill clean
entries and discard without writing. Arena drop does not publish abandoned RAM
metadata. As before, discard is not an undo mechanism for bytes already flushed
by WorkingSet eviction; IC rollback or complete native host restoration remains
required after an abort.

Read-only save aborts before changing the entry or dirty mask. Persist/eviction
and final physical flush errors abort through the existing provider boundary;
a partial metadata or payload write cannot return into a committable frame.
No journal, savepoint or cached old-value rollback path is added.

The protected descriptor/counter proof remains unchanged. Inactive/reassigned
descriptors and their generation floors are immediately visible through the
cache. Reusing the same identity preserves its counter; exhaustion permanently
retires it or substitutes a fresh identity, including when dirty entries collide.
There is no payload-resident alternative authority. Cache eviction does not move
or evict live allocations.

## Scalar helpers and admission

The decoded class narrows to u8, matching the saved low-byte class encoding; the
saved descriptor encoder and 16-byte Block/header contracts do not change.
Checked class admission still precedes shifts. Power-of-two span division and
modulus become shift/mask operations with the same checked slot boundaries.
Fused and crossing read_with paths retain one protected admission and pass only
the admitted class to header validation. Their immutable provider borrow prevents
intervening mutation, so the removed duplicate validation is redundant.

The stable format remains RSXBUF02, while HYLIX_POLICY and Block's source codec
recipe change with this implementation. A representation-compatible algorithm
change still follows exact source admission. Do not claim old-candidate→optimized
KEEP or add a bypass because the format marker is unchanged.

## Reviewed focused tests and evidence boundary

The cache tests cover exact keys/hits, clean collisions, stale reassignment,
nested immutable visits, discard and reopen. Writeback additions cover dirty
immutable collision, flush before mutable collision, clean state after finish,
read-only rejection before RAM mutation, abandoned-frame drop/discard and complete
snapshot restoration after a failing physical finish write. Counter exhaustion
is now exercised within a buffered writable frame before finish/reopen.

The finish-failure fixture's first failing physical span may be an object header
before the descriptor segment; it establishes post-mutation finish abort and
complete snapshot restoration, without identifying that write as a torn
descriptor. The existing coalescing IO matrix separately covers partial
descriptor writes. No extra fixture was requested for this naming distinction.

Root owns the focused native runs now in progress and the subsequent dependent
checks, fresh matching-target lifecycle and matched Heavy16 selection. The
previous cohort's 33 lifecycle checks and rejected numeric result remain tied to
its original d922af8/d0c4…/eb90… artifacts. The bounded diagnostic profile uses
different turn-budget/work limits and cannot qualify this optimization. No new
performance or actual-canister result is claimed by this source review.

## Optional scalar read admission — isolated 70c4a548

Separately reviewed frozen isolated commit
`70c4a548a0020a7e0bffbc253ab70d0b3b7fdd0b`, based on 56c7c43, without changing
the preceding review's identities or receipts. Only arena.rs changes. Its
SHA-256 is
`5888d50925c2554e50530a59689177437dd3b7da33782d50f2c1bffef4a947ac`.
No source correctness blocker was found; no compiler, tests or runtime were run
by this reviewer.

The shared validate_slab helper preserves the former descriptor checks: active
base/floor/live state, class range, counter interval/limit, class-span geometry,
exact slot alignment/cursor and checked extent end within provider length.
Both callers validate the Block address before subtracting the object header or
resolving its descriptor. Class bounds still precede shifts.

Read paths now use admitted_class. It reads immutable segment geometry and
provider length before borrowing the cache, then validates a reference to an
exact-key resident Slab and returns only a u8. Validation is pure internal
arithmetic; it performs no provider I/O, cache mutation or callback. Even its
early return carries no borrowed value: the RefCell loan ends before header
reads, WorkingSet visits or application callbacks. On a miss, the explicit
scope ends the loan before slab() may read/fill the cache. Provider exclusivity
and the synchronous immutable borrow prevent length/geometry from changing
between that snapshot and validation.

Mutable allocation retains the copy-returning admitted_slab path and the same
validation helper. Protected descriptor/counter authority, dirty-collision
read-through, writeback/eviction, frame finish/discard and copy/free ownership
are unchanged. Fused and crossing read_with paths carry the admitted scalar
class rather than a wide Slab copy; both still validate the complete object
header and requested range before the visitor.

The added test deliberately collides two descriptor keys and attempts a mutable
cache borrow inside nested visitors. It covers both read-only and writable
frames, preserves the dirty first descriptor in the latter, then checks
finish/reopen or discard. This directly checks the borrow-lifetime boundary
that could otherwise reject valid nested reads with a RefCell panic.

Avoiding wide decoded-struct copies is a source-supported optimization
hypothesis. It is not a demonstrated Wasm instruction reduction until a fresh
artifact is measured. The active R2 A+B Heavy16 cohort does not include or
qualify this optional third delta; no prior lifecycle or performance result is
reassigned to 70c4a548. HYLIX_POLICY still captures the changed implementation
even though the saved descriptor schema remains unchanged.

## Proposed full-Block header cache — design review only

Reviewed the proposed approximately 16-entry Block→validated Header read cache
against the current public Arena/Storage/Plain APIs and unsafe Memory contract.
No public mutation path was found that contradicts the proposal. This is a
design assessment; no implementation hash, coded review, test or performance
result is claimed for this fourth experiment yet.

The Memory safety contract explicitly grants exclusive byte/length/allocation
authority and permits reusing checked metadata between synchronous scopes.
It forbids another live alias, raw API or interior-mutable handle from changing
Store bytes. Backends or test wrappers that mutate backing bytes externally
would violate that existing contract; they do not require a new validation pass
on every cached access.

Audited mutation paths:

- allocate and in-capacity resize write the live object header only through
  private save_header. Installing/updating the exact cache entry after a
  successful write preserves the new length/class/token. Fresh allocation has
  already established its private layout/counter/extent invariants; it need not
  read its own freshly encoded header back to establish those same facts.
- deallocate must retain uncached canonical allocation admission and invalidate
  the exact Block before the first ownership/header/release mutation. Nonlast
  free overwrites its header with a free link; last free invalidates the slab's
  authority. Every former object has passed this invalidation before a slab
  becomes empty, merges or changes class.
- zero resize delegates to deallocate. Growing resize allocates/copies, then
  deallocates the old Block; a later failure aborts rather than returning a
  partially replaced allocation.
- write, copy_bytes and Plain edits stay within checked logical payloads.
  Current allocations are disjoint, their logical capacities exclude headers,
  and protected descriptors/anchor bytes lie outside payload. Thus a valid
  payload edit cannot alter another live object's header. New large payloads
  may imitate old interior headers only after those old Blocks were invalidated.
- set_root changes the separate anchor, without retiring an allocation or
  changing its header. Growth preserves old bytes. Descriptor/allocator
  publication changes separate protected metadata. into_memory consumes Arena;
  reopening constructs fresh empty caches. No mutable provider accessor exists.

Conditions for the later coded review:

1. Cache equality must include both the u64 offset and complete generation.
   There must be at most one resident entry for a key, or invalidation must remove
   all matching entries. Hash/index collision alone never grants validity.
2. Cache misses perform the complete protected-descriptor and live-header checks.
   Trusted private saves may install their known-valid result after success;
   failed saves must not publish a new cache value. Every same-identity resize
   updates the cached logical length.
3. Free/release paths continue to use canonical descriptor/header admission and
   invalidate before mutation. Counter floors and permanent exhaustion prevent
   later identity aliasing; a future ownership-changing API must join this same
   invalidation boundary.
4. Arena frame_discard clears this cache for queries and unwind. Successful
   committed frames may retain only current validated entries. Native aborts
   still require complete state restoration or Arena disposal/reopen; cache
   clearing is not a local rollback journal.
5. Hit paths copy the Header, validate the requested range and visit payload
   without retaining any cache loan. Miss/fused paths must also end cache loans
   before provider I/O, segment visits or user callbacks. A cache insertion inside
   a fused visit must not hold its RefMut while invoking the visitor.

Read-only cache fills are transient memoization, not ownership changes. Existing
live-view/frame fences remain: a public frame_discard call cannot clear backing
under a live segment view, and no provider/guard loan crosses await. A header
cache must preserve those fences, not add a new mutation capability. As with the
descriptor cache, skipped provider reads on a validated hit can change fault
observation/counting; exclusive Memory explicitly permits that optimization.

Caching repeated header admission could reduce work even relative to the former
allocator, but it also consumes transient space and changes cache/lookup costs.
Only a separate measured artifact can select the tradeoff. No existing R2 A+B
or rejected initial-candidate measurement is assigned to this proposal.

## Coded header cache D — isolated 545a561d

Reviewed frozen commit `545a561d225a730cdaaee9d286a00826a5a175fd`, based on
70c4a548. The source worktree is clean and arena.rs SHA-256 matches
`4b63654dc1d5baaeba927ba3ac7b4ec0bc5422ba0f591b614e849c552c2699a4`.
No source correctness blocker was found. The preceding A/B/C and proposal
reviews remain separate; no earlier artifact receipt is overwritten or reused
for this implementation. Root reports 86 focused profile tests passed; this
reviewer ran no compiler, product test, canister or server.

The implementation satisfies the proposed coherence conditions:

- The direct-map index mixes the complete token's counter and folded descriptor
  identity, but acceptance compares the full Block, including offset. A forged
  different offset with the same generation cannot hit. Every Block has exactly
  one possible slot, so exact invalidation cannot leave a duplicate entry.
- cache lookup returns a copied Header; its Ref ends before returning. Cache
  insertion uses a short helper borrow that ends before a fused visit invokes
  its application callback. No hit or miss visitor inherits a cache loan.
- header misses still run admitted_class and complete admitted_header checks.
  Active fused misses first admit the protected descriptor, then validate the
  complete object header in the segment loan. They cache that validated Header
  before applying ordinary requested-range checks. A bad request range does
  not make the independently valid header unsafe to memoize.
- save_header installs its known-valid private value only after persist succeeds.
  Same-identity shrink/growth within capacity therefore updates cached logical
  length. A rejected read-only save aborts before the new value can enter the
  cache. Allocation installs only source-constructed valid geometry/token state.
- deallocate still calls uncached canonical allocation(), followed by
  allocator_mutation's writable check, then invalidates the exact Header before
  changing a free link, live count, descriptor or extent. Invalidating one token
  does not discard a colliding different live token. Zero/growing resize reaches
  that same deallocation boundary.
- frame_discard clears every header entry along with descriptor cache/dirty bits
  and decoded allocator state. Query failure and writable unwind use this path.
  Successful frame retention contains only still-live, current header values;
  provider extraction consumes the Arena and reopening starts empty.

A cache hit in read_with checks the requested range against the copied Header
and lends only that payload range through WorkingSet.visit. Ordinary read/len,
resize and copy-bound calculations use the same cached-header helper. Payload
writes, copies and Plain edits remain unable to reach current live headers or
protected metadata. Slab/descriptor changes while a Block stays live do not
change its base/class/incarnation; an empty slab can change those only after
all former Blocks passed deallocate invalidation. Nonwrapping full tokens and
permanent exhausted-descriptor retirement preserve the stale-identity proof.

The two decoded-cache arrays have a compile-time combined size bound of 2,048
bytes and retain no unbounded map, per-entry Store owner or runtime registry.
There is no saved-layout/API change, but the source/codec policy captures the
new implementation and still requires matching candidate admission.

Reviewed new tests verify constructor-installed hot hits, exact cold descriptor
plus header validation, offset-sensitive key equality, cached resize bounds,
read-only rejection, same-address new-generation reuse, fixed-node index
distribution, exact collision invalidation and nested callback loan release.
The coalescing test explicitly warms headers from both former slabs, frees all
objects, imitates their old headers inside valid larger payload and rejects the
old tokens before reopening. Query error and writable unwind clear caches, then
complete snapshot reopen rejects the pending object and preserves committed
bytes. Existing prefix tests now force cache loss when asserting the full cold
admission/fill path; a validated cached empty read correctly expects no backing
header I/O. These changes preserve cold-path coverage rather than hiding it.

D remains a separately measured experiment. Root will integrate it on a testing
candidate branch and qualify matching-target lifecycle and complete workload
performance. No A/B, A/B/C, diagnostic-profile or rejected initial-cohort result
is attributed to this code by this review.
