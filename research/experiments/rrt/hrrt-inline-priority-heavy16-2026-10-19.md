# HRRT actual-priority inline reconciliation: retain selected control

The isolated scheduler experiment costs 1.18% more instructions and finishes in
the same 54 rounds. Its p95 improves by one 600ms round; median and maximum
latency do not improve. Keep selected HRRT `e32d5e29`; the candidate is not merged.

| Matched sixteen-canister heavy measurement | Selected HRRT | Candidate |
| --- | ---: | ---: |
| Complete-entry instructions, including normal tail | 185,574,923,298 | 187,761,421,965 |
| Ordinary cycles | 554,473,040,958 | 558,624,879,456 |
| Primary rounds / simulated time | 54 / 32.4 s | 54 / 32.4 s |
| Additional publication/maintenance rounds | 0 | 0 |
| Completion p50 / p95 / maximum | 6 / 16.2 / 24 s | 6 / 15.6 / 24 s |
| Physical peer batches | 2,291 | 2,274 |
| Scheduler turns / instruction yields | 508 / 0 | 505 / 0 |

Instructions increase by 2,186,498,667 (+1.17823%); ordinary cycles increase by
4,151,838,498 (+0.74879%). The modest p95 benefit does not resolve the gap to
Motoko's fifty rounds / thirty seconds. Fewer peer batches alone is not a win.
Public-start entries increase from 78.252B to 79.906B instructions; these totals
include changed work placement, codecs, allocation and IC memory tracking, so
they do not isolate the reconciliation overhead.

Both arms complete 18,000 root and 1,200 child workflows, 594,000 visits,
202,800 attempts, 180,000 endpoint deliveries, 27,600 blocks and 360,000 wire
items. All 1,024 canonical block checks pass. All sixteen final published tips
are 1,724, and exposed workflow, transport and callback state is quiescent.
Neither arm traps or rejects admissions. Candidate ordinary and observer arms
have identical placement in every round and identical final per-canister state.

## Hypothesis tested

The selected HRRT inline gate conservatively defers to dirty/due Control-capable
drivers before observing whether they actually have ready Control work. Motoko
first reconciles readiness, then tests actual higher priority. The candidate
calls existing `refresh(at)` only at an existing 32-command checkpoint with an
uncertain/due higher ceiling, outside the scheduler borrow. The existing budget
check remains after reconciliation, and actual Control still preempts. Same-
priority typed dirtiness retains its fast path. No workflow, retry, FIFO,
batching-limit or callback-permit policy changes.

This restores the early inline progress: candidate rounds one and two finish
5,920 / 11,840 visits and 40 / 80 blocks, matching Motoko. Selected HRRT had
1,750 visits and sixteen blocks at both points. The saved `sentBatches` counter
first increases in round three for both HRRT arms, versus round two for Motoko.
These counters publish at different stages: HRRT increments during synchronous
batch preparation, while Motoko increments inside the deferred exchange body.
They do not timestamp the same physical-send boundary. At the end of arrivals
the candidate has 126,469 delivered endpoints versus the control's 126,458 and
Motoko's 141,610. The experiment rejects inline-priority reconciliation as a fix
for the completion-time gap.

A subsequent [source trace](coordinated-admission-boundary-2026-10-19.md) identifies
a separate port difference: Motoko can synchronously queue a newly prepared
coordinated request during admission, while both Rust engines defer that work to
the shared driver. It does not attribute the counter difference to an extra Rust
timer self-call. Actual receive-entry/accepted-frame timestamps were not saved
per round, and the source finding is not a measurement of a corrected runtime.

## Source and qualification

Candidate `d1061b44643d290a839a69a325b6f8edc6670c78` is isolated from main
`4b1dd8c1`. Runtime change `5f740018` affects only HRRT `scheduler.rs`; subsequent
commits correct native fixtures. RRT is untouched. Frozen Motoko Scheduler
`be86e32e6638a2eee7439dfd4a889b654ac651ee:src/Scheduler.mo:373–385` supplies the
actual-readiness comparison; its hash is in the compact pins.

Seven focused scheduler cases and all 31 Reactor native cases pass. They cover
future-only Control dirtiness, actual/due Control, the 32-step boundary, callback
reentry, nested-turn suppression and charging reconciliation before the next
inline command. The old no-readiness-poll fixtures were replaced explicitly;
the missing-mutable-permit compile preflight and superseded-fixture failure are
preserved. This does not make arbitrary self-redirtying readiness callbacks
hard bounded or establish that RRT's Store-scoped adapters could safely use the
same observation path.

Locked/offline metadata and pinned content/checksum freshness precede the build.
The existing plain HRRT builder produces a fresh native-derived DID identical
to the control, then unmodified heap Wasm; no retained preparation or Store
startup runs. Build time is 46.65 seconds, reported separately from execution.
All 274 guarded producer inputs stay unchanged. The unchanged complete-entry
observer is applied separately. Both fresh PocketIC processes exit successfully;
the control artifacts are reused without rebuilding. Host-wall times from
concurrent arms are not compared for performance.

The IC reviewer independently verifies source/artifact identity, original-body
observer preservation, all work and round placements, 2,274 peer callbacks,
845 timer-scope callbacks, final proof/hash checks and zero measured tail.
Receipt: `rrt/tmp/perf-round8/hrrt-inline-priority-driver/independent-heavy16-review.json`,
SHA-256 `d01cf216cc80d2df649f4091dcdefc281fa52d28f773a8f178e0f9445906e4d8`.

The [compact comparison and pins](qualification/hrrt-inline-priority-heavy16-2026-10-19/comparison.json)
identify the four raw results, artifacts, commands and failed/successful gates.
Candidate outputs are under ignored
`rrt/tmp/perf-round8/hrrt-inline-priority-tail-full-{ordinary,observer}-16`;
the path-only adaptation of the existing driver is
`rrt/tmp/perf-round8/hrrt-inline-priority-driver/run-full16.py`.
These results remain heap-only, with state loss on upgrade and no archive/Reader
qualification. The [selected HRRT report](hrrt-heavy16-2026-10-19.md) remains current.
