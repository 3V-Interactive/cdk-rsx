# Independent integrated-source review — 2026-10-27

No source correctness blocker was found in the reviewed integration. This is a
bounded read-only source/test review, not runtime or release qualification.
No Cargo, compiler, server, source mutation, cache deletion or delegation was
performed. Root owns actual-target lifecycle and matched Heavy16 execution;
their receipts remain to be independently reconciled.

Reviewed identities:

- SDK runtime integration `d922af8`, comprising Store `f25b476`, Minima
  `d86dbd5`, provider-finalization `ca26f1a` and Hylix `d922af8`.
- Hylix isolated commit `73fed5d44b27a728659f2c96c5f289745c3857f2` was integrated
  unchanged. Primary arena/lib/focused-test SHA-256 values match the frozen
  values recorded in [ic-review.md](ic-review.md).
- SDK `08da23dd83e3993835de2a9ec5d0d539277852a4` adds documentation only;
  its maintained entry trace and engine/kernel contracts were also reviewed.
- Harness wrapper removal `f90b228eba1a33effbd6b37a6f408f963c849d5f`, composed
  fixture/runner `6db5a9a5`, and public Shop retirement/KEEP gate `d67d551e`.

## Store free list

`ver1/crates/cdk-rsx-store/src/backend.rs:314` computes global generation
exhaustion before mutation, constructs the complete replacement Slot, then pops
one private one-based free link or appends. It resets old semantic/physical
contracts, binding epoch, parent and state. The existing u32::MAX slot-count
bound keeps every link representable on wasm32 and wasm64.

Removal (`:363`) validates namespace/generation/live state under one short
directory borrow, captures the actual old live Slot for destruction, and pushes
the vacant pointer word onto the list. Native destructor bookkeeping still
removes exactly that live registration. A nonzero vacant pointer is never an
owning module address: its VACANT state prevents interpretation/destruction.
No directory scan or reconstructed fallback remains. Source/layout admission
captures PhysicalDirectory plus MODULE_POLICY; old directories are not migrated.

Focused native tests cover non-prefix LIFO reuse, complete failed-remove
snapshots, cross-contract reuse, conversion-epoch reset, stale identities even
when rebound to a replacement address, long live-prefix churn, an independent
attachment/value model and typed ownership on generation exhaustion.

## Minima bulk growth

`ver1/crates/cdk-rsx-engine-minima/src/storage.rs:909` preflights only the consumed
free prefix and every reused generation under the same exclusive authority
borrow used for the batch. Final extent arithmetic precedes metadata reserve;
both destination and slot buffers reserve before physical growth. Fresh pages
grow once; every reused whole block clears before its mapping is exposed.

The private PageSink correctly distinguishes PageDirectory's total-length
reserve from RetainedVec's additional reserve. The linear Hylix image keeps its
saved mapping representation and sole physical provider. `grow_linear` (`:893`)
returns before borrowing physical memory when already satisfied. Checked page
count and physical-extent arithmetic reject overflow before logical publication.
All mutation failures abort; a partially cleared/published native prefix is not
a recoverable result. Ordinary source-known arithmetic/representation changes
remain protected through MINIMA_POLICY.

Native sparse tests exercise physical and virtual crossings above 4 GiB,
fragmented reused/fresh mapping, full-block zeroing, disjoint collections,
provider reopen, one exact grow, no-growth borrow avoidance, last-generation
reuse, exhausted slots, exact caps and failure after backend mutation. Faulted
images are disposed or completely restored before continuation.

## Hylix descriptors, counters and failure paths

`ver1/crates/cdk-rsx-engine-hylix/src/arena.rs:490` admits a protected descriptor
before object headers, including the fused `read_with` path (`:1051`). A copied
legitimate Block therefore cannot revalidate through an old header imitated in
new payload. Descriptor storage is permanent and excluded from payload chains.
Retired descriptor slots preserve their allocation counter; reassignment moves
the active counter floor above former objects. This proof assumes trusted
persistent identities/codecs, as the existing nonowning Block contract does.
It is not a new authority guarantee for arbitrary fabricated raw identities.

The packed token keeps 16-byte Blocks: forty descriptor-address bits in 16-byte
units and a 24-bit counter. Address packing checks capacity before publishing a
new metadata island. Counters never wrap or reset. At exhaustion, a live partial
slab seals without invalidating existing owners; eventual reuse replaces its
descriptor identity. The retired exhausted identity never enters the descriptor
pool. Root open no longer compares these opaque tokens as globally ordered
allocation times. Production Hylix/Store consumers were searched for that old
ordering assumption; none was found.

Physical-neighbor descriptors make split/coalesce authority independent of
payload bytes. Partial slabs and free extents use mutually exclusive lists.
The bitmask chooses a fitting free-size bin because requested slab spans are
powers of two. A split reserves remainder metadata first; a final release merges
at most two neighbors. Permanent metadata islands break neighbor chains.
Empty-tail release rewinds the logical frontier and permits the capped
60,000-free-120,000 case; physical stable capacity remains monotonic.

Post-mutation descriptor/list/neighbor reads use `must` and writes use `persist`,
both aborting. Growth/counter/extent errors after a descriptor-pool change also
abort. No local journal or fallback continuation exists. In-place shrink keeps
the original class/identity; only completely empty slabs become cross-class
capacity. Resize growth preserves source bytes until explicit copy/free and
aborts a later error.

All metadata and payload writes use the coherent WorkingSet. The disposable
one-entry descriptor cache follows every descriptor save and frame discard;
query discard and provider extraction do not persist cached authority. Native
tests cover counter sealing/replacement, old interior-header imitation through
all public access paths, metadata-island churn, cached reassignment, queries,
reopen, both-neighbor coalescing/split, all segment geometries, a mixed-class
resize/value/stale model and sparse offsets near 500 GiB. The IO fault matrix
injects every coalescing read/write failure, including a partial first write,
and restores a complete independent snapshot before continuing.

The format is explicitly `RSXBUF02`; the old marker rejects without an adapter.
HYLIX_POLICY and Block's codec source recipe pin this interpretation. Changes
to these kernel policies require fresh candidate installation, followed by its
own matching-target KEEP, rather than an old-baseline migration experiment.

The costs remain explicit: one extra cold descriptor segment read, descriptor
writes and permanent metadata islands. A full default 4-KiB segment holds 64
64-byte descriptors, or 1.5625% descriptor bytes relative to 64 full minimum
payload slabs, before unused/exhausted metadata and the anchor. Smaller custom
segments have a larger minimum-slab ratio. Small payload slot geometry and
16-byte object headers remain unchanged. Charged pages, instructions, latency
and whole-workload memory need the actual run; no fee estimate follows from
these byte ratios or native counters.

## Provider finalization and wrapper removal

`ver1/crates/cdk-rsx-engine-hylix/src/context.rs:177` retains recoverable
`frame_begin(true)?` before callback entry. Ordinary callback errors still finish
and return normally after successful publication. A returned `frame_finish`
failure now panics, preventing a retained attachment commit with discarded
stable backing. Native unwind discards WorkingFrame; the IC owns whole-message
rollback. The focused RejectingFrame test checks both boundaries.

RRts now constructs the exclusive provider, Arena and Store directly. The
profiling provider wrappers, wrapper-only flags/tests and controller counting
guard were deleted; ordinary instruction scopes and external IC profiling stay
available. No alternative runtime or compatibility wrapper was introduced.

## Composed lifecycle gate source review

The fixture at `tests/canisters/engine-composition-probe` uses one
StableMemory → Minima Arena → HylixMemory → Hylix Arena authority. Payloads owns
the saved Minima Root, FixedVec and SlotArena; Records owns Map/Blob. Root reads
the private saved Root through its owner's read helper before reopening the
sole provider. No Hylix-backed record is read during that preliminary Nyxus
lookup. Generated App teardown releases the complete transient provider graph.

The runner checks all 256 typed values, SlotArena owner/current/previous slot
bytes and Hylix carrier bytes; it compares complete snapshots and the full
shared stable image across queries and KEEP. Actual FixedVec replacement and
slot reuse occur beside Hylix Map retirement and a Blob class change. Update
trap occurs after a complete Store frame, and optional restore trap mutates
both owners after App save. Wrong-owner admission rejection is followed by
unchanged state/image and fresh work. A separate fresh install proves the
deliberately different owner artifact is usable. No kernel migration is implied.

Coverage limits sent to root:

- FixedVec is checked by every value, block counts and the stable image, not an
  exported opaque FixedVec carrier identity. The carrier-equality assertion is
  exact for SlotArena identities and Hylix carriers.
- The composed fixture never retires Store modules; the separate Shop gate
  described below supplies actual retired-module state across KEEP.
- Late restore rollback is optional and correctly recorded NOT_RUN when the
  companion is omitted. Use that companion to claim this gate exercised it.
- Runner checks target/debug/interface/features and hashes selected artifacts.
  Full compiler/rustflags/SDK source matching between feature companions will
  be checked from receipts during reconciliation. State/image equality after
  a failed restore directly tests memory; executable restoration additionally
  follows the reviewed IC finish_err source. No extra fixture machinery is needed
  for that source-backed claim.

No ownership or rollback blocker was found in the frozen fixture/runner.
Neither source review nor the parent-reported native test totals establish that
this gate has executed successfully. Actual wasm32/wasm64 receipts, rejection
reasons, stable snapshots and matched Heavy16 results are still pending review.

## Public Store retirement/KEEP gate

The added `tests/pocketic/store-directory-lifecycle.mjs` uses the unchanged Shop
source. Closing an interior branch actually detaches its inventory module, and
scope finalization retires that owner in an earlier committed update. Four such
interior retirements precede the first KEEP; eight precede the second. The runner
checks every survivor against an independent 32-branch/two-item oracle, refills
after each restore, and checks that a reused business key starts with an empty
inventory. It tests capacity/duplicate refusal before source-level creation and
an exact stock/tax checkout followed by a third KEEP.

No source or assertion blocker was found. This gate tests committed module
retirement/refill behavior through actual KEEP while preserving owner data. It
does not observe exact private slot identities, prove bounded directory
high-water or establish that a particular free slot was selected. Those claims
remain with the native tests and source proof. Shop has no deliberate trap
endpoint, and the gate explicitly records trap rollback NOT_RUN; composed
rollback coverage remains separate. Execution receipts are still pending.

## IC source boundary

The prior lane independently hashed frozen PocketIC as
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Local dirty IC source at `49a94778d9aff90139cadc4f9c14b98b2aae42a4` is distinct.
Its stable grow can return -1 for capacity or trap for cycle/reservation limits;
new pages are zeroed, while logical reused blocks require explicit clearing.
KEEP preserves the post-pre-upgrade memories under a fresh executable state;
failed upgrade restores the clean canister, aside from logs/accounting.
Exact local citations and inspected dirty-diff scope remain in
[ic-review.md](ic-review.md). No current-source cost is attributed to that frozen
binary, and 64-KiB growth is separate from 4-KiB/logical/metered-page accounting.
