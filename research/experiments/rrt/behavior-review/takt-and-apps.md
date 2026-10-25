# Takt and application behavior comparison

Follow-up: the four concrete callback/deadline findings below are repaired on
`fix/takt-source-parity`, based on `45deb0b3`. Its 52 native regressions and 16
actual IC lifecycle checks pass;
see [the repair evidence and remaining limits](../takt-source-parity.md).
This review records the pre-repair comparison. Rich historical inspection and
revision archives remain unfinished.

Code review, 2026-10-18. The Rust port preserves the main typed workflow architecture, but it is **not behaviorally equivalent in all recovery, event-delivery, scheduling, or inspection paths**. Four concrete event/timeout differences below affect outcomes or retained recovery evidence. Async launch and batching also differ, independently of the prepared-call priority correction.

This review reads `/srv/shared/code/takt`, `/srv/shared/code/reactor`, and the RSX sources. It introduces no implementation changes and runs no new tests or benchmarks. Confidence below describes the code evidence; a confirmed code path is not a claim that a newly written regression test has reproduced it.

## Snapshots

The native retained baseline is `rrt/tmp/fourcans-native-retained/rrt-fourcans-canister.wasm`, SHA-256 `a8bf76d79aa0394b04b51fce9d721e3caf5eb89f7ddfd57a968b83d7e8f5768b`. Its source digest is `c903a3e9cdddf0ef6c528fc6f7605e71e2c36bcfcac448b75a4abf0ca99f1c70` over 289 inputs.

The already-running guarded priority build finished during this review: `rrt/tmp/fourcans-native-priority/rrt-fourcans-canister.wasm`, 5,916,756 bytes, SHA-256 `123d76be86626358da4447d15b8b2afbec0677f915b413857ec4da6bacae594d`, source digest `d3c6c543dc7fe4561e12f075de64e1f3be2c46da41d2cb24e240596d458299f2`. Its only production source change from that baseline is the reviewed prepared-call ordering change in `cdk-rsx-takt/src/engine.rs`. Artifact validation and source guard passed; no candidate benchmark result is inferred here.

Current-source line references below identify the priority candidate. The four event/timeout findings, partial inspection, and driver/executor boundary differences also exist in the frozen baseline. Both builds have the same Fourcans-only `allow(long_running_const_eval)` workaround: it permits the compiler to finish bounded contract evaluation; it does not skip a contract check or change runtime behavior.

## Findings to address

| Priority | Finding | Classification | Confidence |
|---|---|---|---|
| High | A same-version changed graph can accept an event into an execution marked `DefinitionChanged` | Recovery safety bug | High |
| High | An oversized decoded event is acknowledged and its saved delivery is removed | Event/recovery evidence bug | High |
| High | A read-only durable request can leave its timed-out visit while its external address is unresolved | Transport ownership/recovery bug | High for state transition; later orphan impact is an inference |
| High | Queued external completions run before due task deadlines | Outcome/order mismatch | High |
| Medium | Native async sends/handlers first poll in the pump message, after the scheduler loop, rather than in Motoko's separate async message | Async/message-budget difference | High for structure; cost and trap frequency need measurement |
| Medium | Rust batches up to 32 launches for one driver; Motoko rotates after a launch | Scheduling/fairness difference | High |
| Medium | Snapshot can display the new graph for old same-version blocked state | Diagnostic correctness bug | High |
| Medium | Historical visits, redacted revision archives, and trace measurements are not fully ported | Explicit missing functionality | High |
| Low | Rust admission has an additional 32-step application cap | Deliberate bounded-work adaptation; observable difference | High |

### 1. `DefinitionChanged` is not enforced by event delivery

Motoko's [`Engine.mo:1078`](/srv/shared/code/takt/src/Engine.mo:1078) rejects signals unless `active(execution)` is true. [`active` at line 147](/srv/shared/code/takt/src/Engine.mo:147) requires the installed definition version and `#Running`. Startup compares both version and saved graph and marks incompatible executions `#DefinitionChanged` ([line 1188](/srv/shared/code/takt/src/Engine.mo:1188)).

Rust startup similarly compares saved version and `SIGNATURE`, marks the execution `DefinitionChanged`, and leaves its node state in place ([engine.rs:1885](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:1885)). But [`signal` at line 1658](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:1658) checks the visit, producer, phase, and version without checking execution status or signature. `locate_key` also does not enforce running status ([line 1453](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:1453)).

Trigger: upgrade a graph without changing its numeric version while a compatible-layout execution is waiting for a legitimate notification. Recovery correctly blocks the execution, but notification delivery can invoke the **new** `Definition::event`. It can mutate the old visit or finish a terminal wait, and `complete_saved` can set `Succeeded` ([line 656](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:656)). This bypasses the graph compatibility gate. The coordinator is a real path into this method, not merely a raw test API ([coordination.rs:476](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/coordination.rs:476), [Fourcans flows:216](/srv/shared/code/icrustmem/rrt/bench/fourcans/src/flows/mod.rs:216)). No malicious producer is required.

### 2. Oversized decoded event data is accepted at the delivery boundary

Motoko checks `dataFits` after decoding an event and returns `#PayloadTooLarge` **before advancing** ([Engine.mo:1088](/srv/shared/code/takt/src/Engine.mo:1088)). Its coordinator retains the binding/result when signaling returns that error ([ReactorCoordination.mo:137](/srv/shared/code/takt/src/adapters/ReactorCoordination.mo:137)).

Rust `signal` calls `advance`, which changes the node to `StorageLimit` when the produced data exceeds the bound ([engine.rs:562](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:562)). It then returns successful acceptance ([line 1690](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:1690)). The coordinator responds to `Ok(())` by taking the Reactor result and removing the binding ([coordination.rs:476](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/coordination.rs:476)).

Trigger: a valid authenticated event decodes into a carrier exceeding the workflow's configured payload bound. Rust blocks the visit but consumes the notification that could be inspected or retried after authorized recovery. The issue is the missing preflight/error return at the acceptance boundary; `advance`'s boolean means whether the node was removed, so simply treating `false` as an error would also reject valid continuations.

### 3. Read-only timeout can abandon a durable request

Motoko's deadline handler sets uncertainty according to safety, then separately checks `task.external != null`. **Any** unresolved coordinated request becomes `#Blocked(#Unknown)` regardless of read-only safety ([Engine.mo:830](/srv/shared/code/takt/src/Engine.mo:830)). This preserves its original address until the transport resolves it.

Rust [`wake_node` at line 1369](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:1369) sets `uncertain = safety != ReadOnly`, saves a timeout, and makes every timed-out call `Received`. Consumption prevents resending while `external` is present ([line 781](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:781)), but does not require the external address to settle before catch/failure progression. A read-only timeout with no matching pause rule can take `catch` or complete the visit ([line 794](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:794)).

The definite discrepancy is that the owning visit can move on while the transport still owns a request. If its reply arrives after the task/node has gone, `receive_address` returns without consuming/finishing that address ([line 1609](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:1609)). An orphaned result/watch is therefore a credible consequence, but its complete lifetime should be established in a focused transport regression. Read-only means no business mutation uncertainty; it does not remove delivery ownership or upgrade pinning requirements.

### 4. External completions precede deadlines

Motoko `prepareStep` processes one due deadline **before** external completion, prepared call, or local-ready work ([Engine.mo:881](/srv/shared/code/takt/src/Engine.mo:881)). Rust's outer [`Driver::step` at line 120](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/driver.rs:120) pops its incoming completion queue first and only calls `host.step` when that queue is empty. Deadline handling is inside `engine.run_one` ([engine.rs:1222](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:1222)), so the current prepared-call priority patch does not fix this.

Trigger: an ordinary error response is queued when its task deadline has become due. Rust can accept it while the node is still `Calling`, treating it as a confirmed application failure and permitting normal catch/retry handling. Motoko first times out the task and then rejects an ordinary negative response that cannot settle previous uncertainty; only authoritative `Resolved` evidence is accepted on that path ([Engine.mo:608](/srv/shared/code/takt/src/Engine.mo:608), [Rust apply_reply:1508](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:1508)). Positive success and authoritative resolved replies can still settle both implementations: this is not a claim that every reply has a different outcome. A sustained incoming queue can also delay unrelated timeout/result-expiry work.

## Async, timers, and scheduling

### The shared architecture is present, but the launch boundary differs

Motoko keeps ordinary workflow commands synchronous. `prepareStep` returns a lazy launcher only for native async effects; the shared Takt runtime registers it as Reactor `#Launch` ([Runtime.mo:228](/srv/shared/code/takt/src/Runtime.mo:228)). `startCall` reserves logical/physical capacity and returns a closure executing `ignore perform(context, epoch)` ([Engine.mo:781](/srv/shared/code/takt/src/Engine.mo:781)). `perform` is ordinary `async`, deliberately a later message; it revalidates owner, task identity, attempt, phase, and replay deadline before entering application code ([line 719](/srv/shared/code/takt/src/Engine.mo:719)). A source `async*` wrapper itself is not that message boundary.

Rust's generated driver performs `run_one` in a short root scope and returns owned `CallTicket`/`HandlerFuture` work after the scope closes ([driver.rs:232](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/driver.rs:232)). It calls `spawn_migratory` for this owned work ([line 134](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/driver.rs:134)). Spawning merely queues a future ([executor machinery.rs:389](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-executor/src/machinery.rs:389)); the executor then drains migratory wakeups in `poll_all` in the **same IC message** ([line 225](/srv/shared/code/icrustmem/ver1/crates/cdk-rsx-executor/src/machinery.rs:225)).

Consequences worth profiling are concrete: first-poll encoding/call setup or handler work can occur after the scheduler's cooperative instruction checks; multiple queued futures can share that remaining message budget; synchronous work before a handler's first `await` has a different rollback boundary from Motoko's later `perform` message. This does not establish the cost, nor mean Rust's future is eagerly polled inside `spawn_migratory`. The read-only Reactor review independently traces the Motoko compiler's `async` self-message lowering.

### Launch fairness differs independently

Motoko's scheduler exits a driver's batch when `#Launch`/prepared launch is encountered, runs that launcher, then republishes the driver ([Scheduler.mo:300](/srv/shared/code/reactor/src/Scheduler.mo:300), [line 316](/srv/shared/code/reactor/src/Scheduler.mo:316)). Rust's scheduler executes up to 32 `Driver::step` calls without distinguishing a launch ([scheduler.rs:369](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-reactor/src/scheduler.rs:369)); Takt's driver spawns owned work and returns readiness, so one driver can reserve/queue several native launches before rotation. Callback permit limits remain present. The difference concerns ordering, batching, and where work is charged, rather than unlimited calls.

### Timer0 and continuations are coalesced in both implementations

Motoko uses one immediate Timer0 wake, separately tracks the earliest deadline, and prevents another immediate controller while pumping/continuing ([Scheduler.mo:239](/srv/shared/code/reactor/src/Scheduler.mo:239)). On budget exhaustion, one controller awaits one fresh local async message at a time ([line 327](/srv/shared/code/reactor/src/Scheduler.mo:327)).

Rust likewise coalesces a zero-duration timer and earliest-deadline timer ([ic.rs:107](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-reactor/src/ic.rs:107)). Its continuation is a bounded self-call to `reactor_turn` ([line 160](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-reactor/src/ic.rs:160)); finalization clears `continuing` and refreshes/rearms the controller ([line 179](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-reactor/src/ic.rs:179)). Neither design intentionally schedules a fresh Timer0 for each workflow node. Rust's timers/executor can introduce additional dispatch machinery around that logical wake; exact IC message counts belong in the runtime profile, not an estimate from the word `async` alone.

### Current priority patch versus measured baseline

The frozen native baseline prioritized ordinary local-ready work before prepared effects. Current `run_one` chooses an eligible native/coordinated launch before local-ready work, alternating the two launch lanes and preserving local progress when capacity prevents a launch ([engine.rs:1236](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/engine.rs:1236)). This matches the source's calls-before-ready rule ([Engine.mo:884](/srv/shared/code/takt/src/Engine.mo:884)). The already-completed guarded candidate contains this correction only. It does not change outer completion/deadline ordering, launch message boundaries, or Reactor readiness reconciliation.

## Inspection and migration coverage

The generated Rust definition has a build-time fingerprint ([emit.rs:435](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt-generator/src/emit.rs:435)); startup checks it. Typed migration preflights destination bounds, physical-call quiescence, compiled definition identity, active node rules, unresolved event/external addresses, and carried retry/safety/transport policy before allocating destination state ([migration.rs:499](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/migration.rs:499), [line 629](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/migration.rs:629)). This is substantial machinery, not an untyped schema reinterpretation. Source migration likewise prohibits detaching live physical calls ([Migration.mo:764](/srv/shared/code/takt/src/Migration.mo:764)).

However, Rust stores a signature rather than the old graph descriptor. Snapshot chooses `profile.graph()` using only the numeric version ([inspector/mod.rs:306](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/inspector/mod.rs:306)). A same-version changed definition can therefore display today's graph as if it described yesterday's blocked execution. Motoko stores the saved graph and uses it for snapshot projection ([Inspection.mo:119](/srv/shared/code/takt/src/Inspection.mo:119)).

The Rust Inspector honestly marks tracing partial and returns empty historical visits, active visit IDs, and progress ([inspector/mod.rs:278](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/inspector/mod.rs:278)). Revision listing contains only the current revision; archive pages are empty ([line 340](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/inspector/mod.rs:340)). Compact history lacks historical payloads, instruction scopes, selected-edge detail, and full visit metadata ([line 362](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/inspector/mod.rs:362)).

Migration currently copies the bounded compact history into the new engine and retains its trace generation ([migration.rs:886](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/migration.rs:886)). Motoko starts a new debug session and preserves only bounded redacted old revision archives ([Migration.mo:383](/srv/shared/code/takt/src/Migration.mo:383), [line 761](/srv/shared/code/takt/src/Migration.mo:761)). Full trace/archive parity remains unfinished. It must not be presented as already ported or filled with invented observations.

## Application wiring and equivalence limits

Fourcans binds one Reactor scheduler, one Reactor instance, one Rechain runtime, one Coordinator, and one shared Takt runtime for all seven typed engine memories ([root/mod.rs:21](/srv/shared/code/icrustmem/rrt/bench/fourcans/src/root/mod.rs:21), [flows/mod.rs:59](/srv/shared/code/icrustmem/rrt/bench/fourcans/src/flows/mod.rs:59)). JSON generation binds app-owned `memory/v1`, Rules, and Operations at build time rather than discovering string-keyed handlers at runtime ([workflows/build.rs:1](/srv/shared/code/icrustmem/rrt/bench/fourcans/src/workflows/build.rs:1)). Child receive/admit uses the shared Coordinator and generated receiver; there is no host-maintained child launch queue ([flows/mod.rs:229](/srv/shared/code/icrustmem/rrt/bench/fourcans/src/flows/mod.rs:229)). Source and Rust receiver implementations subscribe before child admission and undo the subscription on rejection ([ReactorCoordination.mo:50](/srv/shared/code/takt/src/adapters/ReactorCoordination.mo:50), [coordination.rs:201](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/coordination.rs:201)).

Ordinary local effects and their workflow result remain synchronous within a Store write scope; no scoped view crosses an await. Native async replies and early-reply handlers use fresh scopes, with physical leases released only when the handler exits ([driver.rs:243](/srv/shared/code/icrustmem/rrt/crates/cdk-rsx-takt/src/driver.rs:243)); source intentionally keeps physical capacity occupied through awaits after an early reply ([Engine.mo:769](/srv/shared/code/takt/src/Engine.mo:769)). These shared invariants should survive performance changes.

A deliberate extra bound exists: Fourcans supplies `inline_steps = 32` to each admission ([flows/mod.rs:159](/srv/shared/code/icrustmem/rrt/bench/fourcans/src/flows/mod.rs:159)); Chat does likewise in `rrt/examples/chat/src/workflows/send/mod.rs:116`. Motoko delegates inline progression to the shared instruction budget without this per-admission step cap ([Runtime.mo:152](/srv/shared/code/takt/src/Runtime.mo:152)). Long local-only prefixes can be deferred earlier in Rust. The simple Local workflow is shorter than that cap; this is not evidence that the cap explains the heavy benchmark result.

The existing heavy benchmark controls use the same seven JSON graphs, topology, ingress history, 500M whole-message soft budget, and disabled workflow tracing. Both native cases completed the expected 180,000 logical endpoint deliveries, 594,000 graph visits, and 27,600 blocks; those are previously recorded benchmark results, not new audit measurements. Matching totals prove the tested successful workload, not full timeout/recovery/inspection equivalence. Both source and RSX entry/runtime overhead consume that shared instruction budget, so equal budget is not equal useful commands per turn. Missing trace machinery cannot explain tracing-off slowdown. See [the benchmark context](../ic-and-benchmarks.md) and the root comparison report for exact denominators and run artifacts.

The financial token/NFT examples are a separate incomplete qualification lane. Native token and staged NFT work does not establish passage of the original financial IC suite; staged NFT builds/tests were paused for this review. A generated/compiled graph is not equivalent to an executed recovery test. Preserve that distinction when describing the overall port as complete.

## Recommended order after this review

First protect event acceptance and compatibility gates, then preserve unresolved durable addresses across every safety class, then align deadline/completion ordering. Exercise each with targeted actual lifecycle regressions before claiming equivalence. Separately use the requested profile to account for scheduler commands, deferred first polls, timer/self-call messages, and final wrapper/runtime instructions. Decide launch fairness and message-boundary changes from those results rather than assuming an `async` wrapper is free or that every launch needs another message. Complete old-graph/trace/archive support as its own functional task; do not mix it into an unmeasured throughput patch.
