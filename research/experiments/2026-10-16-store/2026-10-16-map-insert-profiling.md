# Where the Map insertion instructions go

**Qualification correction, 17 October 2026:** source review found that the
instrumented collector holds a mutable reference to its state while allocating
the output, allowing the instrumented allocator to reborrow that state. Phase
attribution and trace evidence require a corrected reproduction; their numerical
reconciliation does not establish Rust aliasing safety. Control mode returns
before that state access, so its uninstrumented intervals and independently
measured production benchmarks are not implicated. Frozen artifacts remain
unchanged. See the [source review and affected artifacts](../2026-10-17-collection-notes/2026-10-17-optimization-review.md#historical-diagnostic-collector-qualification).

The original run suggested that memory access and IC charges dominated, followed
by Store metadata processing and complete Map-node decoding. Its interpretation
of the search path and key-comparison share requires the qualification above.
No production optimization was applied in this investigation.

The frozen evidence is
[`artifacts/2026-10-16-map-insert-profile-final/`](../../archive/artifacts/2026-10-16-map-insert-profile-final).
The earlier `map-insert-profile` and `map-insert-profile-v2` directories are
diagnostic development runs, not the final operation-level attribution.

## What was measured

The fixture uses the normal application pattern: one root attachment, an opaque
module memory handle, a bound service, and its generated Map accessor. A shuffled
100,000-entry `Map<u64,u64>` is saved once, then the identical canister snapshot
is restored before every measured request. Full baseline verification, fixture
construction, leaf-shape queries, Candid transport, and postcondition checks are
outside the reported intervals.

Six independent PocketIC 16 instances run concurrently. The retained and stable
variants each have a paired control and phase-instrumented build, plus a separate
detailed backend-trace build. There are 54 cases in each paired variant, repeated
three times, and 47 single-operation/control cases in each trace variant:
**742 verified samples**. The paired samples reproduce exactly across trials and
have identical committed memory metrics, logical outputs, and selected leaf
shapes. Detailed trace batches are excluded because their event vectors can
exceed the SDK's reply envelope; both paired builds still measure all batches.

The phase collector uses fixed, prewarmed storage in both builds. Gross exclusive
intervals are recorded separately for the operation subtree and the entire body;
operation exclusives sum exactly to the `Operation` span. Instrumentation adds
counter calls, bookkeeping, and code-generation effects. Its phase percentages
describe the instrumented execution; they are not an exact decomposition of the
uninstrumented control's instruction count. Backend charges also include IC
accounting, so they are not literal CPU cycles spent copying bytes.

## Control measurements: existing 100,000-entry Map

These are **uninstrumented operation intervals**, including the generated module
accessor, Map operation, and small observable result calculation. They exclude
root admission/finalization and any explicit read warmup.

| Operation | Retained instructions | Stable instructions |
|---|---:|---:|
| Get an existing key at rank 50,000 | 761,740 | 608,435 |
| Get the adjacent absent key | 596,013 | 522,778 |
| Insert that absent key, standalone message | 1,091,326 | 936,526 |
| Insert after reading that absent key in the same scope | 509,970 | 433,579 |
| Single insert into selected non-full leaf | 441,206 | 524,760 |
| Single insert into selected full leaf, causing a split | 1,576,544 | 1,658,134 |
| 32 neighboring inserts, total | 6,603,160 | 6,584,769 |
| 32 scattered inserts, total | 13,851,950 | 14,069,785 |
| 32 append inserts, total | 5,770,015 | 5,854,444 |
| 128 append inserts, total | 18,181,048 | 18,674,663 |

Eight standalone insertion positions vary substantially: retained ranges from
441,206 to 1,091,418, with a median of 941,923.5; stable ranges from 524,760 to
952,743, with a median of 936,572. The chosen split case is additional to those
eight probes. The full leaf contains 32 entries before insertion; the selected
non-full leaf contains 18. Both have three branch levels above the leaf.

Warmup is not free. For the rank-50,000 example, its separately measured read
cost is 595,949 retained or 522,714 stable. Adding that read to the subsequent
insert gives 1,105,919 or 956,293 instructions, respectively—slightly more than
the direct insertion. This experiment demonstrates shared access/state warming,
not a recommendation to add a throwaway lookup before every insert. The body also
contains explicit profiler reset work before the warm operation; that reset is
outside the read and insert intervals.

Neighboring batches amortize repeated setup and access overlapping regions more
effectively than scattered batches: stable costs about 205,774 per neighboring
insert versus 439,681 per scattered insert. These are persisted-map batches;
they are not the historical mo:fast workload that constructs a map in the same
call before timing new inserts. No new mo:fast speed ratio is claimed here.

## Exact operation-subtree attribution

This table uses the representative standalone insertion adjacent to rank 50,000.
The paired control above is 1,091,326 retained / 936,526 stable. With phase
instrumentation, the measured operation interval is 1,194,087 / 1,043,494; the
slightly narrower attributed `Operation` span totals below exclude 574 outer
timer/guard instructions. Observer inflation is about 9.42% / 11.42% for this
case. It is larger in long batches: approximately 38.5–38.7% for neighboring
32-entry insertion. Do not use instrumented batch totals as production results.

| Exclusive layer inside `Operation` | Retained instructions | Share | Stable instructions | Share |
|---|---:|---:|---:|---:|
| Backend memory operations and IC charges | 977,180 | 81.87% | 817,515 | 78.39% |
| Map algorithm, decoding, comparison and repacking | 109,493 | 9.17% | 109,493 | 10.50% |
| Store metadata, admission, publication and allocation logic | 79,259 | 6.64% | 87,297 | 8.37% |
| Transient Rust allocator | 24,136 | 2.02% | 25,170 | 2.41% |
| Binding and operation harness | 3,445 | 0.29% | 3,445 | 0.33% |
| **Attributed operation total** | **1,193,513** | **100%** | **1,042,920** | **100%** |

Nested backend/allocator calls are removed from their Map or Store parent's
exclusive interval. These rows therefore do not double count one another.
Inclusive phase totals can overlap, particularly for recursive tree descent;
they must not be added together.

The largest individual stable exclusive intervals are:

| Phase | Calls in operation | Instructions |
|---|---:|---:|
| Backend reads | 31 | 575,461 |
| Backend writes | 4 | 242,054 |
| Complete index-node decoding | 4 | 53,487 |
| Block admission | 12 | 25,418 |
| Leaf payload gathering/repacking | 1 | 24,305 |
| Block-header decoding | 6 | 19,181 |
| Tree descent outside its children | 4 | 15,271 |
| Checked-read wrapper | 7 | 12,549 |

The complete per-phase and per-case data, including allocator, descriptor,
directory, publication, reference and finalization phases, are in
[`phase-attribution.csv`](../../archive/artifacts/2026-10-16-map-insert-profile-final/phase-attribution.csv).
The scalar workload has no stored child handles to release; a reference-related
phase can still perform empty-reference checks. It does not imply a GC or journal
is doing substantial work here.

## What actually happens along the path

The representative insertion loads **four Map nodes: three branches and one
leaf**, invokes their search routines, and saves **one leaf**. There is no leaf
split, branch split, or ancestor rewrite in that example. The global dataset is
not scanned. The cost comes from the path plus the machinery used to admit,
decode, read and update its blocks.

Inside the operation, retained storage performs 24 backend reads, five byte-lend
calls and four writes; stable performs 31 reads and four writes. The complete
measured body adds scope/module infrastructure access: its retained trace
has 53 reads, five lends and four writes; its stable trace has 60 reads and four
writes. Those whole-body counts must not be mistaken for Map-node counts.

The ordered traces identify separate index blocks, a value slab, arena-header
magic, live-allocation bitmap bytes, block headers and descriptor updates.
Small metadata reads can therefore touch storage regions far from a node's key
bytes. The current arena bases are spaced by 1,060,864 bytes; their metadata is
not inherently colocated with every index node that needs it. Required safety
checks are useful, but repeating remote metadata access can be expensive.

The leaf already has enough allocation capacity for the representative insert:
the existing 128 live value bytes become 136 live bytes in the same payload
allocation. The complete contents are gathered and written again. Allocation
statistics remain unchanged for that non-split insertion. Thus, merely reserving
more bytes would not remove the current payload-repacking work. A selected split
does allocate: it adds two blocks and 1,280 allocated bytes in this fixture.

The backend trace is a separate, more intrusive diagnostic build. It records
requested ranges, actual retained Wasm addresses and stable scratch addresses,
not every Wasm load. A byte-lend range is an upper bound on what its callback
touches. Growth requests are not reads. Event elapsed intervals may nest and are
not additive. See the
[trace interpretation notes](../map-insert-profile/MEMORY-TRACE.md) and
[`ordered-memory-events.csv`](../../archive/artifacts/2026-10-16-map-insert-profile-final/memory-analysis/ordered-memory-events.csv).
The [structural memory trace note](2026-10-16-map-memory-attribution.md) maps the
neighboring rank-49,999 probe to exact source/header/bitmap offsets and shows a
matched stable-copy interval changing by 80,000 instructions after a read. Its
rank-49,999 control totals are a separate probe from the rank-50,000 tables here.

## Scope cost and the diagnostic fixture

The original full API benchmark remains the reference for ordinary application
body costs. This diagnostic fixture reproduces its representative inner insertion
cost closely, but its outside-operation body cost is about 257,000 instructions,
versus roughly 98,000 in that earlier benchmark. Even the diagnostic empty scope
costs 256,761, with only 271 inside its empty operation interval.

That additional approximately 160,000 is a diagnostic-fixture/layout effect;
its precise attribution has not been isolated. The much larger profile result,
stack layout, buffers and added code can change first-access behavior. It would
be wrong to call the diagnostic body's entire cost canonical root admission, or
to subtract it from a differently compiled original canister as an exact constant.
The operation-only ledger is the basis for the layer comparison above.

## Best next experiments

1. **Redesign Store authority and validation for fewer runtime accesses.** Move
   static layout, codec bounds, collection geometry and declared type facts into
   compile-time contracts. The current 96-byte header, separate live bitmap and
   repeated arena checks are implementation choices, not requirements to preserve.
   Compare compact colocated authority metadata, an admitted capability authorizing
   multiple accesses, and handle/ownership representations that make redundant
   checks unnecessary. Changing allocation liveness, incarnation, mutable bounds
   and revisions still need a sound dynamic representation; that need does not
   require today's repeated reads. This is a shared-layer opportunity for all
   current and future collections.
2. **Make Map node access narrower.** Compare borrowed packed nodes or a compact
   fixed-key path with decoding entire branch/leaf vectors. Keep key search
   separate from value access. The current key-comparison routine itself is small;
   decoding and temporary allocation are more promising targets.
3. **Use available payload capacity without repacking every value.** Test a slot
   layout, offsets/free bytes, and narrow metadata/payload writes. Existing slack
   already avoids allocation in the non-split example, so the important change is
   how the layout uses that slack when adding eight new value bytes.
4. **Measure controlled spare capacity and locality together.** Experiment with
   leaf fill factors, reserved leaf/payload space and nearby allocator capacity.
   This may reduce splits and relocation, but a wider live footprint can increase
   lookup region touches. Compare split and non-split single inserts, persisted
   lookups and batches; do not assume extra capacity is automatically faster.
   Also compare colocating tiny fixed values with their index versus separate
   payload storage, while retaining key-only traversal and separate large values.
   The best placement can depend on the statically known workload/codec profile.
5. **Keep scope costs separate.** Continue using ordinary bound services, and
   compare the canonical application fixture when changing admission/finalization.
   Avoid introducing collection-specific privileges into Store or removing the
   opaque root ownership model to obtain an artificial microbenchmark win.

## Evidence and reproduction

```sh
bash research/experiments/map-insert-profile/run.sh
```

The final run uses the pinned compiler, wasm64 only, six freshly prepared Wasms,
PocketIC 16.0.0, and six concurrent workers. All 100,000 baseline key/value pairs
are verified for each installed variant. Each measured case verifies output,
length, fixed sentinels, inserted/read keys and their immediate old neighbors.
The full/non-full leaf cases also verify the observed split profile. The runner
rejects truncated traces, overflowed/unclosed span stacks, and nonreconciling
operation attribution. The publisher checks paired logical/memory parity and
exact trial repetition. All six owned servers and temporary state directories
were cleaned up with process-identity checks.

Relevant outputs are
[`measurements.csv`](../../archive/artifacts/2026-10-16-map-insert-profile-final/measurements.csv),
[`summary.json`](../../archive/artifacts/2026-10-16-map-insert-profile-final/summary.json),
[`execution.json`](../../archive/artifacts/2026-10-16-map-insert-profile-final/execution.json), and
[`compiler-input-audit.json`](../../archive/artifacts/2026-10-16-map-insert-profile-final/compiler-input-audit.json).
Before-build, before-run and after-run source fingerprints match. Actual compiler
dependency files additionally audit 84 repository-local runtime inputs; two
included README files match the earlier snapshot taken before the first build.
The isolated source copies' production basis is recorded separately, and the
source archive, Wasm hashes, runner hash, server hash and compiler version are
retained alongside the raw results. The [experiment README](../map-insert-profile/README.md)
and [instrumentation notes](../map-insert-profile/INSTRUMENTATION.md)
describe the copied sources and measurement limits.
