# Atomic consuming Map research: rejected performance policies

Both consuming policies remain research only. Their data/ownership/rollback
controls pass, but later ordinary operations regress. Neither policy belongs in
the accepted SDK. The [IC constraints](ic-constraints.md) apply to all runs.

The baseline is `1eadee26811bbee62521ae24abee52154adda695`. Original consuming
source P0 is `6c8f9990839637badef9fdd8a98ada9b6f39571e`, SDK inventory
`1a5bcbac0016e7e64b83063dcc0d90e383d23c45157ed2de82f47edd86918340`.
Payload-only release P1 is `2c0564e706ca54f64747df37eb055b2535a5506c`, inventory
`11bbd6e2648a82d6153a415f45c529dc8887677a3c4b59ed97b12dd93cbee41a`.
Complete rejected runtime patches are archived under
[evidence/source-patches](evidence/source-patches). Build manifests pin actual
checkout, full SDK/fixture inputs, fresh recompilation, Candid/export checks and
Wasm hashes. V1 is the same fresh baseline artifact in both policies, with
[explicit lineage](evidence/consuming-v1-lineage.json).

## Contract and controls

The research fixture uses a flat typed actor root. Its changed Map has one
direct source-root occurrence and one inbound reference; keys/old/new values
contain no resource references. The declaration reads old values before any
consumption, schedules one pure entry mapper, and retains the resulting root
across the atomic execution. A separate unchanged Map is adopted with two saved
aliases. Target adoption of the consumed source and a second source alias are
rejected before leaf release. This does not qualify nested opaque ancestors,
dynamic child construction, general replayable callbacks or staged migration.

P0 releases Index and Payload members after each completed leaf and trims the
source groups. P1 releases/trims Payload only; all old Index members survive
until ordinary post-cutover disposal. Both build the target through ordinary
Map puts. No observer is instantiated in performance artifacts.

Actual PocketIC16 [small controls](consuming-candidate-controls-results.json)
and [128 MiB controls](consuming-candidate-controls-large-results.json) trap
after the first, middle and last consumed leaf in both placements. At 49,152
changed entries those hooks report 16, 24,576 and 49,152 completed entries.
Each failed upgrade restores callable V1, executable hash, source and adopted
bytes/identities, all thirteen Store/memory counters and both backing extents.
The two alias/adoption rejection cases preserve the same controls. Cycles are
charged; no raw backing-image hash or rollback of all management state is claimed.
The controls also perform a fresh 100-entry successful conversion with the
saved root-read proof and unchanged adopted alias count. Large successful
conversion and every transformed byte are checked separately by the P0 payload
performance cohort below.

## Uninstrumented costs

The [P0 comparison](comparison-consuming-candidate-repeat3.json) covers
100/4,096/49,152 changed entries, both placements, ten later operations and three
snapshot-restored repeats. Eighteen of sixty operation rows increase, 33 decrease
and nine equal; all repeated instruction values are exact. The startup prefix
is 4.29–9.34% lower, but stable 49,152 maximum insert and split each cost +484,178
instructions (+21.28%/+18.54%), remove costs +160,009 (+4.55%), and retained 100
maximum insert costs +84,055 (+6.453%). These measured costs were not normalized.

The [P1 targeted comparison](comparison-consuming-p1-worst-repeat3.json) repeats
retained 100 and stable 49,152. Nine of twenty rows increase, nine decrease and
two equal. Stable maximum insert/split residuals fall to +4,055 and remove to +9,
but retained maximum insert remains +84,055; stable sixteen-gap fill costs
+64,745 (+0.788%) and checked scan +80,000 (+0.186%). P1 is also rejected.

Both policies retain the same group-reserved bytes as baseline after conversion
and each later operation, while final allocations have two fewer blocks and
512 fewer bytes. Thus the rejected ordinary costs cannot be described as the
previous experiment's undersized payload slab. Separate native physical traces
identify additional persistent 64 KiB regions for selected operations; exact
80k/160k metering-sized deltas are compatible with the pinned replica rules, but
do not measure Rust heap/stack touches or prove a complete attribution.

Startup counters begin at post-upgrade entry and end at bind after conversion,
activation and cleanup. They exclude compilation, pre-upgrade and the remaining
lifecycle tail. Raw complete charged-install cycles are retained separately.
Rate limiting alone is disabled for these repeated trials; production
instruction/page limits remain. These are repeated restored states, not three
independent source populations.

## Separate allocated/reserved high-water and reuse probe

The [instrumented comparison](comparison-research-peaks.json) uses a separate
fixture/package and research-only SDK snapshots. [Instrumenter](instrument-sdk.py),
[new module](instrumentation/research.rs), base/modified inventories and exact
patch hashes are archived under [evidence/instrumentation](evidence/instrumentation).
The instrumented build manifests name those snapshot origins explicitly.
P1's instrumentation snapshot was prepared but not built or measured.

The hook observes every successful shared header-counter write from before
upgrade work through post-cleanup bind, including intermediate allocate-before-
free states. At 128 MiB logical payload (96 MiB changed and 32 MiB adopted), both
placements start at 541,098,240 allocated bytes. Peak allocated bytes fall from
947,037,440 to 541,493,504, and peak group-reserved bytes from 947,112,960 to
541,542,400. Uninstrumented P0 post-conversion payload backing extent falls from
955,990,528 to 549,995,008 retained, and 956,039,168 to 550,043,648 stable. Backing
extent, allocated bytes and group reservations are distinct measures.

P0 frees 6,190 source allocations and observes 3,358 distinct original allocation
start offsets reused by target allocations with fresh incarnations. The sum of
minimum old/new extents at those starts is a lower bound: 335,603,712 bytes
retained and 323,668,992 stable. Sixteen exact examples are retained per large
row. This intentionally misses coalesced/subdivided reuse without a matching
start and is not a count of all reused bytes.

These probes allocate their own Rust bookkeeping. Their instruction/cycle
numbers are excluded from performance decisions. The counters measure Store
allocated/reserved high-water, not Rust heap, replica resident memory or a
production IC page-touch boundary. Allocation savings do not waive the rejected
ordinary-operation gate. No P2 or 256 MiB consuming candidate is qualified.
