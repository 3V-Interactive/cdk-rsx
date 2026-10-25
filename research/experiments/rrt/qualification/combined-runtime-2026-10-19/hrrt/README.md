# Combined HRRT heavy16 qualification

Frozen runtime `5c5ca0b725e6d7a733cecfcb914f40a1fdd11a3f` combines selected
optimized public Candid with unified bounded direct Wire decoding, borrowed HRRT
receive fields and coordinated request admission. The same heap allocator,
codec-locality feature, application graphs, limits and normal publication tail
remain. No region, compact Exchange or scheduler-priority experiment is present.

| Complete heavy16 metric | Merged Candid control | Combined HRRT |
| --- | ---: | ---: |
| Observer instructions | 158,386,064,097 | 149,790,695,594 (−5.42685%) |
| Ordinary cycles | 502,226,541,408 | 484,114,070,808 (−3.60643%) |
| Primary + publication rounds | 53 +0 | 52 +0 |
| Ordinary p50 / p95 / maximum | 4.8 /14.4 /22.8 s | 4.8 /13.8 /23.4 s |
| Physical batches | 2,444 | 2,379 |
| Post-tail logical Wasm bytes, fleet | 239,468,544 | 239,861,760 |

All sixteen canisters start with 23,068,672 logical Wasm bytes in total; stable
memory is zero. Post-tail logical allocation increases 393,216 bytes, distinct
from live payload/RSS. The normal Wasm file is 2,474,828 bytes; management reports
639,096 binary bytes per canister. Maximum latency increases 600ms despite the
lower p95 and one-round earlier complete drain.

| Returning-entry category | Candid control | Combined | Difference |
| --- | ---: | ---: | ---: |
| Public start | 45.763B | 45.753B | −0.010B |
| Reactor receive | 31.920B | 23.673B | −8.247B |
| Timer executor | 48.118B | 47.303B | −0.815B |
| SDK reply/reject | 31.134B | 31.644B | +0.510B |

The incremental saving is mostly receive. Borrowed receive on stock Candid had
saved mostly public start instead. Operation Vecs now copy after codec scope to
System rather than potentially escaping the codec pool; final route/body Rc
owners remain System and avoid intermediate String/Vec owners. Smaller borrowed
metadata also changes the effective allocation-budget allowance. None of these
lifetime/geometry/layout/packing effects is isolated here. Standalone gains must
not be added: stock selected was185.575B, direct Wire184.976B, borrowed-on-direct
158.148B, coordinated-only183.244B and optimized-Candid-only158.386B. Their exact
raw identities and bases are retained in standalone-context.json.

Both candidate arms complete 19,200 workflows/594,000 visits, 202,800 attempts,
180,000 endpoint deliveries, 27,600 blocks and 360,000 frames. All1,024 sampled
canonical-output checks and all16 certified tips1724 pass. Workflow/transport/
permit tails and traps are zero. Returning counts close exactly:2,379 Reactor
receive/SDK callback pairs and875 timer-executor/timer-callback pairs. Ordinary
and observer have identical complete round rows, final state, latency and packing.
Whole Counter0 includes original wrappers, allocation/drop, memory tracking and
small observer overhead; it excludes query calls, uncommitted traps and
replica-only scheduling work. Cycles are measured on ordinary canisters separately.
No Store/full-GC closure or persistence is claimed for heap-only HRRT.

Canonical plain build passed59.22s with fresh native DID equal to merged control,
335 complete prearchived source inputs equal current+Git before/after, and both
checksum/content freshness controls. The observer preserves all original bodies,
imports/data/memory/table definitions and redirects only actual callback slots.
The pinned typed block verifier is host-only after measured work. All workers
are reaped and target leases released. No duplicate build or run was performed.

One selected-main allocator unit test's giant failure allocation was optimized
away in the native release binary. The failed13/14 run and isolated disassembly
are preserved in ../../native-focused-02; root diagnosed this as a test-only
assumption and released IC execution without changing/rebuilding runtime. Focused
Reactor/Takt and borrowed lifetime-doc gates pass in ../../native-focused-03. The
external-driver feature-selection CLI mistake occurred before compilation and is
also preserved. This report does not relabel the allocator test as passing.

Independent source/artifact/full-work/accounting audit PASS:
independent-heavy16-review.json SHA
9d508ed6620d649ed035c10e9277d58145751eff1e57719e2d3af61927d19ca6.

This compact export has no Wasms or source-body archives. source-manifest.json.gz
pins all335 compiler inputs and original outputs; whole-entry-before-after.json.gz
retains raw counters, raw-round-series.json.gz the original round summaries, and
final-work-tail-state.json.gz final business/transport/scheduler state. Raw result,
server, verifier, build and process identities are retained for original files
outside this export. No main runtime merge is performed by this lane.
