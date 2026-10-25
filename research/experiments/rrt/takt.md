# Takt source research and Rust port

Source: `/srv/shared/code/takt`, read-only, clean checkout at
`b7d4291088472309775676a0e7ffaa1da9ce421d`. The authoring and state-ownership rules
in AGENTS.md, convention.md, guide.md, storage.md and messaging.md were read
before implementation. This is a semantic port, not a translation of the small
RSX `workflow` storage example.

The current prototype uses specialized native retained cells and collections.
The current native-host suite passes 39 tests, and the current native layout
passes 13 actual IC lifecycle checks across four canonical artifacts. The
[qualification receipt](qualification/takt-native-ic.json) identifies their exact
320-file source snapshot. Earlier encoded receipts below remain historical.
The native representation and its qualification are tracked in
[takt-native-retained.md](takt-native-retained.md). There is no compatibility
mode retaining encoded-on-retained workload storage.

## Source machinery

The source library has 4,434 lines across its main modules and complete V1
contract, before Reactor/Rechain adapters. `Engine.mo` owns 1,256 lines of
execution logic; `Migration.mo` is another 782. These are distinct from the
JSON generator, 50+ source integration suites, application examples and browser
inspection. Passing a small engine unit suite cannot establish port completeness.

| Source | Responsibility | Rust location/status |
|---|---|---|
| `memory/v1.mo`, `Memory.mo` | Generic execution/node/task storage; shared runtime settings; events, revisions, trace | `memory/v1.rs`: owned opaque generic execution memory and shared runtime; execution, shared runtime and coordination records; revision archives pending |
| `Types.mo`, `Graph.mo`, `Operations.mo`, `Authoring.mo` | Typed operations, ports, immutable graph | `types.rs`: static `Definition` trait; generated Rust matches call typed operation functions; no dynamic symbol registry |
| `Engine.mo` | Admission, inline/scheduled work, forks/joins, replies, timeouts, expiry | `engine.rs`: 32 source-derived engine tests and one large-payload test passed; native suite passed; real IC lifecycle qualification passed, rich trace/archive work remains |
| `Runtime.mo` | Shared admission/logical/physical counters, scheduler leases | `runtime.rs`; Reactor owns shared scheduler, not one executor per graph |
| `adapters/Reactor.mo` | Save exact plan once, addressed reply and late evidence | `adapters.rs` and `driver.rs`: saved requests, address watchers, shared driver and native cleanup guard |
| `adapters/ReactorCoordination.mo`, `Events.mo` | Subscribe-before-child-admit, exact visit routing, early events | `coordination.rs`: subscribe-before-admit, exact producer/visit and early event retention; three native tests passed |
| `Trace.mo`, `Inspection.mo`, `Inspector.mo` | Optional bounded visits/attempts/events, authorized views | Shared read-only inspector with generated pure profiles, graph/status/paging/current snapshots and explicit partial compact history; rich visits and revision archives pending |
| `Migration.mo`, `MigrationHistory.mo` | Typed preflight, carry semantics, preserved identities, revision archive | `migration.rs`: typed move/task/local/parallel rules and preflight/install; qualification and revision archives still in progress |
| `Calls.mo`, `Performance.mo` | Native timeout quantization; scoped telemetry | Owned native launch descriptors, physical callback cleanup and source-equivalent cumulative workflow metrics; per-attempt performance telemetry remains pending |

## Required semantics retained

One actor root owns modules; each workflow attaches an opaque generic memory
handle and binds a transient engine to it. The module does not know its parent
path. `D` and `E` remain concrete persistent Rust types, never Candid values,
JSON or a runtime type registry. Application workflow memory owns its carrier;
JSON generation owns graph wiring and emits ordinary Rust calls. Source stage
shapes and handler connections are checked by Rust compilation.

Execution IDs identify admissions, node IDs identify parallel instances, visits
identify loop traversals, and operation keys identify effects. Attempts never
change a saved operation key. The original request envelope and exact encoded
arguments are stored before transport begins. Retry uses them without invoking
the request builder again. Preparation and node data share the data-byte bound.

`Known::Err` is a confirmed local rejection. `Reply::Unknown` is transport
uncertainty. An ordinary late rejection cannot erase earlier uncertainty; an
explicit `Resolved` reply supplies authoritative evidence and fences all
already-started attempts. Positive evidence from an earlier unfenced native
attempt can still settle the same operation. Finite replay deadlines apply at
actual execution, not just retry scheduling.

Logical timeout releases logical concurrency but never physical callback
capacity. `physical_exit` is separate and idempotent per exact operation/attempt;
it still works after terminal result retention has removed the execution.
Unresolved external Reactor addresses prevent replacement attempts and pin
migration. Retrying Reactor delivery is transport work, not a new Takt effect.

All times are explicit absolute IC nanoseconds. Waits, task deadlines, backoff
and expiry use ordered wake indexes. An upgrade must not restart durations.
Active/unknown work is never evicted for new admission. Terminal expiry removes
its attached descendants through Store ownership; physical handler accounting
lives outside terminal records. No local rollback journal is introduced.

Local operations and their transition execute synchronously in one RSX write
scope. Ready nodes can continue inline for only the new execution. Remote
launches are owned descriptors returned to the shared scheduling adapter; no
view or Store guard crosses await. Tracing is optional and not authoritative.

## Rust adaptations

* JSON-generated `Definition` uses a numeric node match and typed operation
  traits. A definition may borrow scoped module views for its short synchronous
  work; the runner itself is rebound after upgrade.
* Typed saved requests live alongside `Task<D,E>`, rather than forcing every
  application Progress enum to contain the source recursive `TaktRequest`
  wrapper. They still count against admission limits and preserve exact bytes.
* Rust widths are explicit (`u64` IDs/time, `u32` node/version/attempt counts),
  with checked identity growth. No lossless Motoko `Nat` migration is claimed.
* The SDK initially rejected generic MemoryContract and Bindings derives.
  Root fixed these derives so the library uses the ordinary opaque memory
  authoring pattern. No parallel storage or generic-erasure workaround remains.

## Test inventory

Source suites guide behavior tests rather than being copied as inert JavaScript:
`inline`, `scheduling`, `shared-runtime`, `storage-bounds`, `call-bounds`,
`call-timeout`, `retry-execution`, `resolution-race`, `late-resolution`,
`handler-recovery`, `event-addresses`, `event-migration`, `replay-window`,
`local-horizon`, `remote-horizon`, `optional-tracing`, `trace-ring`,
`cleanup-scheduling`, `mapped-boundaries`, and parallel branch tests.

Remaining in this engine lane: the complete source migration planner matrix, rich optional trace/inspection and redacted revision archives. The focused native callback recovery and canister upgrade probe has passed on the real IC runtime. The generator lane has separately passed original seeded control/future programs against its independent oracle and typed coordinated-child generation. The IC benchmark lane has completed exact-work matched Fourcans and chat runs; its receipts and reports are the authority for those results. A native in-process driver test does not establish canister throughput.

## Driver and definition migration implementation

`reactor_workflow!` binds a typed nested engine and generated definition to the
shared Reactor scheduler. The application supplies access expressions, not a
reply queue, polling loop, transport state machine or launch cache. Watchers
queue targets in the library-owned transient driver; actual callbacks enter a
fresh root scope after the producer's write scope has ended. Native calls use
migratory SDK tasks so a trapping callback cannot cancel unrelated sibling
workflow calls. A drop guard records unknown outcome and releases exact physical
accounting on IC cleanup. The integrated path passed the real PocketIC lifecycle probe described below.

Namespaces are private, allocated from the Store's unique module resource
serial and retained across definition transitions. There is no caller-assigned
numeric namespace that two workflow instances can accidentally reuse. Prepared
requests persist their work priority as well as transport, destination, caller,
route, reader generation, expiry and exact argument bytes.

The typed migration planner reads only its own workflow memory. It validates
input/node/result conversions before allocating a destination, then publishes
new typed records without changing its source. The owner publishes the returned
handle; atomic root cutover detaches the old attachment and the Store reclaims it.
Bounded history is copied into a new ring before appending restoration events,
so this also works inside UpgradeContext's birth-only write capability. Timed
waits retain their absolute wake; carried tasks retain exact request objects,
operation keys, attempt/retry counters and uncertainty. A destination replay
horizon can narrow a saved horizon but cannot extend it. Both entered and Ready
externally addressed waits stay on their old definition. Native physical calls
and unresolved Reactor addresses prevent transition. Typed parallel mappings
must preserve branch containment and explicit result conversions.

Migration does not run participant handlers or read another module's state.
The root/owner V2 initializer attaches the returned opaque handle. These are
workflow-definition transitions; the Store's root/type upgrade checks are an
independent outer protection. The current planner still needs the complete
source migration test matrix and bounded redacted revision archive/inspector
integration before claiming parity.


Async handlers can report an early typed result and continue awaiting work.
The owned ReplySink updates logical execution in a fresh scope; the migratory
future guard releases the physical attempt only on actual exit or IC cleanup.
No borrowed Store view crosses an await. The shared policy reserves two callback
units per native handler, matching Motoko; this bounds handlers, not arbitrary
extra fan-out inside one handler. Such fan-out must use shared permits or Reactor.

Current native-host qualification includes 32 source-derived engine tests, one
60 KiB payload test, three coordination tests, one migration preflight test and
two immutable-payload sharing tests. The engine suite includes actual
UpgradeContext root conversion, bounded history preservation, exact request/key
carry, Ready and entered event pins, early-reply physical lifetime, tracing,
admission, retry/timeout and authoritative evidence. The separate real IC qualification below uses canonical artifacts with a complete source receipt.


The source checkout does not contain a LICENSE/NOTICE file or a declared package
license; none has been invented or overwritten. The Rust workspace license is
repository policy, not a claim that an upstream Takt license file existed.

## Definition identity and recovery

Generated definitions expose a build-time SHA-256 fingerprint of their
function-free graph contract. Each admission saves that fingerprint alongside
its definition version. Startup compares both: a changed graph with unchanged
Rust carrier types becomes `DefinitionChanged` and cannot run effects. This is
separate from root memory-contract validation, which can reject installation.
Restoring the original graph reconstructs its ready/call/wake indexes and resumes
its saved deadlines. Explicit typed migration validates the frozen source digest
and saves the target digest. Raw hand-written definitions without descriptors may
leave their fingerprint absent, matching the source's optional descriptor.

Recovery scans only this bounded workflow at startup. It rebuilds scheduling
indexes and adjusts only its contribution to shared logical-call accounting;
other workflow instances keep their counts. Repeated recovery is idempotent.
Interrupted native work without a surviving physical handler becomes Unknown,
never a confirmed rejection. Saved Reactor addresses rebind exact watchers.
Native tests cover a changed graph, restoring the original expired wait,
repeated recovery and another simultaneously active workflow.

`retry_execution` preflights all blocked branches before changing any. An
unresolved external address returns Pending; unsafe uncertainty or an expired
replay horizon rejects the whole retry. Public snapshots expose both the current
visit key and the saved operation key, which may belong to the source definition
after an explicit migration.

## Inspection scope

Generated read-only profiles contain only authorization, redaction, status and
function-free graph callbacks. They do not require business Operations or a
mutable Store scope. Executions paging scans at most 127 records and returns at
most 64 authorized rows. Oversized client cursors cannot overflow identifiers.
Graph allocation happens only for graph/snapshot queries. History summaries read
ring metadata and endpoints directly; history pages seek their sequence rather
than scanning earlier events. Query retention hides expired results even before
the bounded cleanup driver removes their records.

The current compact event record cannot reproduce full historical visit fields,
per-attempt instruction scopes, or redacted migration archives. The inspector
marks historical views partial and does not invent these facts. Full source
Trace/MigrationHistory parity remains work; wire DTO availability is not a claim
that these archives or telemetry are implemented.

## Current native representation: real IC lifecycle qualification

The [native IC receipt](qualification/takt-native-ic.json) records 13 passing
checks against four canonical Wasm64 artifacts using specialized native retained
collections under one root. The [build receipt](qualification/takt-native-build-receipt.json)
and compressed source snapshot identify the common 320-file input graph
(`183fc595de7e76e0047e39c8c9679fca971246d2ce1f60289dc7a386f096c734`).
V1 is 2,583,946 bytes; V2 is 3,121,477 bytes.

The run verifies typed root KEEP conversion from `u64` to `u128`, preservation of
absolute waits, opaque namespace identity and compact history, unresolved-address
migration rejection, and root-contract mismatch rejection with the old program
preserved. A same-version executable graph change blocks the affected workflow;
restoring the original graph resumes its overdue wait. Async early reply retains
the physical lease until exit; a trapping callback does not cancel its sibling;
a handler exiting without a reply becomes Unknown.

This qualifies the current focused lifecycle fixture, including generated hooks
and the shared Reactor/Takt driver. It is not throughput evidence or the complete
source migration planner matrix. Rich tracing, attempt telemetry and revision
archives remain separate unfinished work. Subsequent runtime or stored-contract
changes require their own tests and artifact receipts.

## Archived encoded representation: real IC lifecycle qualification

`research/takt-ic-results.json` records a passing PocketIC 16 run against four canonical Wasm64 artifacts with the identical 299-file source receipt in `research/takt-ic-build-receipt.json` (aggregate SHA-256 `022ee44e5f046a7f387109e3bdb148df8defa31e157db8a8372b94d6ebe3a2b1`). The run qualifies real typed-root V1→V2 KEEP upgrade with `u64`→`u128` workflow data conversion, absolute wait deadlines, private namespace identity and retained diagnostic history. An unresolved Reactor address rejects migration with the intended pin error; changing the same-version root contract rejects with `SchemaMismatch`; both failed upgrades preserve the old program. Changing only the same-version executable graph blocks the execution as `DefinitionChanged`, while restoring its original graph resumes the overdue wait.

The same Wasm fixture verifies an early async ReplySink result while its physical handler remains pending, an independently trapping sibling callback, eventual physical release, and a handler that exits without replying becoming Unknown. The tests exercise the actual generated lifecycle and shared Reactor/Takt driver, not an alternate host scheduler. These artifacts still use the compact trace representation; the pending rich tracing/revision work requires fresh qualification after it changes the stored contract.

## Scheduling difference found during native load qualification

The frozen native baseline still processes a local-ready item before considering
prepared native/Reactor call queues. Motoko `Engine.mo:881–900` gives eligible
calls priority after deadlines and external completions. The Rust order can
therefore postpone saved effects while admissions continually replenish local
work, even when launch capacity is free. A source-aligned correction and focused
regressions are staged separately from the immutable baseline. The candidate
preserves lane alternation, exact request identities, and local progress when
logical/physical capacity makes a queued call ineligible. No measured throughput
improvement is attributed to it before a matched rerun.

Scheduler `Stats.ready` sums pending executions associated with queued drivers;
it is not the number of local-ready tickets. High-load snapshots showing large
pending totals and few attempts support further investigation but do not measure
that local queue or establish instruction-cost shares.
