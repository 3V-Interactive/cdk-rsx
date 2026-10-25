# Reactor scheduler limits and counter semantics

This audit describes source behavior at Reactor commit
`be86e32e6638a2eee7439dfd4a889b654ac651ee`, in `src/Scheduler.mo` and
`src/memory/v1.mo`, and the current Rust port. These are transient runtime
statistics, rebuilt from zero after a canister upgrade. Persisted transport
queues and settings remain in the attached Reactor `memory/v1.rs` contract.
A statistics query must not create a scheduling turn, sample root-backed drivers,
or claim an unsupported counter is zero.

## Limits

Source defaults are a whole-message soft instruction budget of 1,000,000,000,
40 callback units, 4 units reserved for Control, 64 frames per transport batch,
1,900,000 estimated batch bytes, a 10,000 ms bounded call timeout, and retries
from 1,000 ms up to 60,000 ms. Rust's saved defaults match these numbers.
Throughput benchmark constructors deliberately override them; their explicit
settings, including the 500,000,000-instruction heavy benchmark budget, must be
compared separately from library defaults.

Every driver batch is at most 32 commands, followed by reconciliation/rotation.
The whole pump continues until no eligible work remains or the message counter
reaches the budget. The counter is `performanceCounter(0)` /
`performance_counter(0)`, not a timer reset at turn entry. One bounded command
can overshoot the soft budget; this scheduler cannot preempt arbitrary Rust or
Motoko code inside a command. An IC instruction trap rolls the message back.
Native handlers reserve two shared callback units on launch, as in Takt's source;
this launch policy does not prove arbitrary user handler code makes at most two
parallel calls. Extra parallel effects need the shared budget.

## Exact source statistics

| Field | Source definition | Rust status before fuller instrumentation |
|---|---|---|
| `drivers` | Live entries in the transient registry, including blocked/idle entries. | Available. |
| `ready` | Sum of driver backlog **only for currently queued entries**. It is neither number of drivers nor all durable outstanding work. | Available from published readiness snapshots; no driver callbacks in query. |
| `callbackUnits` | Weight of all currently held physical permits. | Available. |
| `permits` | Number of live permits, irrespective of weight. | Available. |
| `immediateArmed` | `(immediate timer exists ? 1 : 0) + (serial controller continuing ? 1 : 0)`. Pumping is covered by that controller in source. | Actual controller flags available separately; consumers must not invent zero. Existing benchmark drain combines immediate/pumping/continuing as a boolean condition. |
| `deadline` | Timestamp of the **actually installed** future timer, not merely the scheduler index's earliest key. | Actual timestamp exists in controller; public diagnostics currently expose only whether armed. |
| `turns` | Increment once on entry to an accepted pump turn, including a turn doing no work. Reentrant rejected turns do not count. | Available. |
| `steps` | Completed scheduled commands, including actual launch commands. Inline steps are separate. | Available. |
| `inlineRuns` | Increment once for an accepted inline invocation, even if it executes zero commands. Reentrant calls return before increment. | Not yet counted. |
| `inlineSteps` | Successfully completed inline commands. | Not yet counted. |
| `immediateArms` | Increment on a newly installed immediate timer **and each serial fresh-message continuation send**. Repeated coalesced wake requests do not increment. | Not yet counted. |
| `deadlineArms` | Increment on each new future timer registration; retaining the same timestamp does not increment. Canceling alone does not increment. | Not yet counted. |
| `instructionYields` | Pump stops with queued work and whole-message counter at/above budget, or inline execution encounters its budget before its next command. Empty queues alone do not increment. | Available. |
| `instructionBudget` | Current configured soft budget, source allows a positive runtime setter. | Current value available through scheduler accessor; no source-style setter yet. |
| `emptyTurns` | Accepted pump turns that completed zero commands; excludes inline runs. | Not yet counted. |

Source increment sites are `Scheduler.mo:256,276,283,311–324,336,376–384`;
its final projection is at lines 411–416. Source `immediateArmed` is intentionally
a small count, not a lifetime counter and not a sum of all timer objects owned
by unrelated libraries.

## Implementation plan after the lifecycle artifact freeze

Add missing inline/empty counters to Scheduler's transient Core and increment at
the exact control-flow boundaries above. Add immediate/deadline arm counters and
the installed deadline timestamp to the IC controller projection. Build the
source-shaped status DTO from these truthful snapshots, with Candid `nat` counts
and `opt int` deadline. Native scheduler tests can assert inline and empty-turn
counts; IC tests must exercise real timer installation, coalescing, continuation
and upgrade reset before reporting the controller counters as qualified.

These counters are constant-time increments and do not alter persistent layout,
queue fairness, instruction-budget policy or handler lifetimes. Keep the richer
optional `instruction-profile` attribution separate: phase counters are nested,
feature-gated diagnostics, not replacements for source scheduler statistics.
