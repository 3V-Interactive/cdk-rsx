# Minima collection benchmark

## Supplementary operations

[`operations.mjs`](operations.mjs) covers 37 batch and construction rows:

```sh
node benches/minima/operations.mjs --artifact /absolute/operations-artifacts \
  --pocket-ic /absolute/pocket-ic --out /absolute/new-operation-results
```

SlotArena grouped gets and prefix-range endpoints use repeated, neighboring and
distant requests against the same retained values and weights. The candidate
pays for its required preparation and sorting; the old-source fixture uses
existing scalar calls for equivalent requests and business results.

Temporary rows include input generation, construction, the named operation,
verification and Drop. They cover FixedVec slice append/set, Bloom construction
across its chunk boundary, sparse fresh HLL P8/P12 merge, Count-Min sparse merge,
Cuckoo high occupancy/Full and FrozenHashMap/Set/SortedMap builds. Frozen builds
prepare identical rotated unique inputs, verify every member/value, and report
actual reserved blocks rather than forcing implementations to reserve equal
space. Every temporary owner must retire before return.

The default is one warmup followed by 32 fresh calls per row. `--samples N`
accepts 1..32 for a labeled smaller screen; `--rows label,label` selects exact
rows. Independent hashes, a Count-Min matrix, HLL occupancy and a 64-bucket
Cuckoo search model check saved business replies. Complete endpoint traces
include preparation, verification and cleanup; body Counter0 is diagnostic and
there is no subtraction. Same-input unprofiled/profiled companions retain both
replies. Default profiles cover neighboring Slot/prefix reads, Vec slice
append/set, Bloom construction and P8 merge at 32 inputs. Other primary rows
retain complete timing, work and memory checks; results explicitly identify
their lack of default stack/API attribution. The 640-attempt Cuckoo timing row
exercises bounded unsuccessful searches and checks every admitted key. These
calls do not qualify KEEP or rollback.

Run `node benches/minima/operations.mjs --self-test` without artifacts or a server.
Use the same runner and arguments for both artifact versions. The
[all-collection study](../../research/experiments/2026-10-22-minima-all-collections/README.md)
and [dated report](../../research/benchmarks/minima/optimization-2026-10-22.md)
record controls, per-operation comparisons and separate lifecycle qualification.

## Core fixture

Build prepared normal and `reject-contract` artifacts with the pinned canonical
builder, then run against the qualified PocketIC binary:

```sh
node benches/minima/run.mjs --artifact /absolute/normal-artifacts \
  --reject-artifact /absolute/rejected-artifacts \
  --pocket-ic /absolute/pocket-ic --out /absolute/new-results
```

An artifact directory must contain one canonical manifest. An explicit prepared
pair also works: `--wasm app.wasm --iface app.wire.json`, with its adjacent manifest
or `--manifest`. The runner verifies canonical source/output receipts and the
typed Wire API before installation. Output must be a fresh directory. The runner
owns its server and instance and shuts them down on success or failure.

Population uses 100 committed calls of 1,000 entries, followed by `freeze`, with
tracing off. Every measurement row has one warmup followed by 32 fresh update
calls with the same varied starts across collections. Count 1 isolates a lookup;
count 32 performs repeated, neighboring or distant scalar work inside one call.
Missing keys apply only to map/membership pairs. Grouped rows apply to FixedVec
and BitmapSet, including guest sorting. Prefix sums are standalone ranges
`[index,min(index+4096,100000))` over `index % 17 + 1`.
FrozenHashSet has exact membership/missing rows alongside BitmapSet and HylixSet;
it uses the map's even keys and odd missing keys.

Scan rows request 32/1,024/4,096 records from FixedVec, FrozenSortedMap, Hylix
Map/Vec and NyxusMap, stopping at the population boundary. HylixVec uses its scalar
get loop. After all read rows, 32 fresh single-value mutations per supported kind
are measured on the same varied indices. The separate warmup index is not in
that series. Stored results are checked and originals restored outside captures.

Bloom rows compare exact-only, scalar-filtered and guest-grouped filtered lookup
at requested 0/50/90/99% misses, with counts 1 and 100. The report gives realized
misses, exact lookups and false positives. Count 100 realizes each requested rate
exactly. All filter hashing/preparation/sorting remains inside guest Counter0.

HLL P12/14/16 rows cover duplicate observations and matched new observations at
counts 1/1,000, scalar and batch, plus estimate calls. Each new row resets to the
same 100k baseline, warms one duplicate, then observes the same 32 disjoint batches
for its precision/count. Reset and final estimates stay outside captures. Scalar
increase events and batch distinct-register increases are reported separately;
final estimate summaries must match between modes. Accuracy uses known
cardinality and a conservative observed 10% bound, not a nominal-error guarantee.

The independent u64 model checks exact lookup, scan and replacement results.
HLL duplicate changes must be zero; new change counts are bounded and reported.
Reports retain
complete endpoint instructions (mean/min/max), separate body Counter0, observed
heap-page fees and aligned heap tracking regions. No no-op subtraction is used;
the no-op has its own row. Separate bounded profiles preserve charge ledgers and
stable-read rules, with adjacent same-input unprofiled companions. Diagnostic
profiles use at most 32 items, including 32-record scans and HLL batches; ordinary
timing rows retain their larger counts. Incomplete profiles fail and preserve
their capture. Observed heap
regions do not identify stable source pages. Inspection, reserved-block layout
queries and population stay outside measurement windows. Host window times
include transport and oracle work and are diagnostic.

Lifecycle checks sample every collection, exercise slot generation reuse,
same-Wasm KEEP and persisted slot-generation reuse, rejected-contract upgrade
rollback, trapped replacement rollback, committed replacement through KEEP,
restoration of original values, and new HLL observations/idempotency through
KEEP. Without `--reject-artifact`, that rejection check is explicitly `NOT_RUN`.
Allocation/deletion performance is outside `run.mjs`; seeding, reset and slot
reuse there are setup or correctness operations.

Run `node --check benches/minima/run.mjs` and
`node benches/minima/run.mjs --self-test` for host syntax and oracle checks without
starting a server. Raw traces, partial completed rows, artifact/host receipts and
failures remain in the selected results directory.

## Separate sketch owner

```sh
node benches/minima/sketches.mjs --artifact /absolute/normal-artifacts \
  --reject-artifact /absolute/rejected-artifacts \
  --pocket-ic /absolute/pocket-ic --out /absolute/new-sketch-results
```

This runner seeds only the new sketch owner in 100 committed batches, then
freezes its filters. Original table owners remain unpopulated. Lookup rows cover
Count-Min, counting Bloom, Cuckoo, binary fuse, two Bloom memory budgets and the
exact set with identical 1/100-key request series and realized 0/50/99% misses.
Supported scalar/grouped filters run both alone and with exact-set followups.
Every known member is checked individually in the guest; false positives are
allowed and reported empirically, without claiming equal accuracy or space.

An independent JavaScript XXH64 eight-byte implementation and complete 4×2048
counter matrix validate Count-Min estimates, including collisions. Counts are
approximate frequencies, not exact membership. Add rows compare scalar,
default, sparse and dense paths from the same reset baseline, including explicit sparse/dense crossover cases; merge adds the
same immutable source 32 times and is checked against the independent matrix.

Counting/Cuckoo insert and delete rows use 1/32-item batches and exact admitted
ID intervals. Setup, raw readback of every newly admitted member, and cleanup
are outside captures. Deletion never relies on a positive filter response and
does not assert absence afterward. KEEP, rejected-contract rollback, trapped
mutations, committed changes and baseline restoration are exercised separately.
Stable snapshots exclude timing counters. Balanced mutations must restore
fixed-input membership and false-positive answers, even if Cuckoo placement changes. Legitimate Count-Min overflow and
Cuckoo Full cases run through the guest's edge fixture.

Each row has 32 fresh update calls. Separate profiles use at most eight keys,
retain full completeness checks, and require zero instruction delta against a
same-input unprofiled companion. Reports separate endpoint instructions, body
Counter0, heap fees/regions, exact probes, false positives and reserved capacity.
Native fixtures qualify complete matrices and hash/collision cases; this IC
runner checks sampled estimates, actual updates, rollback and KEEP. Use
`node benches/minima/sketches.mjs --self-test` for the host oracle without a server.
