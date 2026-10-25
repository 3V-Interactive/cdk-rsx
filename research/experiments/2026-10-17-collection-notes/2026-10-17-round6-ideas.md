# Round 6: remove work inside the existing operation boundary

Baseline: `0ad1dd5d2ebc913f440fab974686982b75f28477` and the
[04:59 matched suite](../../archive/benchmarks/reports/bench-2026-10-17-045958-comparison.md).
These recommendations support the five current candidates; they are source
arguments, not measured gains. Selection and qualification belong to the
[round record](2026-10-17-round6.md) and [review](2026-10-17-round6-review.md).
Keep root-composable modules and concise scoped application access unchanged.

## 1. Pool release: combine mechanical publication within an explicit batch

After structural Hash clear, the native 4,096-entry fixture still makes 7,294
reads and 4,944 writes when removing 1,024 retained entries. Separately, the
accepted 100k IC clear totals about 6.79 billion body instructions across 98
updates. These counts establish remaining work, not its instruction attribution;
the [previous note](2026-10-17-round5-ideas.md#next-frontier-bounded-private-slot-release-batches)
preserves the distinct fixtures.

The [selected allocator candidate](../2026-10-17-round6/allocator/README.md)
uses a 64-address stack buffer and an explicit private-slot release batch. Admit
the resource once, preserve every slot's existing authority, bitmap, list and
backing-release transitions, and combine only global slot/byte counters and
revision publication. Preserve every saved key/value reference occurrence before
queueing its slot. It neither sorts addresses nor caches mutable slab metadata.

Blackburn and McKinley distinguish buffering, which changes when bookkeeping
occurs, from coalescing, which removes intermediate bookkeeping events. That
distinction is useful here: an explicit synchronous batch provides a smaller
observation boundary than their collector phases. RSX need not adopt their
deferred collector, object snapshots or tracing machinery. The paper supplies
the conceptual distinction, not a proof of RSX's allocator.
[Ulterior Reference Counting, §2.2 (OOPSLA 2003)](https://www.cs.utexas.edu/~mckinley/papers/urc-oopsla-2003.pdf).

The local upstream comparison is also concrete. Stable-structures 0.7.2 keeps
its free-list head and allocated count in its allocator object; each free reads
a 16-byte chunk header, then writes that header and the 48-byte allocator
header. It assumes exclusive use of its memory. Borrow the bounded local
bookkeeping, not that exclusive-memory assumption: RSX shares backing among
independently owned resources and has additional liveness obligations.
[Pinned upstream allocator](https://github.com/dfinity/stable-structures/blob/72b02ab65b6c6fbf53fbabf752732d2726539377/src/btreemap/allocator.rs).

Proof obligations: reject duplicate/dead slots and wrong owners, preserve the
one-empty-slab policy, and compose aggregate counters with backing-slab frees.
`account_pool_backing_free` observes the slab's current bitmap, so pending deltas
must neither disappear nor be subtracted twice. Complete the batch before
returning; no deferred work in `Drop` or across messages. Node frees and final
collection metadata can still revise the resource: fewer publications does not
mean one revision for an entire clear.

## 2. Ordered Map: edit the existing packed leaf, not owned copies of every key

The inspected mo:fast Map creates 31 initialized entry slots, searches the
existing array, shifts only the entry-reference suffix and installs one new
tuple. Unchanged entries are not decoded and reconstructed; ancestors remain
untouched unless structural change requires them. Its SDK validates types at
generation time, while bounds and GC barriers remain runtime responsibilities.
[Map generator](../../motoko_experiments/plugins/plugins/mutable-map/compiler/generator.ml),
[SDK contract](../../motoko_experiments/comparator-sdk/src/codegen/plugin_codegen.mli).

RSX already separates key order from fixed payload slots. Its remaining fitting
leaf mutation materializes all `Entry<K>` values and rebuilds the index. For
compiled fixed, reference-free profiles, use the existing encoded stride, shift
the affected index records, preserve old payload offsets and write the new value
to a proven available slot. Existing compact-root capacity, split, variable and
reference-bearing behavior stays on its appropriate general path. Any fallback
must occur before publication. This is specialization, not compatibility code.

The slotted-page implementation in *B-Trees Are Back* similarly keeps sorted
slots separate from payload storage and inserts a payload plus its slot without
moving unrelated records. Its broader evaluation also shows that the best leaf
layout depends on keys and operations. Apply that local-mutation principle here;
do not import dense-key layouts, SIMD hints or native throughput ratios into this
round. [Author paper, §§2–3 and 5 (SIGMOD 2025)](https://www.cs.cit.tum.de/fileadmin/w00cfj/dis/papers/btrees-are-back.pdf).

Keep `Ord`/`compare_encoded` semantics, including ordering-equivalent keys;
little-endian numeric bytes do not imply lexicographic ordering. Old-value
observers must run before replacement. Fixed leaf lookup can use its compiled
`12 + key_width` stride without decoding preceding entries, but it belongs to
the same candidate's reviewed scope, not an extra geometry experiment.

## 3. Radix: publish only a changed structural link

The [Radix candidate](../2026-10-17-round6/hash-radix/README.md) captures
the exact parent slot while descending. Saving a child at the same complete
tagged link needs no parent publication; relocation needs only that eight-byte
slot. This applies mo:fast's local structural-update pattern without changing
Radix's representation. Compare both address and tag. Sparse slots use sorted
index positions; dense slots use the edge byte, so their offsets differ.

The proof is the exclusive synchronous traversal: changing a descendant cannot
move its still-live ancestor or alter that ancestor's slot layout. No callback
or borrowed slice may intervene. Child removal, changed occupancy and compressed
prefix repair still require the structural path. Value-reference accounting and
cursor invalidation remain; skipping an unchanged ancestor is not skipping a
mutation of the child. Existing Hash point fusion is already implemented, and
Hash cursor fusion remains a future question.

## 4. Shared reads: retain initialized scratch, not stale data authority

The access lane's narrow candidate keeps `Memory::with_bytes` scratch length at
its initialized high-water mark, reading and lending only `scratch[..len]`.
Baseline `resize(len, 0)` truncates on a short request and fills the reintroduced
tail on the next longer request, even though the backing read then overwrites
it. Growing only when required avoids that repeated fill without uninitialized
memory or a new cache. [Rust `Vec::resize` semantics](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.resize).

The requested range must be fully read before the callback runs; neither stale
tail bytes nor the workspace's larger length are exposed. Existing nested-read
scratch isolation remains necessary. This does not alter descriptor admission:
mo:fast's no-safepoint cursor proof is useful inspiration for scoped reuse, but
it cannot establish a saved RSX descriptor's current owner, state or incarnation.
The rejected actor-lifetime field cache is not reintroduced.

## 5. Current roots: reuse maintained liveness, retain other authority checks

The fifth candidate reuses a narrow Store invariant: publication admits a root's
allocation, and free clears the descriptor and its scoped cache before reuse.
An exact match with the current admitted descriptor's full `BlockId` therefore
does not need a second allocation-start bitmap read. Header identity, ownership,
incarnation, flags, extent and geometry checks remain; arbitrary or former roots
still require bitmap admission. The [IC note](2026-10-17-round6-ic.md#minimal-locality-diagnostic)
records why removing this byte read may help stable overlap, and why remaining
payload reads can still incur the same mapping. The earlier Hash-only private
root read was superseded without implementation.

## Future hypothesis: align private slots with bounded Hash clear traversal

[Hash clear](../../../ver1/crates/cdk-rsx-collections/src/hash_map.rs) visits directory
children in low-nibble partition order; leaf groups and collision chains need not
be sorted. [Private pools](../../../ver1/crates/cdk-rsx-store/src/storage/pool.rs) select
slabs by resource and size class, filling slots in allocation order and later
reusing available slots. Consequently, a 1,024-entry clear may visit entry slabs
scattered across many 64 KiB regions. This is a source-based hypothesis, not an
attribution of the 6.79-billion-instruction total.

Bounded partition-affine placement could improve traversal locality, at the cost
of more partial slabs, controls and warm-empty reservations. Partition-specific
pool keys alone would not guarantee 64 KiB colocation: backing slabs still come
from the shared allocator. Denser retained traversal can help while separate
stable reads sharing 4 KiB source pages can lose the first-read shortcut. Point
reads, insertion and churn must remain controls. Ownership and root composition
would stay unchanged; placement must preserve exact slot liveness, reference
release, duplicate-free rejection, reuse and retirement.

There is no matching clear-region evidence yet. The old 4,096-entry diagnostic
counts requests and bytes; the new 100k range fixture covers point/get32 only.
A future diagnostic should trace the matched 100k population's early, middle and
last clear calls, comparing budgets 32 and 1,024. Classify entry/node slabs,
pool controls, descriptors and ordinary allocator traffic; report ordered 4 KiB
overlap and deduplicated 64 KiB region unions per call. This would establish
geometry, not IC charges or expected savings. Require that evidence before a
layout/API proposal; no additional candidate or run is requested this round.

## Future priority: inline singleton Hash payloads without changing node geometry

Current `Group` stores an eight-byte hash and a sixteen-byte `EntryId`; every
key/value pair, including `u64/u64`, sits behind that link in at least a 64-byte
entry slot. The 392-byte node read already includes the complete group. Only
header bytes zero and one hold node kind/count, leaving room for a sixteen-bit
inline-group mask. A fixed, reference-free key/value encoding totaling at most
sixteen bytes could occupy the existing head field for singleton hash groups.
This removes an entry allocation, dependent read and eventual free, without
changing fanout, split threshold or node extent.

This was **not** tested by the [rejected Round 3 adaptive layouts](2026-10-17-round3.md):
both changed node capacities while retaining external entries. It is closer to
the [accepted Radix inline-value mechanism](../2026-10-17-round4/radix-inline/README.md).
CHAMP likewise distinguishes directly stored data from links and retains a
separate exact-hash collision representation; its immutable JVM timings are not
an IC prediction. [Primary paper, §§3–4](https://michael.steindorfer.name/publications/oopsla15.pdf).

Eligibility must use both codecs' fixed encoded widths and `REFERENCE_DEPTH ==
Some(0)`, including zero-width types. A real flag distinguishes zero bytes from
absence or a pointer. Equal full hashes still require decoded-key equality;
unequal keys with the same hash promote the inline pair to the ordinary chain.
Promotion can copy validated encoded value bytes without invoking its decoder.
Preserve the stored key on equality-equivalent replacement, decode values only
when the operation requests them, and keep callbacks/encoding errors before
publication. All splits, swaps, cursors, bounded clear and conversion paths must
preserve the representation flag. Reference-bearing/variable/wider profiles keep
their exact ledgers and entry chains. Format and recursive schema must fingerprint
the selected widths/profile; no old-format reader is needed for this prototype.

This is a more direct future priority than partition-affine allocation because
it removes entry work instead of rearranging it. It has no measured speedup yet:
remaining node/metadata reads can still cause stable mapping, allocation history
changes, and overwrites dirty the leaf rather than an entry region. Collision
promotion adds work. Any later trial must retain both-placement point, insert,
overwrite, traversal, clear, collision/churn, decoder-avoidance and reopen
controls, including zero/all-zero encodings and unsupported-profile fallbacks.
No new experiment, API commitment or production change is selected this round.

## IC and measurement boundaries

The [IC research note](2026-10-17-round6-ic.md) records the source-version
boundaries, current generated-code evidence and diagnostic interpretation.

Keep packed index changes in bounded contiguous windows rather than replacing
one read with many tiny stable calls. Co-traversed retained objects sharing a
64 KiB tracking region may help, while separate stable reads sharing a 4 KiB
source page can lose the first-read shortcut. Repeated metadata writes often hit
already-dirty regions; fewer native requests do not imply one fewer charge per
request. Skipping the only write to a parent region has a different opportunity
from narrowing a write to a region already read and about to be dirtied.

Use the [round's complete-catalog screen](../2026-10-17-round6/README.md)
at 100, 10,000 and 100,000 entries in both placements. Preserve cold singles,
batch32, population, splits, reuse, scans and bounded clears. In particular,
retain the 10k NodeStore and auxiliary Radix controls that exposed earlier
regressions. Native counters identify removed work; ordinary IC measurements
decide whether it matters. No new native result is claimed by this research.

Read-only local sources were checked on 17 October: plugin checkout `d635e59`
and SDK checkout `27706ee`; the two linked source files were clean at those
commits. Upstream comparison is the installed 0.7.2 crate used by
`../cdk-rs-bench`, pinned above. All research writes remain in this repository.
