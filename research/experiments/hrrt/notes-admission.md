# Heap admission profiling

> Historical Candid-phase port/profiling notes. Current Wire contracts, selected
> features and qualified heavy results are in [notes-icwire.md](notes-icwire.md).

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
The next experiment promotes only canonical published byte buffers to System
outside the codec pool, including any copy/allocation/drop cost in measurement.
No pool reset or larger pool is used.
