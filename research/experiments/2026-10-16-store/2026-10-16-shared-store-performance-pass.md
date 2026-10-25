# Shared Store access, private pools and mixed objects

16 October 2026. This implementation replaces the corresponding prototype paths
with Store format 8 and object ABI 2. Earlier formats are rejected; there is no
compatibility reader, alternate Store or application migration for the kernel's
own unreleased representation. Performance claims require the final frozen IC
artifacts; source-level savings and native request counts are not instruction
measurements.

The independently reviewed [accepted benchmark report](../../archive/benchmarks/reports/bench-2026-10-16-193017.md)
contains final tables, matching mo:fast comparisons and remaining regressions.
It uses the bounded-affinity production implementation qualified below;
intermediate observations in this note retain their stated candidate labels.

## Decision and boundaries

Keep the application contract: one marked actor root, private module-owned
memory, injected transient services, scoped access and composed explicit root
upgrades. Improve common infrastructure before replacing collection algorithms.
The implementation uses existing Rust borrow boundaries and generated access
proofs; it does not add a separate execution engine, transaction journal or
general garbage collector.

The earlier [scan investigation](2026-10-16-map-scan-next-steps.md) and
[architecture experiments](2026-10-16-next-store-experiments.md) describe the
hypotheses. The preceding [format-7 implementation](2026-10-16-rooted-typed-store.md)
remains historical evidence, including its known allocator and whole-record
limitations. This record describes which of those limitations changed.

## Implemented layers

| Layer | Current implementation | Boundary retained |
| --- | --- | --- |
| Shared access | `read_window_into` checks allocation/range and byte budget, then copies directly into a reusable collection-owned buffer | No pointer escapes, no universal page cache, budget checked before buffer growth/backing access |
| Scoped access | Sealed `ImmutableScope<A>` can be produced only by the exact immutable query capability | Update views receive no such proof; other service operations may mutate between update steps |
| Map read path | Read-only leaf representation; bounded owned payload windows; immutable-scope admission reuse | Exact `get`/`range` payload isolation, no payload for key-only steps, raw/update revision checks |
| Shared allocator | Resource-owned size-class controls and bitmap slabs for private structural slots | Same resource lifetime/arena, protected allocator metadata, bounded retirement, no exported slot identity |
| Sequence engine | Pooled chunks/radix nodes, contiguous page reads, batched prefix removal | Full indexing, absolute Log/Ring positions, general values, reference counts and external payload cleanup |
| Object codec | ABI-2 fixed prefix with canonical variable tails | Explicit deterministic bytes and bounds, recursive build-time object contracts, one allocation per object |
| Field updates | Narrow fixed-field writes, including fields with persistent references | Retain additions before publishing, release removals afterward, preserve aliases in unrelated fields |

### Shared access and Map traversal

The owned-window helper copies once into its destination on either backend.
It avoids copying stable bytes through intermediate scratch when the collection
needs to keep its own window. Existing `read_block_with` and private callback
loans remain appropriate for decoding within one immutable read; retained memory
can lend bytes for that callback. No borrowed backing slice survives a cursor
step or memory growth.

Map cursors store owned keys and payload offset/lengths, avoiding encoded key
copies needed by the mutation representation. `next()` may fetch up to 4 KiB
from the current leaf's payload allocation. The window can include neighboring
values and intervening reference-ledger bytes, but only the returned value is
decoded. `next_key()` requests no payload. Exact lookup and bounded `range`
continue reading only selected values; range checks its upper bound before
fetching an excluded value. One call to `range`/`keys` reuses admission throughout
its uninterrupted immutable interval.

An immutable scoped cursor reuses initial admission through its sealed access
proof. Update and raw cursors check resource identity and revision before using
cached state on every step. They still reject same-map mutation; unrelated
updates remain allowed between steps. The application API and Map tree layout
are unchanged. Pagination across scopes remains a fresh seek, not a snapshot.

### Resource-private allocation

Format 8 uses `ICRMEM08` and 240-byte descriptors. The new descriptor field is
a private class-registry head. A class uses eight-byte-aligned stride
`max(64, align_up(requested_bytes, 8))`, no larger than 3,936 bytes, a 256-byte
control and 4-KiB slab backings. A slab has a 96-byte physical header plus
64 bytes of metadata and bitmap; the remaining bytes contain headerless slots.

Slots are actual tagged payload addresses, never fabricated `BlockId`s. The
unsafe collection boundary proves liveness, owner and extent. Public resources
and external blocks retain their full identity/incarnation checks. Ordinary
block reads/loans/length queries, writes, root assignment and free reject pool
controls/slabs. Slab creation initializes its metadata; claiming a slot zeros
its aligned stride before applying the prefix. Unused slots may contain old
bytes, so private reads require a live-slot proof and checked public reads are
excluded.
Each class has one active allocation slab, stored at control offset 48 and
excluded from its available list. Allocation fills it, then selects/unlinks
another available slab or creates one. Returning a slot in a full nonactive
slab lists that slab without rewriting links in the partial active slab.
Each class retains at most one empty slab, active or listed; additional empty
slabs return to the buddy allocator. Partially occupied slabs are not compacted. Bounded resource
retirement reclaims physical member backings and all remaining slot accounting.

`allocated_blocks/bytes` count physical controls/slabs. `private_slots` counts
live slots, `private_slot_bytes` their aligned capacity, and
`pool_reserved_bytes` whole slab reservations. The last measure overlaps
allocated bytes. Tiny first use can cost more physical memory; dense long-lived
collections and reuse must be measured separately. There is no 255-class/module
restriction or app-chosen slot number.

The sequence engine is the current pool consumer: chunks and radix nodes use
slots, while the sequence header and external variable values use checked
ordinary allocations. Cursor pages decode the requested contiguous slot span
once per chunk. External payloads still need individual checked reads. Prefix
truncation and Log pruning share admitted header state and final publication,
skip decoding discarded reference-free inline values, and retain reference and
external allocation cleanup. Ordinary within-chunk push/pop still has its own
metadata work; pools do not imply every sequence operation becomes cheap.

### Bounded sequence index/data affinity

The final selected refinement changes the sequence engine's compiled placement
policy. Its radix node remains 256 logical bytes. When `chunk_bytes::<T>()` is
256 through 512 inclusive, an index node requests that chunk size and therefore
shares the resource's pool class with data chunks. For every other profile it
requests 256 bytes. This bounds index capacity amplification and keeps wide
profiles compact. Deque, HistoryRing and AppendLog share this policy; there is
no application option, new allocator interface or retained alternate policy.

The bounded ordered diagnostic covered six profiles: fixed widths 7, 8, 15,
16 and 64, plus variable inline capacity 64. The eligible fixed widths 8 and 15
changed index/data placement; excluded wide profiles restored the compact
layout exactly. External 1024-byte values were not part of that ordered
diagnostic. Source and native sequence tests separately cover their compact
index selection, reuse, reopen and retirement. Actual-IC qualification and
matched benchmark results for the accepted refinement are recorded separately
under `accepted-affinity/`; preceding candidates remain historical.

Small retained sequences still expose a separate first-use problem. A 4-KiB
slab cannot fit a warm near-root free fragment that could hold the preceding
512-byte chunk allocation. The resulting placement can make reuse or pop
expensive even when logical work is small and controls are already local to the
root. The accepted affinity policy does not fix that physical constraint.
Adaptive small initial slabs, potentially growing from 512 bytes or 1 KiB to
4 KiB, remain a research proposal. An eight-byte slot backlink is one proposed
way to locate variable-sized backings; it is not the implemented format or a
qualified optimization. Current pools still use fixed 4-KiB slab backings.

### Locality diagnoses from the first integrated pilot

The observations in this subsection precede the bounded index/data-affinity
refinement. They explain why it was investigated; they are not its final results.

The first integrated sequence pilot exposed costs that native request totals
alone did not explain. The ordered
[region traces](../../archive/artifacts/2026-10-16-store-sessions-pools/diagnostics/region-probe)
separate startup from the measured operation and translate the retained Store
offset to its actual hosted base. They record requested ranges, not replica
faults. The [detailed diagnostic record](2026-10-16-pool-region-diagnostic.md)
tracks before/after allocation agreement and the active-slab correction's ordered
traces. Two read diagnoses remain relevant:

- Retained 100k-entry single reads made the same six logical requests, but the
  pooled layout touched three new 64-KiB regions after startup versus two in the
  baseline. This is consistent with an additional retained mapping cost; it is
  a locality inference supported by the request trace and earlier IC probe.
- Stable 10k-entry single reads made the same five logical requests and had the
  same 64-KiB region union. The packed index instead read two eight-byte words at
  `0x9240` and `0x9700` within the same 4-KiB source page. Their order is consistent
  with the [previously observed first-copy/second-mapping stable path](2026-10-16-mo-fast-optimization-reference.md#same-binary-probe-first-and-repeated-access-behave-differently).
  Distinct-region counts alone therefore cannot predict the instruction change.

A separate write trace identified an avoidable remote update during prefix
removal. Adding a newly nonfull front slab to the availability list rewrote the
previous link of the active partial tail slab: an eight-byte write at
`0xf2090` or `0x1f090` in the investigated fixtures. The `0x90` displacement is
the physical 96-byte header plus slab metadata's `S_PREV` offset 48. Keeping the
active allocation slab outside that list removes this particular relationship.
The accepted post-correction native traces show no extra write region in all
eight investigated prefix-removal cases, while all twelve single-read ordered
traces remain byte-identical to the pre-correction traces. This isolates the
allocator correction from the remaining read-placement behavior. The
[post-correction PocketIC pilot](../../archive/artifacts/2026-10-16-store-sessions-pools/collections-active-pilot.json)
passed all 84 Queue/Log cases and removed the regression in all twelve measured
remove/prune groups. The [matched comparison](../../archive/artifacts/2026-10-16-store-sessions-pools/collections-active-pilot-comparison.json)
records those intervals. This supports the correction for the investigated
workloads; the final broader cohort and actual upgrade/rollback qualification
remain separate evidence.

The [post-correction cold-position probe](../../archive/artifacts/2026-10-16-store-sessions-pools/cold-sequence-reads/active-results.json)
verified 128 calls: baseline/candidate, two arenas, two populations and sixteen
positions per case. Each position has one trial restored from the same populated
snapshot; this is a position distribution, not repeat-trial stability or proof
of physically cold host caches. Counters remained unchanged from the pre-fix
read probe, as expected for a write-list correction.

| Backing | Existing entries | Change in mean body instructions across sixteen positions | Median paired position change |
| --- | ---: | ---: | ---: |
| Retained | 10,000 | −12.38% | +0.17% |
| Retained | 100,000 | +0.12% | +0.16% |
| Stable | 10,000 | +14.49% | +0.23% |
| Stable | 100,000 | −6.26% | +0.15% |

The near-flat paired medians conceal costs moving between positions. In
particular, the stable 10k mean regresses; this pass does not make every point
read faster or neutral. The accepted report uses the later bounded-affinity
cohort and its independently checked artifact matching; this table remains
evidence for the preceding candidate.

No eager stable cache is introduced in this slice. A bounded, operation-local
fetch strategy that considers source-page overlap and access order remains a
future experiment. It must preserve exact validation, useful payload isolation,
temporary-memory bounds and mixed-workload performance.

### Mixed records and selected reference updates

Derived records place fixed fields and variable-field descriptors in a compiled
prefix. Each variable descriptor is an eight-byte `u32` offset/length pair;
canonical tails follow in deterministic field order in the same allocation.
`OBJECT_SIZE` stays `None` for mixed records, while `OBJECT_PREFIX_SIZE` and
`OBJECT_MAX_SIZE` describe truthful bounds. The ABI-2 object identity includes
these bounds and recursive member representations. Decoders check ordered,
bounded, fully consumed tails.

Fixed getters/setters remain narrow beside a large variable value. Fully fixed
objects use the existing admission cache; mixed prefix access checks current
metadata/schema/bounds and the selected range. Variable-field getters/setters
still decode or repack the complete object. They do not allocate each field
independently. Growing a tail may relocate the one allocation without changing
its resource identity.

A fixed reference-bearing setter reads only that field's prior value, counts
old/new occurrences, retains additions, writes the field, and releases removals.
Other fields may alias the same child and remain correctly counted. This replaces
whole-parent decoding for fixed reference replacement without removing graph
checks or IC rollback. Whole-object `get`/`edit` remains available.

## Qualification and evidence

The selected bounded sequence index/data-affinity refinement passed its
[fresh qualification](../../archive/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/qualification.md).
The [accepted artifact directory](../../archive/artifacts/2026-10-16-store-sessions-pools/accepted-affinity)
and [execution provenance](../../archive/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/execution-provenance.json)
identify the actual format-8 IC artifacts, executed harnesses/server and 253
frozen source inputs that remained unchanged. The accepted implementation passed
550 workspace tests, four Shop V1 tests and 278 Store-without-derive tests;
these 832 executions overlap across configurations. Actual-build
contracts passed 75 negative/four positive codec cases and three negative/one
positive Wasm authoring cases, along with formatting and source policy.

Fresh PocketIC qualification passed the four ordinary canisters, the async
fixture and the complete low-level suite using thirteen newly built Wasms.
The mixed-prefix/private-pool probe exercised scalar and variable-field changes,
duplicate references, 512 removals/refills in a 768-entry sequence, a late trap
restoring the exposed retained Store extent and complete stable image, keep-memory
upgrade and further mutation. Actor conversion crossed IC execution rounds;
queued work waited for the finished root, and late failure restored both arenas
and the old executable. The async fixture covered callback-trap cleanup, drain
and upgrade. Exact logs, hashes and limitations belong to the qualification
record. The [pre-affinity qualification](../../archive/artifacts/2026-10-16-store-sessions-pools/qualification.md)
and preceding format-7 artifacts remain historical evidence.

Focused native checks supplied by the implementation owners cover Map window
budgets, exact/key-only read isolation, stale cursors and scope lifetimes; pool
ownership/reuse/counters; sequence page decoding, small Ring capacities, external
payloads and final retirement; mixed object bounds/growth/reopen and duplicate
reference multiplicity. The final record is authoritative about complete suite
execution and actual generated Wasm, including upgrade and rollback. The final
broader benchmark cohorts were evaluated separately from correctness
qualification. Their [accepted report](../../archive/benchmarks/reports/bench-2026-10-16-193017.md) provides the
performance claims, comparison denominators, provenance and remaining regressions.

Benchmark reports belong at repository root with dated filenames. Compare the
frozen before and after cohorts, not prior historical traces with different
semantics or runtime versions. Preserve single operations on an already populated
100k Map, checksum-consumed entries, key-only traversal and linear predicate
scans as separate cases. Inspect split/growth/reuse and first-use reservations
alongside medians. Method-body counters exclude other execution phases and
cannot establish total IC message cost or latency.

## Remaining opportunities

- Measure pool adoption for other structural layouts; Map has not moved to pools.
- Remove remaining within-chunk mutation overhead only with a maintained proof
  and measured benefit; cached metadata already avoids many physical reads.
- Give variable fields independent selected access without silently changing
  ownership, growth or deterministic object contracts.
- Qualify mixed/interleaved small collections, fragmentation and physical region
  locality. Fewer logical reads or denser slots do not prove fewer replica faults.
- Keep CDK entry/encoding/runtime costs separate from Store operation costs.

No universal speedup, exhaustive corrupted-image validation, full-capacity
qualification or complete Takt/Reactor/Rechain port is claimed by this slice.
