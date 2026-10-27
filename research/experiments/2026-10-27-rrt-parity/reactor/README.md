# Reactor reader recovery and IC/ACK source review

Date: 2026-10-27. Base Newstack `15b4a116`; SDK
`33f54b62b46a6693ff6e193a752e052eaa124884`. Source and tests were authored in an
isolated worktree. This lane ran no Cargo, compiler, TLC/TLAPS, PocketIC server
or benchmark. Execution and measurement belong to the shared root owner.
The [source receipt](source-review.json) hashes the inspected neighboring files,
including uncommitted source; Git HEAD alone does not identify those trees.

## Recovery change

An authorized frame requiring reader 2 is durably accepted by reader 1, advances
the stored sequence prefix and has no readiness entry. Previously, exact-reader
rebinding and full-inbox shutdown rejection left no supported recovery path.
Current Motoko `reactor/src/Transport.mo` reconstructs eligible receive indexes
using its installed generation without changing retained messages.

The Rust repair keeps the existing retained representation and adds one explicit
cold lifecycle:

1. The old host independently drains business work and calls
   `ReactorView::assert_reader_upgrade_ready`. Only unblocked future-reader inbox
   frames may remain. Physical calls, watches, completions, outgoing frames,
   subscriptions and publications still block this profile.
2. `ic::shutdown_for_reader_upgrade` detaches timers/controller only at that idle
   boundary. Ordinary `assert_drained` and `ic::shutdown` keep their strict policy.
3. New code binds the same or a greater reader generation and calls
   `ReactorView<Scope>::restore_reader(now)` once before starting the controller.
   It adds readiness only for frames newly supported since the saved reader
   floor, uses their original due times, and saves the new floor. Same-generation
   restoration is constant work; a lower installed generation rejects.

No readiness indexes are reset. Frame bytes, routes, origin, sequence, accepted
prefixes, blocked status, retry delays and other transport records are retained.
No per-frame processing guard, parser, runtime schema registry, alternate codec,
legacy adapter, memory version or migration was introduced. A reader bump is an
installed-capability promise and never makes a changed positional Wire schema
compatible. Existing routes must keep their exact schema while bytes remain live.

Native regressions in both RRT and RRts cover stored-prefix acknowledgement,
same-reader retention, promotion through generations 1→2→3, exact origin/body,
original due time, idempotent restoration/replay, downgrade rejection, and the
rejection of ready, blocked or addressed work at the narrow boundary. Authored
coverage is separate from a passing execution receipt.

The [two-image RRT fixture](../../../../rrt/tests/reader-upgrade-probe/README.md)
uses a real self Reactor exchange, keeps its exact packet for physical replay,
and deliberately traps after promotion during restoration. Its
[runner](../../../../rrt/tools/reader-upgrade-lifecycle.mjs) checks same-reader
KEEP, reader advancement, exact retained payload/operation, once-only handling,
accepted-cursor preservation, downgrade rollback and restored-controller rollback.
`node --check` and `git diff --check` passed during authoring. Full commands and
the qualification boundary are in the fixture README.

Fourcans was not changed. General pending remote workflows, active response
addresses, subscriptions or child migration remain outside this profile. The
fixture exercises RRT KEEP; native RRts coverage does not qualify Hylix KEEP.
No performance result is inferred from unchanged hot-path source. Matched
Heavy16 instructions, completed work, latency and memory remain required.

## Showtime improvements retained

Read-only review covered Showtime's `AGENTS.md`,
`models/rrt-adapter/ReactorAdapter.tla`, its proof and source-mapping notes,
the capacity kernels, physical-completion design, and the current runtime host.
Its HEAD is `2290693887cf462a89da3c644e3d6ed5ea281624`; `runtime/mod.rs` has
uncommitted integration changes, which the receipt records separately.

The adapter model keeps transport acknowledgement, receiver custody, application
commit, reverse ACK custody and application retirement as different frontiers.
Committed application effects own durable `ackOut` responsibility until the
reverse stream accepts it. Logical timeout does not release the physical permit;
failed callbacks do not undo receiver commits or authorize replacement bytes.
`DrainUpgrade` explicitly models necessary drain conditions rather than a
general pending-work upgrade. The rolling-debt model keeps debt on timeout and
separates it from recent-start pacing; its window envelope still requires the
stated physical-delivery assumptions. These are model and source statements,
not a new Rust/Store/replica refinement proof or a newly rerun model result.

Showtime's actual host now uses `PhysicalDisposition::retires_delivery_debt`
independently from Reactor's logical `finish_exchange` ACK path. An ordinary
reply with invalid ACK bytes can finish physical delivery while retained logical
frames still need retry. `SYS_UNKNOWN`, guard abandonment and cleanup remain
conservative for possible late request/callee work. Callback completion alone
does not discharge that stronger delivery-tail premise.

Current Newstack already contains this repair in both RRT and RRts, including
explicit cleanup provenance (`CallRejected::is_cleanup`), positive debt-retirement
classification and fresh Store frames on physical finish. The archived
[implementation report](../../2026-10-23-physical-completion/README.md) and
[independent source review](../../2026-10-23-showtime-physical-finish/source-review.md)
describe its original scope. This reader change leaves the classifier,
`Host::finish` disposition, ACK-prefix validation, retry bytes, callback permits,
guard drop and cleanup path unchanged. It adds no compatibility host shim.

## IC source review

Local `/srv/shared/ic` HEAD is
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The receipt records exact file
hashes. Its `system_state.rs` is modified with profiler events around output
request/response enqueue; the reviewed timeout and duplicate-response logic is
unchanged by that diff. This source checkout does not identify the binary used
for measurements. The root selected a separately frozen PocketIC executable;
its own SHA and result receipts must identify actual execution.

| Source boundary | Evidence and implication |
| --- | --- |
| `system_state.rs::time_out_callbacks` and `make_reject_response` | Expired best-effort callbacks enqueue a synthetic `SysUnknown`; this does not establish that the original request or callee work has ended. |
| `queues.rs::push_input` response branch | Duplicate best-effort responses are dropped when a response is already enqueued or its reservation has gone. A caller-visible timeout does not create a second later callback. |
| SDK `call.rs` dispatch ownership and cleanup | Nonzero `call_perform` keeps callback-environment ownership local; successful dispatch passes ownership to response/cleanup after rollback. Cleanup provenance is explicit and cannot be inferred from its placeholder code. |
| `execution/response.rs` cleanup flow | A failed response callback proceeds from the clean canister state into cleanup. Retained state and local physical bookkeeping must be interpreted at that rollback boundary. |
| `execution/upgrade.rs` stages 1–4 | The old program executes `pre_upgrade`; replacement code cannot retroactively make an old drain check pass. Selected memories survive KEEP, while the global timer is deactivated and needs reconstruction. |
| `execution/install_code.rs::InstallCodeHelper::new` and `finish_err` | Upgrade stages operate on a provisional clone. Failure returns the clean canister state, apart from specified accounting/log handling; the fixture tests rollback of reader promotion and transient teardown on the actual binary. |

The new cold profile does not assert that keeping Wasm memory makes arbitrary
old callbacks, Rust futures or service bindings restorable. It requires physical
drain, rebuilds transient services/controller, and leaves unresolved application
addresses outside its admitted scope. No SDK or neighboring repository was edited.
