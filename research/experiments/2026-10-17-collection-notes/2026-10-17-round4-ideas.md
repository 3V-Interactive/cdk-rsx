# Round 4: remove work before changing geometry

Research against `c2ae4fa` and the [032600 baseline](../../archive/benchmarks/reports/bench-2026-10-17-032600-summary.md),
2026-10-17. These notes explain the five experiments now recorded in the
[working result](2026-10-17-round4.md) and
[independent review](2026-10-17-round4-review.md); source approval is not final
selection. [Round 3](2026-10-17-round3.md) already accepted
borrowed Hash reads, pooled Radix values through 1,024 encoded bytes and shared
access/publication improvements. Its two adaptive Hash layouts remain rejected;
this round does not reopen them.

## Allocation with initialization

`initialize_payload` already writes the supplied prefix once and clears only the
tail. The targeted gap was grouped allocation: `alloc_in(group, len)` cannot
accept that prefix, so fresh Map blocks can be zeroed before their real bytes
are written. The experiment added a generic prefix operation while keeping group
ownership, accounting and publication in the existing path. It is **rejected**:
the [screen](../../archive/artifacts/2026-10-17-round4/grouped-init/report.md) finds a maximum
body saving of 0.05218% and unchanged 100k Map single insertion. That does not
justify the new API and adapter surface for these workloads.
[Current allocator](../../../ver1/crates/cdk-rsx-store/src/storage.rs),
[Map allocation sites](../../../ver1/crates/cdk-rsx-collections/src/map.rs)

Rust's `Vec::spare_capacity_mut` demonstrates initialization before publication.
The candidate's safe prefix API retained complete initialization, including
clearing reused tails; fresh IC growth being zero does not make reused slots zero.
[Rust initialization API](https://doc.rust-lang.org/std/vec/struct.Vec.html#method.spare_capacity_mut)

The pinned IC instrumentation charges bulk copy/fill by operation and length.
Fewer copies can therefore help even with unchanged tracking regions, but this
screen shows why backing-call savings alone are insufficient.
[IC instrumentation](https://github.com/dfinity/ic/blob/ef2369f7abab66b2254995e73355002a8130987f/rs/embedders/src/wasm_utils/instrumentation.rs)

## Inline fixed, reference-free Radix values

ART's author describes placing tuple identifiers directly in pointer slots,
using a tag to distinguish them from child pointers. The useful principle is
removing a dependent allocation/read when the payload fits an existing field.
RSX need not copy the pointer representation or native performance claims.
[Leis dissertation, section 3.2, page 47](https://mediatum.ub.tum.de/doc/1306494/1306494.pdf)

The [inline experiment](../2026-10-17-round4/radix-inline/README.md)
uses the existing 16-byte terminal-value field for
canonical codec bytes when `FIXED_SIZE == Some(width)`, `width <= 16`, and
`REFERENCE_DEPTH == Some(0)`.
A separate terminal-presence flag distinguishes absent values from all-zero and
zero-width values. Eligibility and width belong to the compiled collection
profile and its schema; they are not discovered per entry. Larger, variable or
reference-bearing values keep the selected pooled/ordinary representation.

Unlike the rejected adaptive Hash layouts, this does not grow routing nodes or
introduce capacity transitions. It removes the value slot for eligible types
and lets the terminal-node read supply the value. Key-only operations still do
not decode values. Check widths 0/1/8/16/17, zero/all-one encodings, keys that are
prefixes of other keys, replacement and conversion. Use codec encoding rather
than Rust struct layout; `size_of::<V>()` does not establish its persisted width.

## Materialize only the iterator result requested

Rust `Iterator::map` transforms each source item, so mapping entries to values
can still construct the discarded key. Laziness alone does not remove that work.
Database materialization research supports choosing where output is constructed;
its column-store design and benchmark ratios do not transfer to RSX.
[Rust iterator contract](https://doc.rust-lang.org/std/iter/trait.Iterator.html#method.map),
[Abadi et al., ICDE 2007](https://www.cs.umd.edu/~abadi/papers/abadiicde2007.pdf)

The first candidate made Radix's terminal step return `ValueRef` without a key.
Its [screen](../../archive/artifacts/2026-10-17-round4/radix-values/report.md) improves 100k
values-only scans by 29.36% retained / 25.69% stable, but regresses key/pair
scans; moving result construction changed generated call/return shape. The
[const-specialized successor](../2026-10-17-round4/radix-values-specialized/README.md)
restores the original key-bearing tuple path. The value specialization returns
an empty, nonallocating key descriptor with the payload and discards that
descriptor. Selection requires its own measurements.

Both retain the working key for pruning, order, revision admission and error
fusion. This avoids materializing an unused result key, not all key processing.
An empty key's original clone need not allocate; node-frame prefix/child vectors
are outside this experiment. Mixed projections and decode failures remain tested.

## Cache copied bound fields behind current admission

The [frozen cache candidate](../2026-10-17-round4/access/README.md)
replaces the initial one-field `Cell` proposal with a service-owned
`RefCell<Vec<Option<CachedField>>>`, lazily sized by compiled `FIELD_COUNT`.
Each eligible fixed field through 32 bytes has its own slot, avoiding alternation
between collections evicting one shared entry. Scoped views borrow this owner;
raw module views do not use it. The cache borrow ends after copying the entry
and before arbitrary decoding. Rust provides scoped dynamic borrowing; the
authority and invalidation proof is ours.
[Rust RefCell](https://doc.rust-lang.org/std/cell/struct.RefCell.html#method.borrow)

Before a hit, current resource admission and descriptor revision must still
establish the right Store, owner, incarnation and lifetime. Bind the cached
bytes to that object and the exact compiled field offset/width. Cache original
validated bytes, not a decoded value re-encoded by a user codec. Mutation through
every supported fixed-field, record-edit and replacement path must invalidate by
revision; retirement/reuse must never revive cached authority. Initialization
and upgrade rebuild transient bindings. A transient Store epoch minted on
`open`/`format` prevents native restore/retry from reusing an equal numerical
revision. Static field geometry stays compiled.

IC trapping message changes are not committed, including transient Wasm cache
mutations. A native test that restores only Store bytes does not reproduce that
complete boundary; it must restore/invalidate the cache or establish a fresh
Store identity; the candidate implements the fresh-epoch option. This adds no
runtime journal. Real query heap fills are discarded, so repeated cold queries
do not warm this cache across calls; previous committed update/startup access
must have seeded it. The [ordinary screen](../../archive/artifacts/2026-10-17-round4/bound-access/report.md)
measures warmed update execution and reports both gains and regressions.
Actual-query and cold/dynamic-binding controls are separate gates.
[IC message atomicity](https://docs.internetcomputer.org/references/message-execution-properties/#property-5),
[query persistence](https://docs.internetcomputer.org/guides/canister-calls/inter-canister-calls/#query-vs-update-calls)

## Reuse admitted private-pool control identities

The fifth [candidate](../2026-10-17-round4/allocator/private-release/README.md)
reuses the existing Write-scope class-control cache during private-slot release.
It adds no cache fields or allocation geometry. Current resource/slab/free-bit
admission remains; a hit requires the complete control identity and stride.
The proof depends on controls remaining live and immutable in identity/class
throughout an active resource's lifetime, as checked by the source review.

Cold misses fuse the header with the initialized immutable class prefix before
populating that cache. This follows the same bounded-read principle as the
accepted Hash/Object fusions. Warm release can avoid repeated admission reads;
cold single deletion adds class validation/cache insertion and can regress.
Measure both. Do not cache the mutable slab bitmap or list fields, or claim the
static format alone establishes control lifetime.

## Shared acceptance boundary

These candidates were discussed with their implementers and the IC researcher.
Retain the [round 3 target distinction](2026-10-17-round3-ic.md): March local
source, pinned October source and measured PocketIC 16 are different evidence.
Read/copy counts do not directly count 64-KiB metered regions; stable overlap
selection uses 4-KiB source pages. Inline values remove a dependent read, whereas
bound-field caching may merely move its first-access charge later. Cache storage
also touches transient Wasm memory. Measure complete body and inner intervals,
cold calls and loops, memory and lifecycle behavior before choosing the final
combination. No paper or source inspection replaces those matched IC results.
