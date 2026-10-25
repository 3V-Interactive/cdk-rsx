# Current Motoko versus RSX Heavy16: source audit

Source audit on 2026-10-20; neighboring repositories remained read-only.
The implementations support a **labeled implementation comparison**. Their
successful business workload matches. The selected RSX correction now starts
workflow clocks at deferred admission, as Motoko does. Coordinated-start policy
and the other differences below remain; equal work counters alone do not prove
identical behavior. Fresh builds and actual-run evidence are recorded separately.

Source checkpoints: Takt `602609cacead36a375f0d70776548b820876079d`, Reactor
`5532e0cc2c8a794789a73527ef618e3446c6b2f5`, Rechain
`2f52302700c5f434653db2c344593a5da5cb6bf4`, RSX
`1733c064daf47d3c622244ac9bcb17f7cfdacfd3` plus the reviewed admission correction
`f95f065138bb4cbecb6191f958a0b16e83a7d470` (integrated as `5d51dada`). Reactor/Rechain are clean. Takt has
dirty `src/adapters/{Reactor,ReactorCoordination}.mo`, `helpers/build.sh` and
untracked `src/adapters/ICWire.mo`, bounded-Wire fixtures/tests and research.
Build from the actual dirty/untracked source, not just its HEAD or an existing
`checks/build/reactor_cell.wasm`. Pin the compiler, ICWire/SHA/collection plugins,
Fast package and Mops dependencies too (`helpers/moc.sh`, `test/build.mjs`).

## Matched work and configuration

All seven `.takt.json` documents are **byte-identical** between
`takt/examples/reactor/fourcans/workflows/` and
`icrustmem/rrt/bench/fourcans/src/workflows/`. Their defaults preserve 30 s task
timeouts, 250 ms initial/2 s maximum retry delay and five retries. Handler source
preserves twelve read-only fanout requests, the eight-hop relay order
A→B→A→C→A→D→C→B, the scheduled absolute wait/odd-unit local route, and
ScheduleWorkflow→AwaitEvent child completion through the shared Reactor.
Dispatch uses the same owner/unit checks and idempotent block results.

Both harnesses' `support.mjs` use twelve Fanout roots, then Relay, Scheduled and
Child; identical round-robin cell/job selection; run=1, units=1, delay=2,000 ms;
and next/second/third peers around the complete fleet. Both `load.mjs`
expectation functions give, per cell/mix: 15 roots plus one child, 495 visits,
149 request/reply pairs, one child notification/event pair, 150 endpoint
deliveries, 300 accepted frames and 23 business blocks.

For the selected sustained command, explicitly use **16 canisters, heavy,
same subnet, 1,000 ingress/s, 30 arrival rounds, 600 ms/round, 500M budget,
1,024 batch items, 1,900,000 batch bytes, logical concurrency 4,096 and
40 callback units**. Do not inherit the CLIs' four-canister/mixed/1B defaults.
This offers 600 roots per round: **18,000 roots + 1,200 children = 19,200
workflows; 594,000 visits; 180,000 endpoint deliveries; 360,000 accepted frames;
27,600 blocks, 1,725 per canister, final certified tip 1,724**. The separate
heartbeat experiment's 1.5B cutoff is a different configuration.

Shared limits match: ingress pending 4,096; workflow pending/results 4,096 per
graph; runtime pending 20,000; active native handlers 40; nodes/execution 32;
one-hour workflow result retention; generated data/error limits 16,384/1,024 B;
32 scheduler commands per driver rotation; four callback units reserved for
Control, two per physical exchange; transport timeout 10 s and retry 1–60 s.
Both cache the same conservative `512 + body/route + operation` frame bound.
Workflow history and participant telemetry default off. Do not substitute the
older `research/InstructionProfile` heavy-chatty diagnostic for this mixed run.

## Meaningful differences

| Difference | Source and consequence |
| --- | --- |
| **Queued clocks: corrected** | Motoko `main.mo:35–40` constructs `wakeAt`, creation and 23 h replay expiry at deferred admission. RSX `admissions/mod.rs::process_one` now does the same, deriving them once from the saved relative delay. Receipt time remains unchanged for status/latency. The historical `325e1dba` control used receipt-time clocks; do not treat its successful counts as timing parity. The new record also shrinks176→160 bytes, fitting409 rather than371 records/page, so the new measurement includes that representation change. |
| **Coordinated logical start** | Motoko `src/Engine.mo:578–588` starts a newly prepared coordinated task synchronously when logical capacity is available and its older coordinated FIFO is empty. Selected RRT `engine.rs:1125–1143` always publishes `QueuedCall` and selects it later. This is the previously measured, unselected RRT parity correction. It changes command placement and readiness. It does **not** establish when the physical IC send happened, nor prove an extra Rust self-call caused first-send timing. |
| **Receipt semantics/retention** | Both `start` methods acknowledge durable queueing, not workflow completion/admission. Motoko IDs begin at 0; `startStatuses` resolves batches of ≤128 to Queued/Admitted/Rejected/Expired. Its queue is bounded 4,096 and receipt ring 4,096/one hour. RSX IDs are append index+1; `request_status` returns Pending/Started/Rejected, with a 16,384-entry append log and no receipt expiry. Heavy16 issues 1,125 roots/canister, so these receipt limits do not bind, but retention and wider-run behavior differ. Never use either request ID directly as an execution ID. |
| **Public numeric domain** | Motoko accepts units through 256 bits at enqueue; RSX narrows units to u64. Both cap run/job at 1,000,000 and delay at 60,000 ms, and reducer success requires units 1–1,000,000. Thus this is outside the successful units=1 workload; it is not a claim of arbitrary-input API parity. |
| **Replay inventory cap** | Motoko Fourcans `rechain/lib.mo:19–20` leaves idempotency `maxRecords=null`; RSX `root/memory/v1.rs:53` selects 100,000. The matched 1,725 blocks/canister cannot reach that cap. Preserve the distinction for larger experiments. |
| **Codec boundaries** | Current Motoko uses ICWire for internal typed payloads, memos, operation/event bytes and canonical blocks, while public methods and `main.mo:97` Reactor batch envelope remain Candid. RSX uses bounded Wire for public methods and raw framed Reactor envelopes. These are intentional protocol/format differences; neither byte sizes, hashes nor codec work are expected to match. Exact retained retry bytes and typed producer/consumer contracts remain necessary. |

The dirty bounded adapter is a byte-preserving allocation specialization:
`ICWire.operation` uses capacity 8 only within explicit integer thresholds;
`event` uses `14 + topicBytes + payloadBytes` only within its thresholds. Larger
values use ordinary ICWire encoding, with no new admission limit or notification
rejection. `checks/tests/bounded-wire.test.mjs:22–68` defines boundary/equality
tests including large Nat and codec-limit cases; this audit did not run them.
No other successful business-effect difference was found in the paths reviewed.
Representations, allocation/GC, sharing and tree algorithms are implementation
differences to measure, not grounds to remove work.

## Measurement and test alignment

- Use the **current** Motoko `test/{benchmark,load,support}.mjs`. Its tracker
  resolves queued receipts separately from executions and rejects duplicate
  request/execution mappings. RSX also resolves deferred receipts, through its
  own API. Both submit before a round, advance 600 ms and tick once; ingress
  status/inspection queries must never advance rounds. Motoko's strict tick
  helper refuses an ambiguous second tick POST.
- Common `latencyMillis` is admission-to-completion. Motoko additionally measures
  submission→admission/completion, including the IC ingress queue; RSX
  `rootLatencyMillis` begins at durable receipt and excludes that queue. These
  additional percentile fields are **not comparable**. Keep each cohort and
  timestamp definition explicit; archive receipt→execution mappings.
- Both validate business counts, successful workflows/visits, no failures,
  receiver deliveries, accepted-frame totals, no duplicates, send/receive/ACK
  equality, and trap logs. Offered frames may exceed accepted work after a
  bounded prefix ACK; physical batch counts need not match across codecs.
- Motoko's checked-in `benchmark.mjs:225–242` accepts a certified **prefix** and
  has no final publication tail. RSX `benchmark.mjs:409–427` measures normal
  maintenance/publication until all final tips and Store reclamation are quiet.
  The copied current-Motoko runner must add an explicitly measured host-only
  normal tail, zero permits/callback units and all tips=1,724 before stopping
  the complete trace. Do not force flush, prune or change the actor. At 16
  canisters, the first/last 32-block samples give 1,024 canonical block checks.
- Motoko's RTS lifetime delta is not RSX's complete-entry end-Counter0 sum.
  With the same new PocketIC tracer, compare all finished replicated update,
  timer, callee, reply/reject and cleanup entries over setup-excluded primary
  plus contiguous tail. Keep query/inspect records separate and page charges
  labeled by the pinned policy. The trace adapter and binary/source guards are
  separate qualification; this source audit supplies no new measured result.

## Compact content pins

SHA-256 values below pin the current reviewed bytes, including dirty inputs;
they are not a replacement for the builder's complete source receipt.

| File, relative to named repository | SHA-256 |
| --- | --- |
| Takt `src/adapters/ICWire.mo` | `24001f320cd1fb7169dd313107e78f73564e5bb31ce418c89ef66bae10e93456` |
| Takt `src/adapters/Reactor.mo` | `9e6a34e40f794a801fcb5bb0369b2188d1a98cf41e284c2fd14eccee0f7307ea` |
| Takt `src/adapters/ReactorCoordination.mo` | `b62e9c1bbf88c7b41e31db77f9107449fae5f333664c1829f88aa5ef400a026a` |
| Takt `examples/reactor/fourcans/main.mo` | `b9f02951d5cbd6276d66316aba4be5af5ee80c3ad0695bfe7b9b480ae2913439` |
| Takt `examples/reactor/fourcans/test/support.mjs` | `d8b42356f4eb94867db9601d4559d88b5f686483d6318956382721aac09f4c24` |
| Takt `examples/reactor/fourcans/test/benchmark.mjs` | `8c4a4f0ab0df5871a9267ece60c443cb27d9534a8f9129e3dbe78f7e5b778102` |
| Reactor `src/Scheduler.mo` | `d9647246c513e7c333df9afb372df9e04eba56eb18de30b50a6e82d5cd7d000c` |
| Reactor `src/Transport.mo` | `cf86036fbfece78b494ed8a5c74b1e872a257a3d02273818746e835ad5e78f93` |
| RSX `rrt/bench/fourcans/src/admissions/mod.rs` | `5fb7e7fb70c2df502323b34afce94a0e21059277e08b3ceb01c6443d8a1b9c90` |
| RSX `rrt/crates/cdk-rsx-takt/src/engine.rs` | `a6214bcf0640eeb6d5be135abb38055b1a213e2afd8410388639d9de16d62a8a` |
