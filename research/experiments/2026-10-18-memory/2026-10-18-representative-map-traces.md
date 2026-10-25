# Representative Map calls measured through the generated endpoint

The 100,000-entry comparison now samples many keys instead of relying on a few
favorable paths. This changes measurement coverage, not the SDK or collections.
Each cell below averages **3,072 separate normal update calls**: 1,024 calls for
each of three seeded traces, with identical ordered inputs across five controls.

| Operation | RSX retained, wasm64 | RSX stable, wasm64 | RSX heap, wasm64 | Upstream stable, wasm32 | Upstream heap, wasm32 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Existing-key lookup | 1,159,154 | 944,334 | 7,612,554 | 1,201,829 | 4,649,962 |
| Missing-key lookup | 1,166,440 | 943,555 | 7,613,059 | 1,209,586 | 4,653,950 |
| Same-value replacement | 1,432,653 | 1,411,804 | 7,617,101 | 1,303,859 | 4,681,373 |
| New-key insertion | 1,445,153 | 1,449,815 | 7,696,777 | 1,502,236 | 6,233,967 |

Values are metered instructions through the complete generated endpoint,
including decoding, response encoding, reply and teardown. The appended observer
adds a small counter/call cost; its bookkeeping block can be prepaid by IC
metering. Scheduler-only round accounting is outside this counter. Cycles remain
a separate metric. The shared endpoint accepts `Request { kind, operation, keys,
repeat }`, including a vector, so these are not universal scalar `get(u64)` costs.
In particular, the heap-control totals do not establish a similarly large
collection-algorithm disadvantage: their runtime and transport work is included.
The [dated report](../../archive/benchmarks/reports/bench-2026-10-18-142318-whole-instructions.md) separates body
profiles, batching, point diagnostics and complete endpoint totals.

## Coverage and protocol

All maps start with the same 100,000 even keys, inserted in a fixed shuffled
history through earlier committed updates. Trace seeds are
`243f6a8885a308d3`, `13198a2e03707344` and `a4093822299f31d0`.
Each seed permutes ranks deterministically. Hits and replacements use existing
even keys; misses and insertions use absent odd keys. Each measured trace here
contains 1,024 distinct keys. Insertion adds interior gaps, with at most one key
above the original maximum, and ends with 101,024 entries. Splits and growth
belong to that measured cost. Replacement deliberately writes the same existing
value; it does not measure changed-value business updates.

Before each trace, the runner restores the populated snapshot, reads observer
totals, and executes one separate no-op. The 1,024 measured updates then run
without queries, status calls, snapshots or intervening warmups. Totals are read
afterward. The primary mean is the exact observer sum divided by its checked
call count; no state-dependent no-op is subtracted. Whole-endpoint median, p95
and maximum are unavailable because the observer has no per-call memory log.
Reported body percentiles are explicitly narrower profiling measurements.

Three seeds improve input coverage; they do not cover all population histories
or workload distributions. The actual campaign qualified the 100,000-entry
cohort. Native trace tests also cover 100 and 10,000 entries. The default command
supports all three sizes; at size 100, insertion intentionally uses 100 distinct
keys per seed and ends at 200 entries. Reads and replacements cycle shuffled
permutations when there are fewer than 1,024 keys.

## Qualification and provenance

All **61,440 representative calls** passed exact returned-value/outcome checks.
After every trace, the runner checked every original row, every selected key and
the final cardinality. The independent IC reviewer regenerated the inputs and
ordered key digests, recomputed all means, and verified observer counts, memory
checks and source/artifact identities. See the [peer review](../2026-10-18-representative-traces/ic-review.md).

The frozen source is `7cc1582`, following implementation commit `c932736`.
The runner reused qualified guest artifacts only after matching all 280 RSX and
eight upstream compiled-input hashes. It built new host tooling, not new guest
binaries. All 311 recorded source inputs matched before build, after build and
after execution. Four instrumented binaries serve five controls; upstream heap
and stable use one binary. The existing 1,215 point/batch/population outcome and
body/hot/warmup records remained identical to the uninstrumented run. The new
seeded workloads run only in the observer phase; no duplicate uninstrumented
trace is claimed.

An initial completed campaign exposed a reporter assertion that mistook the
empty warmup-timing interval for zero instructions. Fix `7cc1582` recognizes the
counter/branch interval without calling it warmup reads. The entire campaign was
rerun with strict source guards; the [failure receipt](../2026-10-18-representative-traces/report-correction.json)
and compressed earlier measurements remain preserved.

The [final audit](../2026-10-18-representative-traces/2026-10-18-142220/whole-instructions-2026-10-18-142318/audit.json),
[derived summary](../2026-10-18-representative-traces/2026-10-18-142220/whole-instructions-2026-10-18-142318/summary.json)
and [compressed raw samples](../2026-10-18-representative-traces/2026-10-18-142220/whole-instructions-2026-10-18-142318/results.json.gz)
contain exact counts, per-seed means, key digests, memory and separate cycles.
The normal command now runs both phases automatically:

```sh
BENCH_SIZES=100000 BENCH_TRIALS=1 BENCH_JOBS=5 bash bench/four-way/run.sh
```

`BENCH_TRIALS` controls the older point diagnostics; the representative traces
always use the three distinct seeds above. Follow [measurement.md](../../archive/benchmarks/measurement.md)
when interpreting or extending this comparison.
