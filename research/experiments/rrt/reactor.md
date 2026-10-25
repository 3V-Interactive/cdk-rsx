# Reactor port: source requirements and implementation

Source: neighboring Reactor commit `be86e32e6638a2eee7439dfd4a889b654ac651ee`,
read-only. Source inventory: Scheduler (419 lines), Transport (516), Events (73),
Typed (53), public composition (67), one complete memory/v1 contract. Its package
license is Apache-2.0; no root license text is present. The crate's UPSTREAM.md
preserves provenance. This document distinguishes implemented native behavior
from actual IC qualification; it is not a claim of full source test parity.

## Boundary and memory

Reactor owns one shared scheduler, physical callback permits and durable batched
transport. Takt owns workflow execution, logical admission and outcome certainty;
Rechain owns business validation, commit and permanent evidence. Reactor depends
on neither. Applications attach one opaque Reactor memory to their actor root,
construct the transient Reactor service once, then recover it in root runtime
startup. No service view or Store borrow survives await.

The complete frozen Rust contract is `memory/v1.rs`. Each peer owns three
independent lane records with native outgoing deques, incoming maps and durable accepted and
acknowledged prefixes. Peer membership is append-only and separately records
registration order. Open completion addresses, expected producer/kind/route,
absolute deadlines, backoff, subscription sets and publication recipient sets
are retained. A binding refuses active physical exchanges and advances its
epoch. Rebinding reconstructs transient indexes once; ordinary calls never scan
all persistent work.

Frame metadata and immutable payload slots use compiled native layouts. Generated
`Native` enum slots represent payload variants directly inside the queue/map;
there is no resource per frame. Compact typed byte slots keep up to 32 bytes
inline and own immutable native byte resources for larger values. Native Cells
hold hot root counters. Root/module attachments still use the same opaque
`MemoryContract` and `Bindings` service conventions, and signatures cover all
native slots and their typed owning descendants. Candid is used on the wire;
there is no internal frame encoding pass. Route payload bytes remain an
application wire contract, with exact bytes plus reader generation retained.
A root signature cannot prove their application meaning.

The native conversion passes 21 library protocol/scheduler tests, including
source-byte reopen, prefix/lost-ACK retries, blocked/read-version recovery,
completion producer/fence checks, topic fanout and mixed-Principal pagination.
The added native regression acknowledges only part of an outgoing prefix,
reopens the Store, wraps and grows that queue, then verifies every remaining
sequence and byte. Small envelopes create no per-frame persistent resource.
Fresh PocketIC 16 qualification now repeats those lifecycle gates on the native
representation. Both 2,048,899-byte wasm64 fixtures were built against the same
unchanged SDK/application source receipt. Results and exact hashes are in
[`qualification/reactor-native-ic.json`](qualification/reactor-native-ic.json),
with the source receipt in
[`qualification/reactor-native-build.json`](qualification/reactor-native-build.json).
The shared queue/history/append-log primitives
also have separate owning-edge and scoped-module lifecycle tests. See
[the native representation audit](reactor-native-retained-requirements.md).

## Scheduling and transport

The scheduler indexes ready tickets and absolute deadlines. Explicit lease
notifications coalesce; capacity release invalidates only capacity-dependent
drivers. It does not poll all drivers or create per-job timers. Control outranks
Interactive, which outranks Maintenance. Equal-class drivers rotate after at
most32 synchronous commands; a turn runs until its whole-message instruction
counter reaches the configured threshold, not a fixed total command count.
Individual driver commands must remain bounded and nontrapping.

Inline execution cannot call readiness closures while an outer RSX root scope is
active. It uses published cached readiness and the shared instruction budget.
`WorkDriver` and its `Lease<WorkPriority>` statically exclude Control readiness;
Takt uses this interface, so dirty or due workflow work does not unnecessarily
block an Interactive inline prefix. General Control-capable drivers still block
that prefix when dirty or due. Three priority counters and three ordered deadline
indexes make this decision independent of the number of registered drivers.
Explicit publications and invalidations share one queued dirty ticket per driver.
`Lease::publish` supplies known readiness without reopening memory. Nested inline
execution leaves the outer turn in charge. No runtime check repeats the typed
priority restriction, and no nested `root::with` is opened.

### Persistent memory versus scheduler indexes

Reactor's complete saved contract is `memory/v1.rs`, selected by
`memory/mod.rs` as `current`. It owns `Settings`, `SchedulerSettings`, peer lanes,
exact queued frames, receive cursors, retry deadlines, completion mailboxes,
subscriptions and captured publications. The opaque module handle attaches this
state to the actor root. Transport services import the selected contract; wire
DTOs are transient serialized views of it, not alternative saved schemas.

`scheduler::Core` is deliberately transient. Its queues contain driver IDs and
generations, never application requests or business jobs. Its timer callbacks,
readiness/deadline indexes, live physical permits, and fairness counters are
rebuilt when services bind. Each driver reads its own durable queues to restore
readiness; physical callbacks must drain before an upgrade. A timer or readiness
entry does not determine whether work exists. Reactor outboxes/inboxes and Takt
execution queues determine that from root-attached memory.

This follows the explicit source boundary in `reactor/src/Scheduler.mo:104–106`:
its comment says drivers retain typed persisted queues and scheduler indexes,
timer IDs and closures are transient and reconstructed on binding. Giving this
runtime service a dummy `memory/v1.rs` would confuse lifecycle bookkeeping with
persistence. A new genuinely durable scheduler field must instead join the
frozen owning memory contract and its initialization/upgrade path.

There is one physical batch per peer at a time and two weighted units per
exchange. Control has reserved capacity. Acceptance persists only a contiguous
offered prefix before acknowledging. A retry shorter than the saved cursor gets
its offered-prefix acknowledgement without lowering that cursor. Later
processing commits synchronous local effects, incoming removal and result
creation together in one root write scope. IC rollback provides atomicity; there
is no Rust journal. Deferred or blocked handlers must have no effects.

No-progress delay is per lane; contact failure cools the entire peer. New traffic
does not clear an offline peer's cooldown. Exact origin, operation, route, body,
expiry and reader generation survive retry and upgrade. A request past its
admission expiry produces Expired without executing the handler. This does not
establish the outcome of an earlier financial attempt or authorize replacement.
Reactor has no backlog quotas and never evicts accepted work or publications.
Oversized committed results remain queued for repair.

Completions are authenticated by expected producer/kind/route. Early replies and
events are durable independently of consumer readiness. Watchers are transient
shared address dispatchers; rewatch replaces the dispatcher and immediately
signals an already saved value. Fencing suppresses business wakeups while draining
the original late reply; a distinct second completion cannot overwrite the first.
Publication atomically detaches the current subscriber map, then a Control driver
fans out one recipient per command. The business commit listener does not loop
over subscribers.

The IC adapter uses a coalesced initial timer and one serial guarded self-call
continuation while a turn keeps exhausting its instruction budget. Different peer
exchanges run concurrently as isolated migratory SDK tasks. An exchange guard
owns its packet and permit across await and finalizes a failed exchange from
cleanup. Protected sibling tasks were rejected during source review: one callback
trap would cancel unrelated pending tasks and release their physical permits too
early. The IC researcher confirmed cleanup permits time, stable-memory writes and
global_timer_set; it does not permit starting a new call. Cleanup only registers
later timer work. The actual callback test is separate evidence: one peer callback remains held
while another traps; the held peer keeps its two callback units until its own
callback returns. The trapped exchange retries without duplicating its effect.

## Protocol adjustments

The public network DTOs retain source Candid Nat/Int widths, variant labels and
camelCase requiredReader/expiresAt fields. Conversion checks the finite Rust
storage profile: u64 sequences/addresses and nanosecond times, u32 generations.
Negative expiry is already expired; positive values outside the supported range
are rejected before admission. Internal counters never wrap. These are new Rust
storage limits, not a claim of unbounded Nat parity.

Inbox and subscription address ordering uses raw Principal byte order, matching
Motoko. Rust Principal's derived Ord is length-first, so a private persistent
PeerKey and explicit Address/IncomingKey ordering avoid a subtle pagination and
reconstruction mismatch. Arbitrary absent cursors use keyset successors.

Initial topic identifiers have a512-byte limit, reflecting the current RSX Map
key profile. This is an explicit source API restriction, not a backlog quota.
The existing workloads use short topics. A future unbounded-key representation
must preserve identity and capture semantics rather than silently hashing away
collisions.

## Coverage inventory

| Source behavior | Rust implementation | Current evidence |
|---|---|---|
| Priorities, fair32 rotation, whole-message budget,20k cheap steps | scheduler.rs | Native |
| Explicit readiness, deadlines, removal, shared weighted permits | scheduler.rs | Native; broader churn cases remain |
| Inline/nested turn ownership | scheduler.rs | Native nonreentry and Control boundary |
| Timer ownership, serial continuation, stop/start rejection | ic.rs | Actual IC receive/continuation and offline-contact tests |
| Auth, batch validation, accepted prefixes, gaps, shorter lost ACK | transport.rs | Native |
| Requests, replies, origin/bytes, expiry, reader generation | transport.rs + wire.rs | Native including80KiB payload and reopen |
| 1.9 MB and 1024-frame Candid shape | network DTO + SDK wrapper | Native exact SDK decoder and actual IC transport |
| Ordered ready/deferred receive reconstruction | transport.rs | Native |
| Blocked resume, independent later work, untrusted pagination | transport.rs | Native |
| Completion correlation, early events, fences, watchers | transport.rs | Native |
| Detached subscription snapshot and bounded fanout | transport.rs | Native |
| Contact cooldown, lane backoff, exact retries | transport.rs | Native |
| Typed input/output and request priority restrictions | typed.rs | Two compiler-negative doctests |
| Real callback trap isolation, KEEP recovery, full-size wire | reactor-probe + reactor-ic | Passed again with native retained memory; qualification/reactor-native-ic.json |
| Source TLA+ protocol models | spec/ copied unchanged | Local rerun passed all 6 positive + 10 required mutant cases |

Initial native suite: 18 tests and 2 compiler-negative doctests passed. The typed
priority update subsequently passed 20 native tests and the same 2 negative
doctests; source hashes are in `qualification/reactor-priority-native.json`.
Local
TLC evidence is in `qualification/reactor-models/summary.json`, including model
and jar hashes. Source has
additional fixture cases and actual fleet evolution tests; these counts must not
be reported as all source tests ported. Remaining explicit work includes full
route evolution combinations, long deadline timers/stop-start continuation churn,
actual under-load occupancy with Takt/Rechain drivers, and matched throughput.
No speedup is claimed from these correctness fixtures.

## Takt child coordination integration

`cdk-rsx-takt::coordination` ports the source ReactorCoordination adapter. Its
opaque root-attached memory stores only exact visit/producer/mailbox bindings.
Transient due indexes and watchers recover once at startup; a shared Control
scheduler driver handles delivery. Generated receivers authenticate the peer and
return address, validate the typed topic, subscribe before child admission, and
undo that subscription on a rejected admission. Business Rechain listeners
capture subscriber sets synchronously; transport fanout remains scheduled.

An early event stays in the durable Reactor mailbox when its typed visit returns
Pending or Busy. The adapter retries after one millisecond, and consumes the
mailbox/binding only when signal succeeds. Incompatible evidence stays attached
for explicit repair. Three native tests cover these boundaries, including
synchronous child publication, event arrival before wait entry, Store reopen and
exactly-once consumption. Request, Notice and Event DTOs preserve the source's
Candid Nat fields; finite internal addresses are checked when converting.

## IC envelope and clock qualification

Ordinary SDK Candid wrappers use upstream envelope defaults. Actual PocketIC 16
accepted a 1.9 MB request/reply across subnets, a 3 MB same-subnet request with a
small reply, and a 2.9 MB query response. Oversized cross-subnet requests,
replicated replies and query replies were rejected by the IC with its own error
messages. Reactor's 1.9 MB batch cap is a separate portable protocol setting.

The first offline-upgrade fixture incorrectly treated outgoing=1/active=0 as
proof of a failed exchange; that state also occurs before any send. It could then
advance time before a new failure established its retry deadline and wait forever
at PocketIC's frozen clock. The corrected case waits for a physical failure
counter increase before upgrading. An independent suppressed-first-wake case
qualifies genuinely unsent queued work. No timer behavior was changed to satisfy
the fixture. See `tests/reactor-ic/README.md` for reproducible commands.

The native rerun also preserves a genuinely never-sent outgoing frame through
KEEP (zero batches before upgrade), independently of the failed-contact case.
When a peer callback traps, the other held peer retains both physical permit
units until its own callback finishes. Four canisters on three application
subnets end with empty queues and no live physical permits. Their reported Wasm
memory is logical memory size, including the configured 1 GiB transient arena;
it is not resident RAM or live application data. Stable memory is 64 KiB per
fixture canister. These checks do not establish a throughput or instruction
improvement.

## Native async handlers

Takt's generated handler adapter prepares an owned `'static` future inside a
short Store scope, then polls it through the existing CDK migratory executor
outside that scope. Generated JSON handlers return a typed `Reply`; lower-level
handlers can use `ReplySink` to reply early and continue awaiting. Replies open a
fresh root scope. Only future completion or callback cleanup releases the
physical lease; logical timeout or an early reply does not release it. A handler
that exits without replying reports Unknown. Repeated replies are ignored.
Constructing a future must not invoke its sink synchronously during preparation.

Each native handler reserves two scheduler units, matching Motoko's launch
policy. This is not introspection of arbitrary nested calls: parallel raw calls
inside a custom handler need additional shared permits, or should use Reactor.
Sequential awaits can reuse the handler's reserved capacity. The existing SDK
executor owns futures; this port does not introduce an executor.
