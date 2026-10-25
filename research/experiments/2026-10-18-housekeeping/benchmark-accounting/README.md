# Complete endpoint accounting for the encoded collection catalog

The broad `bench/run.sh` command now measures the original synchronous generated
endpoint through return. The shared four-way observer wraps `api_measure` and
the existing population endpoint, records sums/counts in globals, and preserves
original function bodies, imports and memory layout. Body/inner counters remain
profiling intervals. Whole columns use arithmetic means; per-unit figures use
the declared work count. Cycle debits remain separate, without no-op subtraction.
This changes measurement coverage, not a collection algorithm.

One real no-op precedes each measured sequence. Multi-message population and API
cases obtain per-step memory snapshots in a separate diagnostic replay, then
restore identical state/preparation and execute uninterrupted measured updates.
Outputs and final memory must agree. Diagnostic body/inner counters are retained
separately; they are never substituted for the actual measured sequence. Single
message cases do not need that extra replay. The first 100-record trial also
runs every case against the unmodified artifact, checking body/inner counters,
outputs and committed memory against its observed counterpart.

Frozen source: `c805377` (including target tooling and the parent-provided SDK
documentation/module-order patch). PocketIC 16.0.0 and the pinned compiler/server
hashes appear in each raw receipt. The [qualification record](qualification.json)
checks every aggregate observer interval and immutable input manifest.

| Actual qualification | Cases | Measured updates | Original/observed case checks | Diagnostic replay cases |
|---|---:|---:|---:|---:|
| [13 families, both placements, 100 records, wasm64](../../../archive/benchmarks/reports/bench-2026-10-18-150700.md) | 1,024 | 1,026 | 1,024 | 2 |
| [Map, both placements, 100,000 records, wasm64](../../../archive/benchmarks/reports/bench-2026-10-18-151303.md) | 184 | 1,350 | 0 | 10 |
| [Map, both placements, 100 records, wasm32](../../../archive/benchmarks/reports/bench-2026-10-18-151351.md) | 184 | 184 | 184 | 0 |

The [independent IC/accounting audit](ic-review.md) recomputed all instruction and
memory summaries. Size100 original/observed equality is recorded through frozen
runner assertions and identity flags; duplicate original output records are not
archived. The 100k cases explicitly mark that smoke as absent.

All 1,392 cases passed their existing exact oracles, coverage/publication gates,
observer-count checks and input guards. The large run includes 196-message
population and 98-message clear/copy/filter cases. Its 1,176 diagnostic replay
updates are excluded from the 1,350 measured updates. No replay body-counter
differences occurred in this campaign. One trial qualifies the plumbing; it does
not establish repeatability or coverage of different input distributions.

Actual module width now supplies runner target/limit metadata, and selected-target
mismatches fail before samples. A real wasm32 artifact presented as wasm64 was
[rejected before any measurement](../../../archive/benchmarks/results/2026-10-18-151500-target-mismatch/execution.json);
its driver/server were reaped and input hashes stayed unchanged. Both target
helper tests passed. Other host gates passed: 21 reporter, 27 merger, 21 launcher,
14 planner and four native reuse tests. The original broad build attempt at
15:06:17 lacked sparse-checkout workspace manifests and stopped before compilation;
its failed build receipt is retained separately, never published as a measurement.

The [native mean check](native-mean.json) verifies that all 32 calls, including
call 1, contribute to the primary consecutive-call mean. The [overwrite checks](overwrite-guards.json)
prove all three report publishers reject an existing output before changing
archived evidence. Historical dated reports remain untouched. Four-way and native
host drivers compile with actual-width metadata. A focused retained32 four-way
control additionally passed 17 ordinary points, 128 consecutive updates, 96 raw
diagnostic gets and three upgrade transitions on fresh V1/V2 artifacts; see
[frozen results](fourway32/results.json.gz), [artifact profiles](fourway32/artifacts.json)
and the [reproduction script](fourway32/run.sh). The full native/five-control
lifecycle campaigns were not rerun. Native retained Map/HashMap/Vec remain a separate
body/hot/cycle harness, not new entries in the encoded 13-family catalog.

Reproduce from the frozen revision with:

```sh
BENCH_SIZES=100 BENCH_TRIALS=1 BENCH_JOBS=8 bash bench/run.sh
BENCH_KINDS=map BENCH_SIZES=100000 BENCH_TRIALS=1 BENCH_JOBS=2 bash bench/run.sh
CDK_RSX_WASM_TARGET=wasm32-unknown-unknown BENCH_KINDS=map BENCH_SIZES=100 BENCH_TRIALS=1 BENCH_JOBS=2 bash bench/run.sh
```

The default full matrix remains available. These focused qualifications do not
claim that all 9,216 default samples were rerun. Raw compressed records, tables,
compiler/source manifests and artifact hashes are committed; generated Wasm and
build caches are excluded. Historical report links to generated Wasms therefore
require rebuilding those artifacts; their hashes and preservation proofs remain
in the committed receipts. Raw records, CSV tables and report links are retained.

The frozen packets’ `samples.csv` contains body/inner components only; use their
raw JSON and `summary.csv` for complete endpoint and cycle totals. Actual targets
are proven in raw artifact metadata. A subsequent host-only reporter correction
adds those per-trial CSV fields and a visible target column for future reports.
