# Pooled private Takt heads: provisional application screen

The same frozen runtime subsequently passed
[final canonical, full-workload and lifecycle qualification](takt-native-heads-final-2026-10-19.md).
The provisional measurements and source boundary below remain unchanged.

The [final qualification](takt-native-heads-final-2026-10-19.md) closes the
canonical interface and lifecycle gates and adds full Four16 and populated Chat.
The results below preserve the scope of this initial frozen screen.

2026-10-19. The frozen terminal-trim candidate passes the short and full
eight-canister Four workloads. Whole returning-entry instructions fall 8.72% in
the short observer run; ordinary charged cycles fall 8.04% in the full run.
Full completion takes 212 rounds versus 217 for phase 4. This is a provisional
screen, not canonical interface, lifecycle or Motoko throughput qualification.

## Source and behavior boundary

The control is phase-4 `3a2c1606`, ordinary Wasm `7008dad6`. The candidate is
reviewed `IndirectMap` `b0cf7ebd`, `NativeMap` `e757e488`, private Takt head
adoption `729c20e7`, cleanup `fb4c6c9a`, and terminal-only empty-map retirement
`87e836c4`. Tool-only `3453ccae` copies the reviewed provisional interface build
helper and content-fingerprint build tool; it changes no runtime code. Store
runtime bytes remain phase 4. No descriptor-cache or unselected Cell projection
experiment is included.

Node and Execution remain ordinary typed Native domain values. Collections hides
slot lowering, lifting and Store access. Each execution still owns its node map;
only the resource per individual head disappears. Public snapshots, tickets,
physical ledgers, addressed completions and work queues retain their logical
execution/node/visit identities. Existing-entry replacement suppresses a stale
setter without recreating a removed head. This relies on the private-head alias
audit and checked monotonic IDs; the public collection does not itself enforce
logical-ID monotonicity. See the [adapter and alias audit](experiments/takt-head-slots/native-adapter.md).

Terminal trimming replaces a node map only after root completion removed the
root and the map is empty. Normal ownership retires the old backing. The
nonempty guard preserves existing port behavior and avoids discarding any still
addressed nodes; it does not claim every terminal/cancel path mirrors Motoko's
clear. Tracing, ordering, deadlines, callback permits, wire bytes and admission
limits are unchanged. Data and Error keep the full existing ValueSlot fallback
and supported payload bounds.

Independent result-retention correctness fix `32b1b3be` is also present. Main
accepted it separately as `a7502038`; it is not a performance optimization.
Four configures max_results = 4096 for each of its seven typed engines. The
full workload has 2400 total workflows per canister across those engines, so
even that total is below each engine's result limit. The eviction branch changed
by the fix is inactive here. Its paired negative/positive regression is reported
[separately](result-retention-parity-2026-10-19.md).

## Matched actual IC results

Both ordinary runs use the unchanged same-subnet eight-canister harness, 1000
ingress/s, 600 ms rounds, 1024 items/batch, 1,900,000 batch bytes, 500,000,000
scheduler budget, concurrency 4096, callbacks 40 and max_rounds 1000. The short
run has three arrival rounds; full has thirty. PocketIC is exactly the control
binary (`69e324bd`). The entire full configuration object equals the control's.

| Measurement | Phase 4 | Trimmed NativeMap | Change |
|---|---:|---:|---:|
| Short ordinary rounds, feed + drain | 20 | 18 | -10.00% |
| Short ordinary charged cycles | 243,800,592,020 | 224,321,603,552 | -7.99% |
| Short whole returning-entry instructions | 109,746,636,650 | 100,180,282,363 | -8.72% |
| Full ordinary rounds, feed + drain | 217 | 212 | -2.30% |
| Full ordinary charged cycles | 2,627,581,502,115 | 2,416,194,042,580 | -8.04% |
| Full p50 / p95 / maximum latency, ms | 111600 / 124200 / 127200 | 111000 / 121800 / 124200 | lower |
| Full physical batches | 4610 | 4264 | -7.51% |
| Full scheduler turns | 1848 | 1661 | -10.12% |

Full exact work is 19,200 workflows, 594,000 completed visits, 180,000 endpoint
deliveries, 27,600 reducer blocks, 360,000 wire frames and 18,000 accepted ingress.
Task attempts remain exactly 202,800. Every canister ends with zero pending work,
event waits, transport completions/incoming/outgoing/active calls, permits,
callback units, ready work and immediate timers. Rejections, traps, failed
executions and transport failures are zero. The short runs likewise match their
exact expected work and all tails close. Checks include canonical block samples
and certified tips, using the unchanged harness.

The observer accounts for whole completed IC entries, including receive, timer,
self-call, workflow/reducer/block, ACK and SDK callback work. Its original bodies,
data, memory and table definitions remain unchanged; successful callback counts
equal receive plus turn counts and timer-scope callbacks equal timer executors.
It adds a small matched diagnostic cost and does not account trapped executions;
these runs have no traps. Full ordinary charged cycles are separate from metered
instructions: there is no full observer measurement in this packet. Single runs,
host wall time and the small round difference do not establish an isolated
capacity limit. The full process took 166.846 seconds; its measured harness work
took 156.163 seconds.

## Build, native evidence and remaining gates

The provisional build took 335.366 seconds with 16 jobs, an exclusive warm target,
the pinned compiler, checksum freshness and `build.fingerprint=content`. All 339
guarded compiled/build inputs remain unchanged through both short and full runs.
Of 334 captured control inputs, 328 match exactly. The six reviewed exceptions
are three private Takt implementation/memory files, two Collections files and
the Python build tool. Two new Collections modules and three helper files are
guarded separately. Endpoints, constructor, wire/serializer, JSON/generator and
Cargo declarations remain unchanged outside the explicitly reviewed private and
runtime exceptions. The snapshot and exact diff are archived, including the
separate retention fix.

Ordinary prepared Wasm SHA256 is
`e667a344428b3f468fdf0e4e2e814365b91d4662a597524e555bed6872cac45e`;
observer is
`ee760e76239c0c937b3b1a7921313b5dfe9a7fa0a2f20a9bf02ea255accbfafb`.
The explicit SCREEN marker cannot serve as a canonical completion marker.
The build uses a manually reviewed frozen control interface; fresh native Candid
equality and canonical artifacts remain required before promotion.

The [native three-model screen](experiments/native-head-engine/terminal.md)
already records the memory/time tradeoff, singleton regression and exact native
allocation/backing accounting. Trimming costs up to 15.5% additional native
work+cleanup versus untrimmed NativeMap, while remaining faster than Cell in
those cases. It removes the retained empty node-map slabs at N=16/128 and avoids
the untrimmed medium N=128 backend high-water increase. Those are native Store
statistics, not an actual IC live-memory claim. The same frozen trim passes 48
focused native tests including failure, large payload/error fallback, expiry
while physical callbacks remain outstanding, dynamic node IDs and retention.
The earlier primitive/adapter and adoption gates retain their exact separate
source scope. Full observer, Chat, Takt lifecycle and canonical interface gates
remain separate next qualifications. No all-bench or Motoko-speed claim is made.

The [evidence receipt](qualification/takt-native-heads-ic-2026-10-19/receipt.json)
contains the source snapshot, exact reviewed interface exceptions, build and run
commands/wall receipts, compressed ordinary/observer Wasms, raw short/full control
and candidate results, audits and source guards. Twelve harness plus four observer
source pins match control; the ordinary result additionally embeds eleven source
files, all rechecked after the full run.

## Rejected immediate global node pool

An engine-owned NativeMap keyed by (execution ID, node ID) could remove each
execution's node-map descriptor and private pool. It is not an acceptable small
follow-up as currently sketched. `forget_inner` presently detaches the Execution
and its independent node-map owner in O(1); ordinary Store retirement provides
bounded cleanup even if that map still owns nodes. A shared owner would retain
those values after forgetting the execution. Synchronous range deletion would
move the cleanup work into forget/expiry, while a durable retired-range queue
would introduce a new lifecycle mechanism. Neither is a measured equivalent
replacement, so no global-map code was written and no cleanup cost was omitted.
Keep independent Execution.nodes ownership in this candidate. A future shared
typed allocator could pool backing while preserving those ownership units, but
needs its own rank, alias and bounded-reclamation design and evidence.
