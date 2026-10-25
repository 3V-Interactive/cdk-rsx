# Measuring asynchronous workload instructions

Ordinary matched Chat and Fourcans artifacts report Rust instruction totals as
unavailable. They separately report simulated-time completion, exact logical
deliveries and physical batches, observed cycle-balance debits, and management
memory snapshots where collected. None of those is an instruction count.

The existing `bench/four-way/instrument` benchmark tool appends wrappers around
selected `canister_update` exports. It reads `performance_counter(0)` after the
original wrapper returns, accumulating totals in new Wasm globals. Its validation
preserves original function bodies, imports, memory, function tables and custom
sections. This includes request decoding, application work, response encoding
and synchronous cleanup, plus small observer overhead. It does not include
native scheduler-only round accounting or work lost to traps.

The separate RRT diagnostic observer now extends this approach to all update
exports, `canister_global_timer`, and the exact four SDK reply/reject/cleanup
callback functions in the measured Wasm. Its receipt pins actual table-slot
mappings; wrappers are appended without changing original function bodies. The
counter sample comes after the original entry returns, including the executor's
synchronous polling tail. A diagnostic counter query is added to both the Wasm
Candid metadata and generated interface, and normal SDK inspection/Candid checks
pass. This is a separate artifact under `rrt/tmp/instruction-profile`, with
source/build/observer receipts, rather than a production SDK instrumentation
feature.

The returning-entry total covers complete successful update/timer/callback
executions, with small observer overhead, excluding its post-sample bookkeeping
and replica-only round accounting. A trapped entry never reaches its sample and
rolls its observer state back. Cleanup observes only the cleanup execution; it
does not recover the failed callback's missing cost. Accordingly the qualified
workloads require zero traps and zero cleanup calls, and establish callback-tail
closure by matching peer/self-call counts to returned callbacks. Broader negative
callback/trap/cleanup cases remain separate qualification work. The original
collection tool's update-export-only total retains its narrower scope.

The exact 600-delivery and full 180,000-delivery Fourcans heavy workloads have
qualified observer-only and fine-span results. Fine probes perturb instruction
totals and, at full load, scheduling/batching; their globally disjoint exclusive
rows are diagnostic attribution. Ordinary and observer-only artifacts retain the
throughput comparison. See the [measured results and pinned evidence](instruction-profile/results-2026-10-18.md).
A matching Motoko outer observer is now qualified on the exact small and full
heavy workloads. It uses the same end-of-original-Wasm Counter0 boundary, with
an exhaustive audit of compiler callback callsites/table slots and closed
successful callback tails. The full Motoko total is 192,093,730,828 instructions;
its unchanged 54-round/1,317-batch schedule and 0.002012% cycle perturbation are
pinned in the [matched control receipt](instruction-profile/2026-10-18/motoko-outer-8-receipt.json).
RTS counters remain separate fields; they are not substituted for this common
observer boundary.

`canister_status.query_stats` is not an alternative: those fields describe
queries and delayed epoch aggregates, not the updates and callbacks in these
workloads. Cycle charging cannot safely be inverted into instructions.

## Opt-in body attribution

The `instruction-profile` diagnostic feature now adds a read-only
`instruction_profile` query to the Rust applications. It reports cumulative
runtime counters for root-scope entry/body/exit and selected Reactor/Takt phases.
The counter state is transient and resets when the runtime is rebuilt. These
are synchronous `performance_counter(0)` intervals within individual executions;
no timer spans an `await`. Successful counter updates persist between calls,
while a trapping execution rolls them back with its other memory changes.

The shared runners detect the generated query only in diagnostic artifacts and
read snapshots before and after workload, asserting that queries add no simulated
rounds. Ordinary artifacts issue no profile queries. The result preserves raw
snapshots and count/instruction deltas. A cumulative maximum is not subtracted
or called an interval maximum. Nested operation bodies and phases overlap, so
their totals must not be summed into whole-message or workload instructions.
Wrapper decoding/reply, uninstrumented callbacks and runtime work remain partly
outside these probes. Probe overhead also makes these separate diagnostic builds,
not replacements for uninstrumented throughput comparisons.

For optional async-handler tracing, measure each synchronous `Future::poll`
segment separately with counter0 and sum only those disjoint deltas. The local
IC implementation's `message_instructions_executed` adds instructions consumed
before the current DTS slice, so pausing/resuming a slice does not reset this
message counter. A later callback is a different execution: never subtract its
counter from a start saved before an `await`. The linker charges for the
performance-counter syscall before reading it, so segment probes have overhead.
Callback decoding/wakeup, executor bookkeeping outside `poll`, and root
publication after the measured body remain outside this measurement. Nested
instrumented futures must not be summed twice. A trap cannot yield an ending
sample and rolls back counter changes from that execution; earlier committed
segment samples can survive, but the terminal segment must be marked missing.

Primary code inspected in local IC revision
`60344996b38c27481445fb45b8f4372cb2673768`:
`rs/interfaces/src/execution_environment.rs` (`PerformanceCounterType`),
`rs/embedders/src/wasmtime_embedder/system_api.rs`
(`message_instructions_executed`, `ic0_performance_counter`), and
`rs/embedders/src/wasmtime_embedder/linker.rs` (the `performance_counter` import).
RSX executes each poll synchronously in
`ver1/crates/cdk-rsx-executor/src/machinery.rs::poll_all`. This source audit
establishes the intended counter boundary; actual traced-artifact qualification
is separate from the uninstrumented benchmark results.

## Whole-message soft budgets

The fresh Motoko Fourcans source suite on PocketIC 16 passed thirteen of fourteen
checks. Its original reduced-budget test sets an absolute instruction ceiling
of 1,000,000. On this replica, the scheduler's timer execution already exceeds
that ceiling before taking its first work item: the failed result contains
104,909 empty turns per canister, zero scheduler steps and ten queued admissions
per canister. Last-message mutator samples were approximately 1.38–1.54 million
instructions. The original failure and exact artifact/harness identity are in
`qualification/fourcans-motoko-source-correctness.json` and its compressed log.

This is an example of a soft budget needing to include execution entry and
memory-access costs, not merely the application loop. It must not be hidden by
changing the frozen source control or presented as a Rust regression. The
separate `bench/fourcans-rsx/bench/reduced-budget.mjs` test explicitly selects a
higher shared budget and retains the original workload and business assertions.

The fresh Motoko control progressed to 79 completed visits at 2M, then exhausted
the 100-round diagnostic limit. At the explicit 5M budget it passed all original
business assertions, completed 240 visits and drained in 23 rounds of 100 ms;
the four schedulers recorded 9, 5, 6 and 6 instruction yields. Both results are
preserved separately in `qualification/fourcans-reduced-budget*.json.gz`. Use
the explicit 5M setting for the matching Rust qualification; this does not make
the original 1M test pass.
