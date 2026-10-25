# IC message finalization feasibility, 2026-10-18

An SDK-owned finalization hook around each returning Wasm entry is feasible.
It can combine touched disposal candidates across multiple synchronous
`root::with` scopes without keeping a Store borrow, view or guard across await.
This is a design proposal, not implemented behavior or a measured speedup.
The narrower retirement change and the larger ownership-delta cancellation
change require different proofs.

The current contract explicitly retires unattached candidates at each write
scope. Moving that boundary to the enclosing IC message is an intentional SDK
API change: a detached disposable handle can be reattached in a later scope of
the same message. User authorization permits runtime API redesign, but RRT's
Motoko behavior, ownership safety, recovery, admission, size and timing limits
still have to hold. No change should be described as transparent to every
current Store caller.

## Current work and where it occurs

`Store::write` creates fresh Write caches and a `pending_disposals` set, executes
the closure, then calls `finalize_disposals` before returning
([storage.rs](../../ver1/crates/cdk-rsx-store/src/storage.rs), `write`,
`finalize_disposals`). Creation under an actor root marks new resources as
eligible for disposal and queues their identity. Releasing the final incoming
edge also queues a disposable target. Finalization rechecks each touched
identity and retires it only if it is still active, disposable and unreferenced.
It does not traverse descendants. Actual physical reclamation is separate,
bounded work over retired resources.

`Actor::update` and trusted `Module::update` each perform `reclaim_step(8)` before
application work. Consequently, a scheduler callback that enters the root many
times pays for multiple scope setups, finalization passes and reclamation
prepasses. Native `Actor::reclaim` and generated `root::reclaim` instead run their
explicit budget without the automatic prepass. A zero explicit budget reports
the finalized retirement queue; its public meaning must remain precise.

Retain/release operations are not currently delayed until finalization. They
immediately edit counted edges, incoming reverse links, inbound counts,
resource revisions, and sometimes allocation/index metadata
([graph.rs](../../ver1/crates/cdk-rsx-store/src/storage/graph.rs),
`retain_resource`, `remove_edge`). An empty finalization set therefore does not
mean ownership work was absent. Simply moving the finalization call cannot
remove all measured ownership traffic. The fine heavy profile identifies global
ownership and reclamation costs, but does not show which operations can cancel
within a message or assign all those costs to a scheduler.

## Required SDK entry coverage

| Entry | Current execution path | Required finalization placement |
| --- | --- | --- |
| Ordinary synchronous update | Generated wrapper → tracking executor → user body/encoded reply → `poll_all` → method cleanup | After all executor cleanup, before wrapper return |
| Async update, initial entry | Wrapper spawns protected future; executor polls until ready tasks are exhausted, including a possible pending remote call | At the end of this entry even if the original async method is still pending |
| SDK reply/reject callback | FFI callback updates CallFuture state and wakes task → callback executor → `poll_all` → method cleanup | Around the complete FFI callback; do not wait for the async method to finish |
| Global timer | Timer library's raw exported entry → tracking executor; enqueues timer self-calls | Before its raw export returns |
| Timer executor/self-call | Raw exported timer executor → tracking executor → timer futures → method cleanup | Before that raw export returns |
| Timer scope reply/reject callback | Timer callback updates permit/task bookkeeping → callback executor and task polling | Around the complete FFI callback |
| SDK callback cleanup after trap | Raw cleanup callback → trap recovery context → task/waker destructors and cancellations | Fresh cleanup execution boundary; flush cleanup mutations before return |
| Timer scope cleanup after trap | Raw cleanup → recovery context → timer capture destruction and task cancellation | Fresh cleanup execution boundary, including user destructors |
| Heartbeat / low-memory hook | Ordinary endpoint macro chooses state-persistent executor context | Same complete returning-entry boundary |
| Init and post-upgrade | Root macro directly initializes/opens, installs/upgrades, binds, drops Store and restores runtime; bypasses executor entry | Explicit lifecycle integration before successful export return |
| Pre-upgrade | Root macro directly checks Store lease and executor/callback quiescence | Reject residual message-local debt or flush it before the quiescence assertion; never carry it through startup |
| Query / composite query / inspect | Query executor fence remains active through polling, task cancellation and query callbacks | Never publish persistent finalization; any query-side cache state must be disposable or rolled back |
| Wasm start / unsupported handwritten export | Outside the generated root and ordinary entry wrappers | No deferred mutation before root installation; an author-provided raw export must use the SDK boundary explicitly |

The sources are
[executor machinery](../../ver1/crates/cdk-rsx-executor/src/machinery.rs),
[endpoint wrapper generation](../../ver1/crates/cdk-rsx-macros/src/export.rs),
[raw root lifecycle generation](../../ver1/crates/cdk-rsx-macros/src/root.rs),
[SDK callbacks](../../ver1/crates/cdk-rsx/src/call.rs),
[global timer and timer callbacks](../../ver1/crates/cdk-rsx-timers/src/global_timer.rs),
and [timer executor](../../ver1/crates/cdk-rsx-timers/src/timer_executor.rs).

`poll_all` is not the last possible source of user code. After polling,
`enter_current_method` drops the MethodHandle and may cancel and destroy
protected tasks whose method has no live handles. Timer cancellation also drops
user captures. The finalizer must cover those destructors. Conversely,
MethodHandle lifetime is too broad: an outstanding IC call preserves it across
multiple distinct message executions. A low-level executor hook must also be
checked against local destructors in each FFI wrapper after the context helper
returns; a wrapper-level guard makes that coverage explicit.

## IC rollback and await boundaries

The IC's ordinary returning-entry result publishes the resulting Wasm state and
outgoing calls together. On a callback trap, the specification starts cleanup
from the callback's original Wasm state, not the failed callback's intermediate
state. Cleanup itself can also trap. A normal-return finalizer is therefore
part of the same rollback unit as the work it follows; do not emulate an undo
journal or try to run a Rust destructor after an IC trap.
[IC abstract behavior, callback and system-task execution](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/).

`call_on_cleanup` only handles a reply/reject callback that trapped. It is not a
universal end-of-update hook, and runs with a restricted System API. The SDK
must arrange a normal-return hook itself and treat cleanup as a separate entry.
[IC System API, call_on_cleanup](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#inter-canister-method-calls).

A Rust await can complete synchronously without a new IC message. Conversely,
a pending remote await returns from the current entry and later resumes in a
callback. Finalization must follow the actual entry return, not the syntax of
every await and not the completion of the entire async Rust future.
[Message execution properties](https://docs.internetcomputer.org/references/message-execution-properties/).

For the measured PocketIC16 release, pinned Wasm memory-tracking charges consume
Counter0 instructions inline. Any finalizer remains metered in the same entry,
after whatever work preceded it. The existing whole-entry observer includes it
if it returns successfully. Deferral is not a way to move real work outside the
instruction total or turn cycle debit into an instruction allowance. The pinned
replica source and tracking boundary are recorded in
[pinned-counter-scope.json](instruction-profile/2026-10-18/pinned-counter-scope.json).

## Conditions for a sound implementation

A message-local ownership frame must contain only owned IDs, scalar metadata and
bounded runtime bookkeeping. Each synchronous root access still releases its
Store lease, Write borrow, collection view and guards before any outbound call
or await. Flush the frame before the current entry returns, including when user
code has already called `msg_reply`. A finalizer failure traps that whole entry;
a prior reply call does not grant a second independent commit boundary.

The frame must be empty at every externally interleavable boundary. Rolled-back
heap/TLS state naturally returns to the previous successful boundary on trap;
cleanup then creates its own empty frame. Nothing may use a successful callback's
transient frame from a prior entry, or leave a live frame across a keep-memory
upgrade. Query fences and upgrade quiescence checks must cover it explicitly.

Access still checks Store identity, owner, resource serial/generation, active
state, storage placement and allocation identity. Retired or reused IDs never
become valid through a cache hit. If death moves to message return, a handle to
an unattached but not yet retired object remains usable only during that same
message, and a transient Rust handle still does not keep it alive afterward.
Explicit retirement, disposal, collection clearing, raw constructor BirthWrite
checks, and subsequent reads/reclaim calls need one coherent new contract.
The SDK lane identified the scope-death test
`unattached_values_are_finalized_at_every_write_boundary` in its current
`reused_admissions.rs` candidate; that test and the whitepaper currently encode
the old boundary. Replace their expectations with the intentional new contract,
not an alternate compatibility implementation.

Narrow retirement deferral can keep retain/release and graph validation eager,
then deduplicate candidate checks over a message. Ownership-delta cancellation
requires more: all reads of effective inbound counts, edge membership, incoming
lists, revisions, cycle/depth proofs, stale access, reclaims and publication
checks must see the effective graph including unflushed deltas. Canceling a
release followed by a retain is only valid if no intervening operation depends
on the detached state, revision, capacity or failure. Count/depth overflow and
edge limits cannot be checked only on a favorable net sum if an intermediate
operation would otherwise violate the chosen contract. Arbitrary unranked graph
cycle checks make a general overlay more demanding than a typed ranked-cell
fast path. Keep pure type/rank proofs at build time and retain dynamic identity
checks.

Do not replace eight reclaim units per scope with eight per message and assume
progress is unchanged. That reduces maintenance by the number of scopes and
can grow physical garbage under continuous churn. Accumulate an explicit
bounded debt or choose and prove another progress rule. Deferred buffers and
reclaim debt also need count/byte bounds; delaying frees can raise peak memory
or change allocation/admission outcomes. A demand flush before an existing
capacity check may be necessary. It must not evict live work, change application
limits or hide a new quota rejection. Explicit bounded maintenance still
reports its complete post-finalization state.

Scheduler budgets must account for pending finalizer work. Packing many steps
under a body counter and then appending an unbounded finalizer can overrun the
IC message limit, alter yield behavior or trap. Use a bounded finalizer and
account for its debt at existing budget checkpoints. Keep configured admission,
callback and instruction limits unchanged. No IC round-budget/cycle-budget
conversion is justified by this design.

## Recommended experiment boundary

First measure a shared message candidate set with eager graph writes and
unchanged effective reclamation progress. This directly tests whether repeated
scope setup/finalization is worth removing. Then separately measure a proven
ranked immutable-value ownership fast path or coherent effective-graph overlay;
do not attribute all release/retain/reclaim savings to moving one function.
Keep native host execution boundaries explicit so rollback tests simulate the
same unit as a Wasm message rather than treating each root scope as a transaction.

Before promotion, qualify actual wasm64 sequential-root detach/reattach,
unattached-root retirement, shared alias survival, stale/reused handles,
destructor-created candidates, query/callback fences, a remote await with an
interleaving update, callback trap plus cleanup mutation/trap, failed
`call_perform`, timer cancellation, KEEP upgrade/quiescence, mixed retained and
stable resources, and bounded churn at the unchanged limits. The existing
lifecycle fixtures can be extended rather than rerunning unrelated heavy proofs
for every intermediate design. Use the short exact-work screen to select a
candidate, then the unchanged full heavy/Chat and broad SDK regression gates.
