# Coordinated admission starts before the timer in Motoko

This is a read-only source finding. No corrected-runtime performance result is
claimed. Existing artifacts, raw results and workload settings remain unchanged.

The measured Motoko Takt source `b7d42910:src/Engine.mo:578–587` saves the prepared
coordinated task, then invokes `startCall` synchronously if logical capacity is
available and the older coordinated-call FIFO is empty. `startCall` (781 onward)
increments the attempt, installs its deadline/logical accounting, then calls
`remote.start`, saves the returned address and registers its watcher. The Reactor
adapter queues the exact prepared bytes synchronously. This is not an IC send or
a physical permit acquisition inside admission; transport sends remain scheduled.

Selected HRRT `e32d5e29` instead sets `Phase::QueuedCall` for every `Step::Remote`
(`hrrt/crates/hrrt-takt/src/engine.rs:930–948`). Admission processes only its ready
queue. The first ordinary Reactor request is created later by
`WorkflowHost.step → engine.run_one → launch_reactor` (`driver.rs:346–370`).
Selected persistent RRT has the same structure at
`rrt/crates/cdk-rsx-takt/src/engine.rs:1134–1151` and the `reactor_workflow!` driver.

The saved first-round inventory supports this earlier boundary. The rejected
HRRT inline-priority experiment restores Motoko's 5,920 completed visits and
40 blocks, but transport backlog is 40 versus Motoko's 5,840. For 600 roots,
40 weighted heavy mixes contain 480 fan-outs, 40 relays and 40 children. The
initial queued-frame model is 480 × 12 fan-out requests + 40 first relay hops +
40 child schedules = 5,840. HRRT queues the child schedules synchronously, while
the other 5,800 coordinated requests remain in Takt's internal call queue. This
is source/workload inference, not a saved per-frame trace.

The old send-counter interpretation is too strong
------------------------------------------------

HRRT increments `metrics.sent_batches` in synchronous `prepare_exchange`
(`hrrt-reactor/src/transport.rs:1326`), before spawning or encoding the call.
Motoko increments `sentBatches` inside ordinary-async `exchange`
(`n-reactor/Transport.mo:377–387`). The saved first increases at rounds 3 and 2
are therefore different counter-publication points, not identical physical IC
send timestamps. Both Rust selected and rejected-priority runs have zero
`reactor_turn` entries across the entire heavy workload, so the serial budget
continuation cannot explain their initial delay.

The saved round series has first processed endpoints at Motoko round 4 versus
HRRT round 5. Those are completed application handlers, not the first peer entry
or durable acceptance. Per-round `reactor_receive` entry counts, received batches
and accepted-frame counts were not serialized; only complete-run entry totals
and final per-canister metrics remain. The earliest actual receive/accept round
cannot be reconstructed. A future already-authorized run could retain the
existing sampled `receivedBatches` and `acceptedFrames` fields without extra
queries or ticks; no new probe was run here.

Both timer paths already contain self-calls
------------------------------------------

Rust zero-delay registration arms the global timer. The timer dispatcher invokes
`<cdk-rsx internal> timer_executor`; its comment explicitly explains trap isolation
and reliable dispatcher rescheduling (`cdk-rsx-timers/src/global_timer.rs:141`).
The executor wrapper polls the protected pump and migratory sends in that same
IC entry (`cdk-rsx-executor/src/machinery.rs:100–108,225–274`). Spawning itself
adds no fresh message. The Reactor pump's further `reactor_turn` call is used
only for an immediate continuation; it was absent in the measured HRRT runs.

Motoko's default timer invokes ordinary-async `@timer_helper`, then an async job
whose `await* pump` is local continuation work. The measured plain Wasm
`0d0c398b486645575f8488725fe9db16cf1cf1943bdb66f49a4827e4e6a6a8de`
directly confirms `canister_global_timer → timer_exp → @timer_helper`, with the
helper issuing `ic0.call_new`, cleanup registration and `call_perform`. Its
returning-entry observer preserves the original bodies. The neighboring compiler
`b93f048c` explains ordinary Fut → SelfCallE and async* → local continuation;
its source is structural evidence, not a claim that it is measured compiler
`9f6ebeedc`. A small measured-Wasm timer excerpt is retained outside the tree at
`rrt/tmp/perf-round8/critical-path-review/motoko-measured-timer-excerpt.wat`.

Removing the SDK isolation boundary would change failure/rearming behavior and
is not justified by these counters. No IC rule requires an additional Rust-only
boundary; timers and self-calls have no language-specific replica preference.
The actionable mismatch is earlier synchronous coordinated request publication.

Correction boundary
-------------------

An isolated correction should share the normal attempt/deadline/logical-start
helper, run only for a newly prepared Reactor request with capacity and no older
coordinated FIFO, and save exact request/identity before queuing transport bytes.
Use the existing current Access for RRT. It must not reopen a root, retain a Store
or heap loan through a callback, await, spawn arbitrary handlers, consume a native
physical slot or bypass Reactor fairness/permits. Full capacity/older work remains
on the existing deferred path; unresolved identities remain attached, never
replaced. Both immediate and deferred failures use the same typed mapping.

The original note was source-only. The isolated correction now uses one
`start_call` helper per runtime for attempt, deadline, replay and logical/physical
accounting. Only newly prepared Reactor requests use the immediate path; saved
retries, handlers and native calls keep their existing queue path. Immediate
starts do not toggle the preference used when choosing between queued lanes.

Driver attachment registers its exact explicit error mapper, opaque Reactor
service and weak completion wake by namespace. The private transient binding uses
safe `Any` downcast only at coordinated launch, not persisted type discovery or a
catalog scan. HRRT's owned error type is now required to be `'static`. RRT clones
only the opaque service binding, then projects it through the existing Access;
neither a Store capability nor a raw address survives in the binding. Failed
attachment removes only its own wake-identified registration, allowing retry and
preserving a previous successful driver on duplicate startup.

Both paths use the same Reactor request implementation. A synchronous send error
is captured into the current admission-ready queue so its continuation can use
the remaining inline budget, matching Motoko's `inlineReady`. It does not pull
unrelated global-ready work into that budget. Ordinary deferred replies keep
their normal ready publication.

Focused native results are 51 HRRT and 75 RRT checks, including nine new parity
tests for each runtime: saved request/address, FIFO, engine/shared logical limits,
native physical accounting and queued-lane preference, typed immediate/deferred
errors, unresolved timeout identity, maintenance priority, current inline error
continuation and failed/duplicate startup. All four complete locked/offline
native/Wasm workspace metadata checks pass. The raw receipt is
`rrt/tmp/perf-round8/coordinated-native/focused-02/receipt.json`, with 922 unchanged
source inputs. `focused-01` preserves the first private-access compile failure;
no failing runtime behavior was hidden. No IC run or performance result is
claimed for this correction yet. The frozen main-based source keeps Wire; the
separate Candid comparison and region experiments are not included.
