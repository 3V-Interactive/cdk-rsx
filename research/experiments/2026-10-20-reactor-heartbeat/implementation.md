# Reactor heartbeat experiment

Frozen source: `d52a47897b58b1b2f4145ee74cdf679e31737c27`, based on
`d7a9489ced517ca1ec182608052c96e9138d08a8`. The isolated branch is
`experiment/reactor-heartbeat-1500m`; production main is unchanged. This tests
the user's requested heartbeat producer with the existing scheduler configured
to a **1,500,000,000 instruction soft cutoff**. Heavy16 inputs, workflow graphs,
admission settings, persistent layouts and transport protocol are unchanged.

`rrt/crates/cdk-rsx-reactor/src/ic.rs` replaces the controller's immediate and
deadline timers, generation/backoff future, self-call continuation and
`reactor_turn` endpoint with one synchronous `canister_heartbeat` entry. Each
eligible heartbeat runs the shared scheduler at most once. It uses the existing
configured budget and whole-entry Counter0; there is no new allowance per driver.
A command and SDK executor-exit polling can exceed that cooperative cutoff.
Heartbeat eligibility follows IC round/task scheduling, not a fixed one-second
interval or a promise of an invocation in every busy round.

The controller caches the scheduler's next immediate/deadline plan. Notifications
set its immediate bit while preserving its deadline. An empty plan does not read
the clock, access Store or poll driver readiness; a future deadline only checks
time. A successful turn publishes its next plan before the SDK executor context
exits. Outgoing task polls and later callbacks can therefore mark new work pending
without having that notification overwritten. The existing weak wake routing
avoids an ownership cycle.

Scheduler selection, priorities, driver batching, physical permits, prepared
packet ownership, ACK limits and ExchangeGuard behavior are unchanged. The
receive and complete TransportDriver/ExchangeGuard source blocks match the base.
Outgoing async calls still poll through the SDK executor, with no Store loan
held across await. Store maintenance remains a shared scheduler driver. The
Reactor crate and RRT workspace no longer declare the unused timer dependency;
unrelated SDK timer facilities are untouched.

There is no controller continuation lock to strand after a trap. IC rollback
restores the pre-heartbeat scheduler, Store and cached plan; a later eligible
heartbeat can retry. This is a source argument, not actual heartbeat trap or KEEP
qualification. A host returned-error test checks scheduler turn release and the
unchanged cached plan; native unwinding does not simulate IC rollback.

Fourcans keeps its existing public diagnostics shape. Its `immediateArmed`
aggregate means `heartbeat_pending || pumping` in this experiment, including
dirty notifications that `scheduler.stats().ready` has not reconciled yet.
Removed timer and continuation flags are false. A future deadline alone is not
reported as immediate work. This avoids declaring completion before a pending
heartbeat publishes readiness.

The branch is scoped to the generated Reactor host and Heavy16 Fourcans. It is
not a general SDK/API promotion: unrelated Chat diagnostic consumers and the
manual Reactor probe have not been converted to this experiment's controller.
The canonical Heavy16 artifact must contain `canister_heartbeat` and lack
`canister_update reactor_turn`. Measure all heartbeat entries, including idle
ones and executor-exit polling, through the normal completion/maintenance tail.

Focused native release checks passed: **42 unit tests, one native composition
test and two compile-fail docs**, in 43.84 seconds. The five heartbeat cases cover
the cold path, cached deadline, budget yield across entries, post-turn dirty
notification and returned-error plan. All 474 guarded source inputs were
unchanged. The only subsequent edit removed the unused workspace dependency
alias; Rust source, lockfile and resolved dependencies remained unchanged.
Full SDK/RRT locked offline metadata passed for native and wasm64 afterward.
Native receipts and logs are archived under [build/native/](build/native).
The fresh canonical Wasm build and complete Heavy16 run passed, with source
inputs unchanged. The matched run saved 0.80% total instructions but took 6.15%
more simulated time; see the [results and scope](README.md). This remains an
isolated experiment, without a new actual heartbeat trap or KEEP-upgrade gate.
