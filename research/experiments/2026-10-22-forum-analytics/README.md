# Forum analytics application and measurement qualification

The accepted result is the [dated baseline](../../benchmarks/forum/analytics-2026-10-22.md)
for the tracked [application and harness](../../../bench/forum-analytics/README.md).
The canonical builder captured all application files, including host scripts and
README, before and after each build. The final prepared Wasm is
`b2116a1eb24d666f636d920102ddca7cb6674696b713c08240e6aa8993a35045`.
It passes 36 native tests and both actual small/full PocketIC suites. This is
an application feature baseline, with no SDK or RRT optimization claim.

The exact forum starts from the dense-vector, exact inline-four-like with
unlimited overflow, borrowed-audit application selected at `561f3213` in the
[earlier application study](../../benchmarks/forum/benchmark-apps-2026-10-22.md).
Telemetry and discovery add thirteen real Minima families while exact business
membership, counts and maintenance remain available. They share one physical
Arena, with separate owner-private retained memories and transient services.
All schemas here are a fresh development V1; no legacy adapter or migration
chain was added.

Qualification exposed the following problems before publication:

| Attempt | Finding and correction |
| --- | --- |
| Native 01 | Archive decoder mutation borrowed `s.decoder` and `s.pending` through overlapping borrows. Snapshot the pending scalar before mutating the decoder. The telemetry test file was still being authored; subsequent native runs included it. |
| Small 01 | Exact host principal bytes had a Node Buffer prototype while Wire decoding returned a plain Uint8Array. Normalize the expected byte carrier without changing its bytes. |
| Small 02 | Nonreplicated queries have disposition `not_applicable`, rather than a committed update disposition. Validate each execution according to its actual query/update category. |
| Small 03 | A warmup category repeated in the measured sequence, so a query-cache hit produced 15 physical executions for 16 calls. Public analytics/category queries now use distinct caller identities, dashboard users are distinct, and exact audit windows differ. Missing physical executions are never treated as zero cost. |
| Small 04 | All 27 ordinary rows and lifecycle checks passed, but a short profile omitted its bounded physical origin dictionary. The cost/page ledger was complete with zero unexplained instructions. Preserve the partial attribution flags while requiring complete reconciled costs and page charges. |
| Large 01 | The 4,096-ID archive request exceeded conservative decoder allocation admission after the full dataset and 21 measured rows had passed. The selected-inventory endpoint's allocation-minus-input-byte budget admitted only about 2,000 u64 elements. Its allowance now supports the advertised 16,384-ID bound. Other endpoints retain their existing allowances. |
| Native 03 | The new full-boundary round trip also found that native serialization charges four traversal visits per value: 16,384 elements plus tuple/vector framing exceed exactly 65,536 visits. Add explicit selected-inventory traversal headroom. Native tests cover the complete 16,384-ID Wire round trip and reject 16,385 selected IDs before any post reads. |

Earlier prepared artifacts, logs, failure receipts, raw partial traces and
shutdown records remain under the ignored
`playground/forum-analytics-20261022` directory. The earlier application artifact
`dc9fd4c78c4bdca1879f516494ecebc56d3aee2d225279e8c9312632a38c15b5`
is not relabeled as the final baseline. Host-only corrections initially retained
that same Wasm hash; the final application admission fix required a new artifact
and fresh full qualification. No failed result was overwritten.

The [portable evidence](../../benchmarks/forum/evidence/analytics-2026-10-22/FILES.json)
contains final raw traces, source bytes, artifact/host/server pins, native output,
accuracy, independent reviews and an offline verifier. It excludes server
executables and Cargo caches. Every final ordinary row has 16 complete physical
samples after a warmup. The separate profiles have partial physical attribution;
query dirty tracking is unavailable; wall timing includes host verification.

The actual KEEP fixture preserves populated exact/analytics/archive state and
continues a Memento index from 256/4,096 imported rows. Rateless sessions are
completed and retired before KEEP. The source contract contains 18 event kinds,
while the actual PIC stream observes 11. Rare OmniSketch conjunctions can return
zero for nonzero exact counts, and the small Count-Min/candidate configuration
is not an exact popularity ranking. These limits are retained in the report.
