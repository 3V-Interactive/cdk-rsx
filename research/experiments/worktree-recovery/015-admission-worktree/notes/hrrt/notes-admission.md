# Heap admission profiling

Isolated `experiment/hrrt-admission`, based on frozen HRRT `cbd5bc27`; main HRRT
and Chat files stay untouched. All artifacts and measurements are outside this
checkout in `/srv/shared/code/icrustmem/rrt/tmp/hrrt/`.

`admission-profile` keeps the original `start` body and synchronous SDK export
sequence. Counter0 boundaries cover executor-prefix, argument copy, decode plus
argument-buffer drop, body plus requested inline work, reply plus result drop,
and executor teardown. The unchanged reviewed outer observer covers the entire
returning export, including the final diagnostic counter update. Counters retain
totals only; they never reset allocation regions or discard workflow work.

Control probe2 uses fresh IC instances at each population, four canisters, real
completed Local graphs before probes and 16 fixed-width Local admissions per
canister. It checks Open+Audit effects, admission/success counts and all drained
tails. Probe1 remains a failed harness expectation: it incorrectly expected a
Close action from Local. The graph actually performs Open and Audit; probe2
corrects the expectation without changing code or workloads.

| Prior Local executions per canister | Whole start mean | Decode/drop mean | Argument copy mean | Body/inline mean |
|---|---:|---:|---:|---:|
|0|2.379M|0.389M|0.152M|1.264M|
|128|3.887M|1.471M|0.304M|1.541M|
|512|5.832M|2.682M|0.309M|2.268M|

Copy plus decode account for about 71% of the 0-to-512 increase; body work accounts
for most of the rest. Reply/drop is about 0.09M per call, post-body executor work
is 889 instructions and the outer observer residual is about 282 per start.
Independent IC source/boundary review passed: the last phase includes queued
future polling and context/task destruction as well as teardown. Counter0 includes
IC first-access/dirty tracking charges and normal Wasm/API work. These are growth
shares within this diagnostic artifact, not unprofiled absolute cost shares or
proof of a particular address boundary. Evidence:
`admission-profile-control{,-outer}` and `admission-control-probe2/result.json`.
The unchanged independent receipt is archived as
`admission-phase-independent-review.json` (SHA256 `0c6da40f12523fc9b89221596bd860df71017f353b297581126ccd16a7a7d1eb`).
Probe counters stop before the final drain; eventual exact graph work is checked,
but the measured phase table attributes admission entries rather than the whole
graph pipeline.

The first ordinary System-backed 32 KiB pool (`858583a4`) uses the reviewed pure
segregated Arena algorithm with a smaller capacity. It has normal free/realloc,
origin routing, System fallback and nested selection; scopes never reset storage.
Fourteen native tests plus ten SDK doctests passed, including independent arena
metadata audit, fragmentation, alignment, realloc failure and escaping ownership.
The same grow-population probe passes exact work but gives mixed performance:
whole means 2.597/4.250/5.468M at 0/128/512 prior graphs. Copy falls to 1.9k, while
body work grows to 1.602/2.123/3.317M. This is not a selected performance candidate.
Evidence: `admission-profile-codec32{,-outer}`, `admission-codec32-probe2`.
The failed codec32 probe1 was packaging only: its generated actor omitted the
observer query. The Wasm was unchanged; bindings were regenerated from the
observer receipt before probe2.

The next candidate (`00c9e40b`) aligns the ordinary 32 KiB backing to 64 KiB and adds
optional compact pool counters. It reserves no fixed address and does not alter
startup. Alignment is a placement experiment on the pinned IC, not an IC ABI.
Means 2.620/4.270/5.441M are again mixed; no full workload selected. Before 128 prior
Local graphs, a canister retains 256 pool allocations requesting 26,226 bytes, with
3,389 fallbacks; after 512, 196 allocations request 21,115 bytes with 15,677 fallbacks.
Headers, class rounding and fragmentation consume the rest. Live allocations
include interned metadata and owned outputs; the counters do not classify types.
Source review finds canonical block Vec outputs retained directly in history.
Evidence: `admission-profile-codec32-aligned-diagnostic{,-outer}` and
`admission-codec32-aligned-probe1`.

Actual IC lifetime qualification passes on the aligned diagnostic artifact:
decoded owned Vec survives later calls and a real self-call await; filling the
pool gives 25 pooled/15 System blocks; realloc migrates to System preserving
bytes; a 100k decoded buffer falls back; nested scopes restore selection; an
intentional trap restores allocator counters/held bytes and subsequent ordinary
allocations prove selection rollback. Raw: `codec32-aligned-qualification1`.
The publication experiment (`070c67b0`) moves only pool-origin canonical byte
buffers to System before retaining history; existing System outputs move without
a copy. Scope selection and output byte copies preserve normal owned lifetimes.
The same probe has zero fallbacks at every population, with 190 live allocations
requesting 10,711 bytes after drain. Decode/drop stays at 305k per admission,
showing that retained outputs caused the pool exhaustion. Whole start still grows
2.577/4.157/5.088M because body/inline work grows 1.515/3.095/4.026M. This does not
resolve all ordinary heap locality costs or establish an O(population) scan.
The repeat actual IC lifetime/rollback qualification passes, including explicit
promoted-buffer origin and byte-content checks. SDK 14 + Rechain 16 native tests
and 11 doctests pass. No pool reset or larger pool is used.

The normal feature-only publication build retains byte-identical original Candid;
all 276 source records match committed Git blobs and remain unchanged after runs.
Complete-call measurement includes output copies, normal frees/reallocations,
System fallback and executor work. The original harness excludes installation
from its workload window for both candidates: lazy pool allocation first happens
in installation argument handling. Its 32 KiB allocation plus alignment slack is
an upfront cost, reflected by initial logical Wasm memory increasing 64 KiB per
canister (1,376,256 to 1,441,792). There is no retained/fixed arena or startup
reservation. Logical allocated memory is not a live-byte or resident-memory metric.

| Matched workload | Previous heap | Codec pool + published output | Change |
|---|---:|---:|---:|
| Short complete-entry instructions |22,525,222,444|21,695,580,240|−3.68%|
| Short ordinary charged cycles |67,887,996,611|66,178,044,742|−2.52%|
| Short rounds / batches |19 / 372|18 / 375| |
| Short p95 completion latency |8,400 ms|7,800 ms| |
| Full8 complete-entry instructions |364,588,405,984|314,069,012,312|−13.86%|
| Full8 ordinary charged cycles |908,448,750,974|807,919,309,677|−11.07%|
| Full8 rounds / batches |75 / 992|67 / 1,011| |
| Full8 p95 completion latency |27,000 ms|24,000 ms| |

Both normal and observer runs have identical scheduling and latency, exact original
work and zero failures, traps, cleanup callbacks or remaining tails. Full8 verifies
18,000 roots + 1,200 children, 594,000 steps, 180,000 endpoint messages, 27,600
dispatches, 360,000 wire items and 512 canonical blocks. The unchanged original
observer includes all returning update/timer/callback entry work; trapped attempts
and replica-only accounting are excluded. This experiment does not claim a Chat
improvement, unprofiled phase shares, or resolution of all population costs.
Full start mean still rises 1.656M to 6.582M; full pipeline cost is 1.448 times
short cost scaled by ten, versus 1.619 previously. Registered-driver queues,
own-execution inline ready work and bounded cleanup show no identified linear
population scan in the read-only Local source audit; tree path depth, storage
locations and allocation costs remain possible sources.

Artifacts: `fourcans-codec32-published{,-outer}`. Raw result directories:
`fourcans-codec32-published-{short,full8}-{ordinary,observer}`. Exact audit receipts:
`codec32-published-source-audit.json`,
`fourcans-codec32-published-{short,full8}-comparison.json` and
`fourcans-codec32-published-population-attribution.json`. Diagnostic evidence:
`admission-codec32-published-probe1` and `codec32-published-qualification1`.
