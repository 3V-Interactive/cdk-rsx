# Reuse immutable Reactor bytes when completing an inbox frame

Runtime candidate `1ee070bf` saves 2.17% complete instructions in full-eight
Fourcans, reducing ordinary feed-plus-drain time from 212 to 193 rounds. Full-sixteen saves
2.26% observed instructions and 2.16% ordinary cycles, retaining 167 ordinary
rounds. The short screen's extra round remains explicit below. All 34 native
Reactor tests, the extended actual-IC Reactor lifecycle and 16 Takt lifecycle
checks pass. Chat's 15 correctness checks and full ordinary/observer pair pass
with effectively flat instructions and cycles. Root integrated the qualified
production as `81c16d39` and the lifecycle fixture as `96288e05`. The compact
[full receipt](qualification/reactor-saved-completion-full-ic-2026-10-19/receipt.json)
preserves independent audits, comparisons and original artifact/control hashes.

The isolated base is main `dacd875f`: selected NativeMap/Takt runtime plus the
already qualified const-SHA build dependency. Held descriptor caches and counted
ownership are absent. Only Reactor `transport.rs` and its unit tests change;
public APIs, wire data, saved contracts, Store format and scheduler policy do not.
The [receipt](qualification/reactor-saved-completion-native-2026-10-19/receipt.json)
pins source hashes, commands, compiler, content fingerprints and raw measurements.

## Mechanism and Motoko comparison

The previous `process_one` always materializes a full owned `Frame`.
`read_frame` copies response/event bytes and `Origin.operation` into `Vec`s.
`deposit` then saves the reply bytes again. Above the ByteSlot's 32-byte inline
boundary, that second save constructs another immutable NativeBytes resource,
copies the body, and retires the original after inbox removal.

Motoko's read-only `/srv/shared/code/reactor/src/Transport.mo` stores `?outcome`
directly in `deposit` (255–270), passing the saved response outcome or event body
from `process` (326–332). The candidate follows that immutable sharing behavior.
A private `ProcessFrame` retains owned frames for request/notification routing;
responses/events carry the existing saved outcome. `deposit_saved` attaches its
ByteSlot to the completion before invoking a wake and before removing the inbox
entry. Consumer-facing `result`/`take_result` still return owned exact bytes.

ByteSlot's owning visitor reports the external NativeBytes ResourceId, and its
Retained Native lowering copies that typed handle. The inbox therefore owns the
body throughout attachment and any synchronous wake. If the wake consumes or
fences the completion, the inbox remains an owner until outer removal. Normal
positive-before-negative accounting and deferred, bounded retirement remain in
force. No arena loan, view or payload borrow crosses a callback or `await`.

Producer, completion kind, route UTF-8/matching, fenced and duplicate checks keep
their order. An unused completion origin is retained with the incoming frame but
no longer materialized. Request/notify routing still reads its original origin.
Receive admission, ACK prefixes, retries, reader versions, callback permits,
zero-timer self-calls, batch limits, instruction budgets and fair turns are
unchanged. `FrameRead` instrumentation remains around every processed frame.
Independent IC source review `753f6ae6` found no source blocker. The separate
actual-IC lifecycle evidence is described below.

## Real Fourcans body widths

The probe includes unchanged `fourcans/src/wire.rs` and encodes the actual
`DispatchOutput`/`ObserveOutput` constructors from the endpoint. Telemetry defaults
to false and is not enabled by the throughput harness. With an anonymous caller,
successful dispatch is 198 bytes for Nat 0–127 and 199 bytes for 128/3450;
observation is 48/49 bytes. The full u64 range reaches 207/57 bytes. A 29-byte
principal adds 28 bytes; an unavailable dispatch is 199 bytes for anonymous.
These reply types exceed 32 bytes even at their minimum sampled values.
These are source-derived encoding sizes, not a captured workload histogram.
The historical full trace's 178,800 responses and 1,200 child events must not be
conflated; this size calculation does not characterize every event body.

## Native evidence and limits

All 34 Reactor unit tests pass, including three new tests: saved identity survives
inbox removal and reopen for Response/Event at 0/16/32/33/256/65,537/1,800,001
bytes; wrong producer/kind/route, distinct duplicates and fenced late results
preserve ownership; a late abort restores the complete native host snapshot
before retry. Last detachment and eight-unit cleanup drain. The wake test reenters
transient runtime/scheduler operations; it is not an actual-IC rollback test.
Compilation plus execution took 19.85 seconds, tests 0.14 seconds, with 16 jobs;
all 409 guarded inputs remained unchanged.

The final native screen uses seven alternating process trials, 22 paired shapes,
1,806 saved completions and 448 routed negative-control frames per variant.
All registry versions are selected from the RRT lock. Both 413-file build guards
pass. Each Store scope is explicit; input/frame construction and initial root
construction are outside measurement. Whole sequence means open, receive,
process, take and bounded cleanup, not the seven-workflow application pipeline.
Shared traffic counters cannot mutate the owned backing. Host timings include
the counter/allocator observation overhead and are not IC instruction estimates.

Ratio is candidate/control; below one is faster. Rows use 16 items except the
1,800,001-byte case, which uses one. Allocation/write deltas cover the complete
native sequence and are per row, not per item.

| Shape | Process host ratio | Sequence host ratio | Heap allocation delta | Backing write-byte delta |
| --- | ---: | ---: | ---: | ---: |
| Real dispatch response, 198 B | 0.634 | 0.832 | −114 | −29,104 |
| Real observe response, 48 B | 0.630 | 0.840 | −114 | −27,306 |
| Response, 33 B | 0.622 | 0.831 | −114 | −27,066 |
| Response, 65,537 B | 0.375 | 0.934 | −98 | −1,074,464 |
| Response, 1,800,001 B | 0.008 | 0.619 | −12 | −1,802,555 |
| Routed request, 198 B | 1.013 | 1.013 | 0 | 0 |
| Routed request, 48 B | 1.007 | 1.023 | 0 | 0 |

At 198/48-byte responses, allocations fall from 538 to 424 per 16 items. Admission
and opening observations are exact except native time. Final resource and
reserved-byte totals agree. Inline bodies retain identical backing writes and
avoid only temporary buffers; their host ratios are near one. Event results and
all measurements, including routed Notify host medians +0.39–0.66%, are preserved
in the CSV/comparison. Request medians +1.26–2.28% are not hidden. These very short
instrumented host measurements can include wrapper and timer noise. The largest
case also avoids VecMemory backing growth; its allocation/time ratio cannot be
projected onto IC execution.

The first actual IC screen against unchanged selected `87e` is recorded below.
Earlier ownership research remains independent: inline first ranked edges are a
format/promotion proposal, while the singleton replacement trial saved only
0.1494% in its short IC run. Neither profile percentages nor native allocation
counts establish application savings for this candidate.

## Actual short IC: instruction saving, slower drain

The [short receipt](qualification/reactor-saved-completion-short-ic-2026-10-19/receipt.json)
preserves full counters, comparisons, source/artifact hashes and independent IC
audit without duplicating the large canonical artifacts or earlier controls.
Runtime source stays frozen at `1ee070bf`; research-only source HEAD is `db1fcc9c`.
The reviewed parallel canonical builder took 97.211 seconds native and 152.353
seconds Wasm, overlapping in 153.103 seconds. All 566 guarded inputs stayed
unchanged; workers were reaped. The fresh DID equals selected `87e`. Prepared
Wasm is `ed7dd20df87d406c8463fd4640a67989aadeb841e4908b011ff6f1ff1030f7ec`;
the complete-entry observer is
`41164a082c164c7d6b7012a8068a3967e0ebb4b0ac75ccbebd8fa2db83be50bb`.

| Short-eight metric | Selected `87e` | Saved completion | Change |
| --- | ---: | ---: | ---: |
| Complete returning-entry instructions | 100,180,282,363 | 97,966,146,463 | −2.21015% |
| Ordinary cycle debit | 224,321,603,552 | 219,848,184,546 | −1.99420% |
| Feed-plus-drain rounds | 18 | 19 | +1 |
| Physical batches | 503 | 493 | −10 |
| Returning entries | 3,258 | 3,250 | −8 |
| Median/p95/max latency ms | 7,200/8,400/9,000 | 7,800/9,000/9,600 | +600 each |

Both artifacts complete exactly 1,920 workflows, 59,400 visits, 18,000 endpoint
deliveries, 2,760 blocks, 36,000 frames and 20,280 attempts. All workflow/event,
transport, physical-handler and callback tails are zero, with no failures,
rejections or traps. All configuration fields match within ordinary/observer
mode. Ordinary and observed batch placement/rounds/latencies agree. Callback
closure and all per-canister sums pass; all 16 harness/tool pins remain exact.
Independent read-only audit confirms canonical hashes and all frozen sources.

Observed composition is also mixed: Reactor turns fall 152→150 and their summed
instructions fall about 2.211 billion, but timer executors rise 42→47 and add
about 258 million instructions. Receive/reply totals also change with packing.
These are complete-entry totals, not isolated attribution to the byte-sharing
body. A source change did not alter timer policy. The extra finite short round
must remain explicit; this is not an overall throughput or latency win.

The mixed short result led to one authorized full-eight comparison on the same
artifact. Its full-workload improvement then qualified the remaining gates.

## Full Fourcans and lifecycle qualification

Both full configurations process exactly 19,200 workflows, 594,000 visits,
180,000 deliveries, 27,600 blocks, 360,000 frames and 202,800 attempts. Errors,
rejections, traps and all workflow, transport and callback tails are zero.
Controls retain their qualified hashes; the selected full-sixteen instruction
observer was run freshly on its unchanged artifact. Configuration, all message
counter sums and callback closure pass independent read-only audits.

| Full metric | Selected `87e` | Saved completion | Change |
| --- | ---: | ---: | ---: |
| Eight: returning-entry instructions | 1,093,159,110,917 | 1,069,409,637,158 | −2.17255% |
| Eight: ordinary cycles | 2,416,194,042,580 | 2,367,071,473,469 | −2.03306% |
| Eight: ordinary rounds | 212 | 193 | −19 |
| Eight: ordinary batches | 4,264 | 4,186 | −78 |
| Eight: ordinary p50/p95/max ms | 111,000/121,800/124,200 | 97,800/109,200/111,600 | lower |
| Sixteen: returning-entry instructions | 1,085,336,590,338 | 1,060,797,334,266 | −2.26098% |
| Sixteen: ordinary cycles | 2,403,033,040,774 | 2,351,078,388,076 | −2.16204% |
| Sixteen: ordinary rounds | 167 | 167 | equal |
| Sixteen: ordinary batches | 4,386 | 4,161 | −225 |
| Sixteen: ordinary p50/p95/max ms | 78,600/93,600/97,200 | 78,600/93,000/97,200 | p95 −600 |

Full-eight ordinary and observed placement/latency agree. In full-sixteen the
candidate observer takes 171 rounds and 4,156 batches, versus ordinary's 167 and
4,161. Its observed p50/p95/max are 79,800/95,400/100,200 ms. This instrumentation
perturbation is retained; production throughput and latency claims use ordinary
runs. Whole-entry savings include changes in packing, continuations and timer
work, rather than isolating a body-copy phase. In full-eight, turns fall
1,643→1,601; start-call count stays 18,000 while its instruction total rises.
Host benchmark walls from concurrent runs are not a sequential speed comparison.

At the unchanged 600 ms simulated round interval, full-eight takes 115.8 seconds
instead of 127.2. Across that entire feed-plus-drain window, logical endpoint
deliveries rise from 1,415.09 to **1,554.40/s**, permanent Rechain blocks from
216.98 to **238.34/s**, and completed workflows from 150.94 to **165.80/s**.
These rates improve 9.84% for this finite workload; they are not a separately
measured sustainable-load ceiling. Full-sixteen rates remain unchanged because
its ordinary completion rounds are unchanged.

The actual-IC Reactor extension uses a 1,800,001-byte event. The real sender gets
its stored-prefix ACK while the receiver holds the inbox unprocessed. A manual
process attaches the completion and finalizes its root scope, then intentionally
traps. The IC restores the inbox and absent completion. Retrying deposits exact
bytes, a changed-binary KEEP preserves the completed mailbox, and consumption
returns the full body once. Existing callback-isolation, large-batch, shared
fanout, rollback, partial-prefix, lost/late-ACK and owed-output cases also pass.
Intentionally retained owed outputs are not described as drained.

Fresh canonical Reactor V1/V2 and all four Takt variants verify 36 publication
marker files. All 500 guarded source/build inputs remain exact. The unchanged
Takt runner passes its 16 async, timeout, address-pinning, migration and KEEP
checks. Its optional internal source metadata fields are null because the new
external receipt uses different keys; the complete external 500-file guard,
artifact hashes and fresh host-runner provenance provide the source proof.
Reactor's raw `runner_sha256` denotes runner source; its executable hash is
pinned separately. Both PocketIC servers were reaped after success.

Production and the tested lifecycle fixture have a two-commit integration path:
`1ee070bf` contains transport and native tests; `e16e783b` contains only the two
Reactor probe/runner files, exactly matching qualified fixture `9c3661ce`.
The latter consolidates the fixture-only commits without changing tested bytes.
Git-tree identity proves `ver1`, SDK `bench` and `rrt/bench` are unchanged from
qualified base `dacd875f`; 330 compiled SDK files also match current hashes.
The SDK benchmark dependency manifests do not depend on Reactor. Existing SDK
qualification is reused instead of remeasuring identical SDK source.

## Chat nonregression

Chat uses fresh canonical artifacts with an independently generated DID equal
to selected `87e`. Native compilation takes 27.293 seconds and Wasm 55.594,
overlapping in 56.329 seconds. All 518 source/build inputs remain unchanged.
The ordinary and complete-entry runs use separate PocketIC servers, exact
100,000-user population, eight subnets with eight canisters each, fixed 250
messages/second/subnet, 40 warmup and 80 measured 333 ms rounds, then full drain.
Both processes retain all 34 pinned harness inputs and exit successfully.

Each run commits/completes exactly 79,920 messages: 75,924 channel messages and
3,996 DMs with 3,996 sender copies. Exactly 9,037 entries are evicted. There are
no ingress errors, workflow failures, traps or transport/callback tails. The 15
separate correctness checks pass, including authorization, local/cross-subnet
delivery, duplicate identities, exact histories and no recorded chat blocks.

| Chat metric | Selected `87e` | Saved completion | Change |
| --- | ---: | ---: | ---: |
| Complete returning-entry instructions | 1,602,790,089,653 | 1,602,735,916,714 | −0.003380% |
| Ordinary cycles | 5,028,722,909,568 | 5,028,487,876,096 | −0.004674% |
| Ordinary total/drain rounds | 129/9 | 129/9 | equal |
| Ordinary physical batches | 111,460 | 111,450 | −10 |
| Ordinary all-load mean latency ms | 778.220833 | 778.220833 | equal |
| Ordinary p50/p95/p99 upper bounds ms | 1,200/2,400/2,400 | 1,200/2,400/2,400 | equal |

This is nonregression evidence, not a material Chat speedup. Measured-window
boundary samples differ (53,237→53,255), with ordinary mean latency
776.095→776.739 ms; that finite-window change is preserved. Observer packing and
latency differ slightly from ordinary in both control and candidate. Ordinary
metrics remain the production throughput/latency evidence. Complete-entry totals
include matched observer overhead and are not isolated attribution to sharing.
Concurrent process walls of 375.951/379.079 seconds are stage timings, not a
sequential host-throughput comparison.

Independent Chat audit verifies all 518 source inputs, six canonical outputs,
two artifact hashes, four raw results, exact work, all counter sums and callback
closure. The full8/full16 and actual-IC lifecycle audits also pass. No unchanged
SDK benchmark, app build or runtime test was repeated for report packaging.
Main's later `f07b` terminal migration correctness fix is separate from this
qualified source and has no normal matched benchmark path.
