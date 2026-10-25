# Fresh physical-accounting audit

> Historical evidence from the earlier simulator. Its source and executable
> probes remain in Git at `a0a35cd6`; old commands below require that revision.
> The current implementation and comparison are in [hybrid](../hybrid/README.md).

Reviewed 2026-10-19 at commit `6f9876d3dd69a6a2bfd9851bca7dfde91cc9b6f9`.
The measured source is frozen in [probe-results.json](../audit-physical/probe-results.json):
`model.py` SHA-256 `012d9eba8092afb94c2af53bf63e1194bf01d55374e769033c0c168406636705`;
`policies.py` `475db21e94af1265c8b7f102ac9ed2e7623f92e122ab603220610b837b6dd1fd`.
Source-line anchors below refer to that snapshot. Read the whitepaper, trace
contract, model/policies/tests, selected compact packets and earlier reviews.
All 40 existing tests passed. This audit changes no model or production code;
the compact standard-library probes live in [audit-physical](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/audit-physical/probe.py).

**Verdict:** no new absolute-region, execution-reset or A64/D64-union error was
found. Two actual validation/reporting defects were reproduced. Neither proves
the recorded page totals wrong. The main forward-looking hazard is giving a
moving allocator free pointer repair through the simulator's logical-ID map.
One plausible metadata-write optimization changes a discriminating boundary
case, but changes none of nine selected full-trace results. The independent
experiment audit's missing globally shared small-segment baseline is a stronger
current policy-selection objection than that metadata-write hypothesis.

## 1. Temporal overlap can disappear before the validator runs

**Classification: real validation bug. Severity: high for future candidate
qualification; unknown direction for current rankings.**

[replay's final loop](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py#L723) calls
[`assert_no_overlap`](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py#L599) only after the complete trace.
The [final-state digest](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py#L725) also contains only surviving
objects. Consequently, simultaneous live-slot overlap that ends before the
trace does is not rejected, and the digest cannot reveal it.

The `validation_fault_injection` probe forces only the second `Segment.take`
to return slot zero, after normal bump/live accounting. The trace allocates two
128-byte objects, writes both, frees both and ends. The faulty run is accepted
with exactly the good run's trace and logical-final-state digests. Its payload
placement digest differs, but that digest is not expected to match between
ordinary placement policies. This is fault injection exposing a missing
validator, not evidence that the present allocator itself overlaps objects.

Minimal fix: independently track each live slot/range at allocation and release,
checking duplicate slots, segment containment and cross-segment/backing geometry.
Do this in the unmetered host checker; those checks must not create fictitious
physical allocator traffic. Add this fault-injection regression. A moving model
will also need independent physical-byte or deterministic-content validation:
per-object write-history hashes cannot establish correct pointer repair or
copy preservation.

The parent handed this reproduction to the simulator owner for a separate fix;
this report does not implement it.

## 2. Free-list metadata residency is omitted from used-control reporting

**Classification: real reporting omission. Severity: low for the present cost
objective, medium for representation comparisons. Ranking impact: no change to
current A/D, reserved capacity or high-water totals.**

[Free](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py#L513) reads/writes an object's header and adds its slot
to the intrusive free list. Those links remain needed while the segment has
live neighbours. [The used-control calculation](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py#L569) counts
root/table/descriptor/segment/backing controls, while
[`live_object_header_bytes`](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py#L574) counts live objects only.
The free-slot links consequently appear in neither residency metric.

The `omitted_free_links` probe allocates 200 128-byte objects, frees 199 and
leaves one live. It reports 184 used allocator-control bytes and 16 live-header
bytes, although 199 intrusive link records occupy reusable slot headers with a
total 3,184-byte header extent. The exact necessary link width is not specified:
u8 indices fit this particular 255-slot slab, while u16 would use 398 bytes.
Neither width is an established universal minimum.

Minimal fix: report `free_link_records` and `free_slot_header_bytes` separately
as embedded metadata in reusable storage. Specify link width before reporting
used link-field bytes. Do not subtract these headers from reusable capacity or
add their bytes to reserved capacity: they are overwritten on reuse. Present
memory counters are partly overlapping categories, not a disjoint partition.

## 3. Whole-descriptor writes are a mechanism choice, with a real spill edge

**Classification: untested optimization hypothesis, not a correctness bug.
Severity: medium for a scalable allocator; no selected-result ranking change.**

[`segment_control`](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py#L307) reads or writes both the central
descriptor and the local 64-byte header on every allocation/free. A plausible
16-byte descriptor is `address:u64, previous:u32, next:u32`; occupancy, bump
position and the free head fit in the already-paid local header. Under that
representation, ordinary occupancy changes need not rewrite a descriptor whose
address and list links are unchanged. The current notes explicitly choose
dual updates, so changing this is another candidate mechanism.

The audit-only `TransitionDescriptorAllocator` charges all original reads,
all local-header/group traffic and every explicit neighbour write. It skips
only known unchanged own-descriptor writes. Neighbour writes invalidate its
cached comparison state, so uncertain cases remain charged. It preserves
trace/state/placement digests and reservation.

Across the nine selected mixed/uniform/large rows, it removes 2,628–5,424 measured
descriptor writes per run and changes **zero A64 or D64 regions**. In particular,
large compact remains 85.92M versus dense 82.56M. Reduced raw metadata bytes are
not evidence of an improvement to the stated objective.

There is nevertheless a useful falsifier. A 128 KiB directory with the compact
bank has 1,404 descriptor rows in its first region. Fill those slabs, allocate
one object in segment 1,404, then measure one further allocation into that
nonfull segment. Both variants have identical payload addresses, trace, state
and reservation:

| Mechanism | A64 | D64 | Projection |
| --- | ---: | ---: | ---: |
| Current dual descriptor/header writes | 3 | 3 | 480,000 |
| Descriptor changes only with its address/links | 3 | 2 | 400,000 |

The difference is one dirty transition, not faster asymptotic search. It shows
why a sustained-allocation/spill trace can distinguish mechanisms that the
selected cleanup-heavy traces do not. Minimal next test: a matched long-lived
population receiving and releasing small records over many allocation cycles,
with descriptor banks on both sides of a 64 KiB boundary.

## 4. Periodic compaction would otherwise inherit a free relocation oracle

**Classification: missing contract for a proposed extension. Severity: high;
likely bias strongly in favour of movement if omitted. No current-model bug.**

The present model is deliberately nonmoving. Logical IDs resolve through
[`Allocator.get`](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py#L554), then reads/writes use
[`Allocation.address`](https://github.com/Neutrinomic/cdk-rsx/blob/a0a35cd610a4ae5f3bb6919aa16da17c8df96d07/research/memory-layout/sim/model.py#L685) directly. This is a reasonable
simulation convenience when admitted direct addresses never change. If a new
compaction step merely changes that Python address, every subsequent logical
access automatically finds the new location. No directory read or repair of
incoming pointers has been charged. The trace has no concrete roots, pointer
fields, alias edges, stack-held loans or relocation handles with which to
demonstrate an alternative.

A credible moving candidate must choose one of two contracts. Direct links
require explicit known pointer fields/roots and all relocation repair reads and
writes. Stable logical IDs require a paid address directory and the necessary
lookup on each movable access; caching needs an explicit validity boundary and
paid storage where persistent. A hybrid may pin some types, but must state which
ones and keep their old space live.

It must additionally charge, in the execution that performs them:

- Victim discovery and enumeration of live occupants, rather than a free
  traversal of `objects.values()` or knowledge of future deaths/co-accesses.
- Source reads, destination writes, initialized headers, allocator/summary
  updates, old-space release and repairs to every affected reference.
- Old/new simultaneous capacity, live-neighbour pinning, bounded temporary
  storage and progress state; Wasm memory cannot shrink when old space empties.
- Mutation/free coordination during incremental movement and any quiescence,
  restart or upgrade obligations the candidate claims to support.

The same execution's global A/D union must include maintenance and useful work;
a separately scheduled maintenance callback starts fresh sets. Amortize the
complete maintenance sequence over later benefits. Do not exclude maintenance
as setup, clear seen bits within a call, or combine the best pre/post layout
without paying transition work. The IC audit covers execution and scheduling
implications separately.

Small falsifiers: a shared object referenced by two collections; a pointer
remaining in a ready queue across a maintenance turn; a pinned delayed-response
buffer; and a workload phase change immediately after compaction. Verify actual
read values and the charged repair accesses. Current trace/state equality is
insufficient for these tests.

## 5. Representation and growth limits remain hypotheses, not hidden bugs

**Classification: declared scope plus missing discrimination tests. Severity:
medium before production selection; ranking direction depends on workload.**

The compact summary row has an explicit byte layout and paid mirrored mask/link
updates. Other 16/24/64-byte records have assumed sizes but no encoded field
layout. No impossibility was found: bounded indices and compact tags can fit
plausible representations. Do not call Python `deque`/list navigation a free
oracle solely because Python implements it. Existing local headers/descriptors,
group heads and explicitly touched neighbours can provide the corresponding
physical information. In contrast, future relocation needs new information the
current contract does not provide.

Before implementation, make complete field layouts and integer bounds explicit,
including group keys, head/tail fields, segment identity and stale-handle facts.
Sweep wider required headers rather than assuming the current 16-byte header
also contains omitted Store authority/reference state. The trace also lacks
required payload alignment: first payloads are typically 16 modulo 64, so the
contract cannot express a 64-byte alignment requirement and the default format
does not provide it. This does not invalidate the modeled 8/16-byte-aligned records; add an alignment field and
awkward-header cases if over-aligned types are in scope.

Fixed group/capacity/summary/descriptor limits and failure on exhaustion are
already declared. The current tables are never deleted or grown; above-small
strides round to eight bytes rather than a bounded set of small classes, so
many historical large sizes can consume group rows even after their objects
die. A sustained tiny-live-set/varied-size churn trace should test that boundary.
A scalable candidate must pay for its explicit bounded fallback or incremental
growth mechanism. Do not model table rebuilding, clearing old reused storage
or preserving its contents through Python containers for free. Fresh Wasm
growth is zero-filled; reservation alone is correctly not charged as a write
to every byte.

`high_water_bytes` is an address span and `reserved_capacity_bytes` is managed
capacity, not rounded `memory.grow` capacity. Derive the latter from each
canister's absolute end address if actual Wasm backing is compared. This is
especially relevant to a compact sequence of small segments with an unaligned
last end; it does not alter the range-derived A/D scores.

## Checks that did not produce a finding

The current absolute range arithmetic, write-implies-access rule, write-before-
read behavior, per-execution reset, independent canister spaces, setup occupancy,
shared metadata/payload union and lack of eager padding initialization remain
sound under the stated model. Compact scans and selected-header accesses are
charged; backing/summary mask writes and intrusive neighbours are paid. The
`ever_used_headers` history set can cause an unnecessary header read after whole-
segment reassignment, but that header is written in the same operation, so this
does not change A64/D64. Reusing a group-control address within an operation
does not imply an uncharged cross-execution cache.

Reproduction: `python3 research/memory-layout/audit-physical/probe.py` against
the frozen source. The fault-injection portion is expected to fail once the
temporal validator is corrected; retain its pre-fix receipt as evidence of the
found gap. No Cargo, PocketIC, production edit or commit was performed.
