# Requirements for Porting Takt, Reactor, Rechain and mosup to Rust

**Port specification · Draft 3 · 15 October 2026**

This document turns the persistence architecture in [kernel.md](kernel.md) into
a concrete port inventory and acceptance plan. It describes work still to be
implemented. A Rust memory kernel and storage examples now exist in `ver1`;
the Takt, Reactor and Rechain library ports remain outstanding. Application
examples now use an explicit `root/` module; shop exercises a composed root
upgrade with child-owned conversion functions and library-managed traversal.
Evidence, alternative backends and peer-review findings are in
[research/](research/README.md). These are required behaviors and starting
workloads; implementations may improve their internal structure.

The goal is to retain the current separation of business state, workflow
execution, durable transport and scheduling, while making persistent storage and
module reconstruction explicit in Rust. A successful port must preserve the
behavior of unfinished work through upgrades, not merely deserialize records.

## 1. Source baseline and scope

| Source | Inspected revision or contract |
| --- | --- |
| Takt | `b7d4291088472309775676a0e7ffaa1da9ce421d`; library memory V1 |
| Reactor | `be86e32e6638a2eee7439dfd4a889b654ac651ee`; library memory V1 |
| Rechain | `e3e0f24e2f01f6b0239591fc093d134037c5d9ff`; runtime, Reader and idempotency memory V2 |
| mosup | 0.1.1 vendored in Takt's `.mops` |
| Motoko compiler/runtime | `9f6ebeedc547e389a0529b4c91442e46b88fcbe0` in `../motoko_experiments/motoko_sha` |
| Stable structures | Local 0.7.2 checkout, `b5d1650463f477affb3d358e86b1113953fc9937` |
| ic-memory evaluation | Remote 0.41.0, `2c4a6871a805214628b35a634fba65e968e7e1ee`; see kernel source notes |

The Motoko checkout was inspected read-only. Its existing untracked `tmp/`
directory was not used. The supplied path `../motoko/motoko_experiments` was not
present; the compiler was found under the sibling `motoko_experiments` directory.

The authoritative application rules are [Takt's conventions](../../../takt/convention.md),
[implementation guide](../../../takt/guide.md), [storage policy](../../../takt/storage.md),
[messaging policy](../../../takt/messaging.md), and the library source contracts below.
They are carried into the design, including the requirement to start with fresh
development layouts rather than retaining speculative compatibility code.

Custom memory allocators, persistent layouts, memory-specific startup/linker
integration and Rust/Wasm generation are in scope. Existing memory crates are
optional. IC async machinery stays unchanged: no replacement executor, callback
dispatcher or callback ABI is planned. The memory layer integrates with the chosen
runtime's allocation lifetimes and upgrade boundary. The retained/hybrid prototype
leads; stable-only and existing libraries supply comparison paths.

The first Rust release needs a new, explicit Rust storage contract. The V1/V2
labels in the source libraries identify those Motoko contracts; they do not
imply Rust can open their physical memory. Migrating an actual populated Motoko
canister would require a separately specified exporter/importer and lifecycle
transition.

## 2. Ownership that must survive the port

| Owner | Authority | Other code's access |
| --- | --- | --- |
| Business reducer | Its own business records, claims, locks and indexes | Read-only selectors and Rechain dispatch |
| Rechain runtime | Block storage, chain metadata, certification and archive coordination | Typed chain handles and standard history queries |
| Rechain idempotency reducer | Saved transaction fingerprints and expiry indexes | Its selector functions and owning dispatch boundary |
| Rechain Reader | Source/chain binding, accepted cursor and last hash | Reader operations and read-only status |
| Takt engine | Execution machinery, visits, tasks, results and history | Typed workflow facade and authorized inspection/recovery |
| Concrete workflow | Its persisted input, progress, error and request carrier definitions | Generated typed ports and operations |
| Takt shared runtime | Admission and logical/physical workflow accounting | Registered typed drivers |
| Reactor transport | Peer membership, lane cursors, frames, mailboxes, subscriptions and publications | Typed endpoint/coordination operations |
| Reactor scheduler | Fair turns, instruction budgets, callback permits and timers | Driver registration, readiness and deadline publication |
| Memory kernel | Allocation identity, storage formats, roots and migration/reclamation mechanics | Owner-scoped typed capabilities |

These are logical business ownership boundaries, not a requirement for one
kernel catalog owner per library or reducer. Prefer one actor root containing
versioned child memory and scalars under one kernel owner. Domain facades and
Rechain dispatch keep raw write authority private; the current shared-owner
capability itself does not enforce isolation between those logical children.
Transient type-erased driver registration is acceptable; untyped persistent
business state exposed through unrestricted mutation APIs is not.

Construct one shared Reactor scheduler, one shared Takt Runtime and one shared
Rechain runtime per canister. Keep separate typed chains and workflow memories.
No generated workflow constructs a private runtime.

## 3. Minimum reusable memory machinery

These are required capabilities, not a requirement to create one crate per row.

| ID | Component | Required behavior | First consumer |
| --- | --- | --- | --- |
| P01 | Checked backing store | Single allocation authority; reject foreign/unsupported nonempty formats before opening | Every module |
| P02 | Attached-root catalog | Direct indexed discovery independent of unrelated resources/backlog; initialize once and check installed schema/lifecycle; child modules need no catalog registration | mosup replacement |
| P03 | Versioned representations | Frozen field/variant tags and codec/layout profiles, explicit limits, checked interpretation, old/target contracts where deployed | Every stored type |
| P04 | Typed durable handles | Owner, kind, schema and runtime-epoch checks; no native pointers | Nested memory |
| P05 | Small persistent cell | Bounded root/settings records with atomic replacement | Reader, settings, reducer scalars |
| P06 | Ordered map and set | Point access, ordered ranges, min entry, count, bounded cursor traversal | Executions, peers, balances, expiry |
| P07 | Sequence and queue | Head/tail identity, bounded push/pop work, incremental cleanup and chunk reuse | Engine work and retained lists |
| P08 | Bounded history ring | Monotonic event sequence; indexed paging; retained-window accounting | Takt tracing |
| P09 | Immutable byte store | Exact bytes, chunked access where large, explicit ownership and sharing | Requests, frames, blocks |
| P10 | Reusable page pool | One pool identity, persistent free metadata and logical-to-physical mappings | Rechain |
| P11 | Synchronous commit context | Private per-owner writes, expected failures before mutation, IC trap rollback after unexpected failure | Rechain and Reactor |
| P12 | Lifetime management | Scopes/owning-entry lifetimes, pins, ownership transfer and bounded reclamation, or an equivalently qualified alternative | Execution expiry, publication fanout |
| P13 | Resumable migration | Root source/target versions, plan identity, shared budget and child progress, validation and atomic activation | Composed actor-root upgrades |
| P14 | Runtime binding | Bind through fixed anchors and direct indexes; refuse stale generations; dependency gates; no graph reconstruction per message | All hosts |

P07 does not promise a constant amount of work for an unbounded item: values must
be bounded or chunked. P09 is a memory primitive and must not become an
application receipt or remote-command cache.

One or a few backing allocations host many nested logical maps;
applications never assign a MemoryManager slot per nested collection. A compact
small-map/independent-tree allocator is the performance candidate; a shared-table
backend is a comparison baseline. Generated retained-memory access and hybrid
placement are equally legitimate candidates once their startup and layout
protocols pass qualification. Stable bytes are not the only possible authority.

Hot control records must be independently updated without re-encoding large
immutable payloads. Required operations include key-only membership/traversal,
old-value-discarding put/delete, bounded edit or field projection, counts and
resumable ordered traversal. Ordinary ObjectRef aliases do not establish object
lifetime; independently deleted records need owning-entry scopes, explicit
retirement, inline storage or another qualified reclamation policy.

The kernel needs no participant transport, timer service, workflow graph,
business action registry or generic historical migration interpreter.

Source-determined contracts belong in compile-time checks: generated identities,
codec bounds, fixed collection geometry, memory revisions and plan manifests.
Runtime validation is reserved for actual inputs and changing persisted state,
such as installed revisions, stale identities, allocation bounds and reference
relationships. These checks must follow the accessed path instead of scanning
unrelated collections. A build failure is preferable to a runtime error for an
invalid static collection type.

## 4. Translating the persistent types

### 4.1 Data representations

| Motoko representation | Rust port requirement |
| --- | --- |
| `Nat` / `Int` | Preserve the required numerical domain. Use big integers where necessary, or declare and enforce narrower initial-port limits. Never silently map every value to `u64`. |
| `Nat8`, `Nat64` | Fixed-width values with checked conversion and explicit encoded byte order |
| `Principal` | Validated principal value with a fixed storage encoding; preserve equality/order semantics |
| `Blob` | Owned immutable bytes or a durable blob handle; retry bytes are reused verbatim |
| Records | Frozen codec or generated layout contracts; bounded small nesting can be inline |
| Variants | Build-time name-derived identities with collision checks and schema-checked generated wire ordinals; unknown cases fail instead of becoming a default |
| Mutable nested records | Identified records or explicit read/edit/commit operations; decoded copies are snapshots |
| `Map<K,V>` | Typed logical collection over shared allocation; compact/tree/shared-table representation selected by qualification |
| Mutable arrays / lists | Bounded inline vectors where cheap; otherwise typed sequence/chunk handles |
| Queue / history ring | Persistent order/sequence metadata plus bounded segments or entries |
| Shared `Pool` / `Region` references | One durable resource ID resolved by all consumers |
| Functions, classes, timers, futures | Rebind executable handlers and rearm scheduling; drain ordinary physical futures/callbacks before Wasm replacement |

Current application examples bound monetary values and identifiers to 256 bits.
Those requirements differ from engine-internal counters and timestamps. A port
must document each domain separately, including overflow and encoding rules.

### 4.2 Frozen contracts and Rust's nominal types

Memory, actor-service schemas and Reactor wire schemas remain separately owned.
Rust is nominally typed: two structs with identical fields are distinct types.
Unlike many Motoko structural-type boundaries, Rust will need explicit typed
conversion functions or generated field mappings. These can move owned buffers
without necessarily copying their bytes.

Frozen memory modules import only necessary frozen primitive/library contracts.
They never define their representation through current wire types, generated
workflow code, handlers or another live reducer's schema.

The intended source layout is:

~~~text
root/
  mod.rs             root binding and application facade
  memory/v1.rs       root contract pinning exact child versions
  memory/v2.rs       typed composed converter and generated upgrade plan
  memory/mod.rs      selected root contract

reducer/
  memory/v1.rs       complete persisted types and codec contract
  memory/v2.rs       successor and typed V1 value conversion
  memory/mod.rs      reexport of the selected contract
  selectors.rs       read-only bindings
  reducer.rs         validation and private prepared commits

workflow/
  memory/v1.rs       concrete Progress, Error, snapshots and shell declaration
  memory/mod.rs      selected contract
  rules.rs          pure mappings and predicates
  operations.rs     one operation per handler, with injected dependencies
  generated/        ports, definition and receiver/client wiring
~~~

Keep all Takt library storage definitions in one versioned contract, with
namespaces inside it for engine, tracing, revisions, scheduler settings, events
and coordination. Several backing tables do not create several independent
schema owners.

The facade selects the whole namespace (`pub use v2 as current`) for live
application composition. Frozen parent contracts import exact child versions,
never those aliases. Each successor imports its exact predecessor and owns its
typed conversion. The actor root's successor composes only changed child
conversions through `UpgradeContext`; helpers declare changed maps. The library
owns bounded traversal, progress and root activation. Child helpers must not start
nested kernel transactions or independently activate roots.
Business and remote-effect eligibility remain outside the memory contract.

Ordinary child records derive structural `Persistent` codecs without annotations.
Each complete `memory/vN.rs` boundary also derives `MemoryContract`;
compilation infers N and validates its full contract. Neither derive
registers an instance. The actor uses one fixed default attachment per kernel;
explicit additional root labels share one namespace in that kernel.
The actor constructor may call a child constructor several times without instance
names. Plain bounded child records can be inline; `ModuleRef` gives a child
independent storage placement and revision checks, while `Cell` and collection
handles support separately mutable or large data. All share the actor's kernel owner.
Changed child codecs propagate into parent and typed collection codecs. An
existing `Map<K, Old>` must be explicitly converted when its value schema changes;
unchanged large handles can be retained without scanning their contents.
Revision is separate from shape: same-shape changes of meaning require an explicit
new memory version and typed conversion. Frozen parents must pin the new child
version and advance the containing root revision. An inline child revision alone
does not propagate through its codec; a `ModuleRef` includes the child revision
in its typed handle schema. Strictly increasing source/target root revisions
are checked alongside structural fingerprints and the plan identity.

Changing the facade never migrates bytes, and fresh installation constructs only
the current root. The application examples implement this root/module layout,
and shop exercises both atomic and resumable execution of the same typed plan.
`upgrade_plan!` generates the identity from explicitly listed sources and selected
type/converter expressions at build time. Source lists must include relevant
helpers/configuration; the macro does not infer all transitive behavior. See
[memory conventions](../docs/memory-conventions.md).

Derive macros generate bounded codecs and reference visitors; richer manifests
and typed field mappings remain possible tooling. V1 derives member IDs from
their names and rejects collisions at build time. A macro cannot infer
business compatibility, truthful payload bounds or safe recovery from uncertain
effects. A canonical schema IR may also feed a DSL, compiler plugin or Wasm stage;
these are permitted tools rather than restrictions to handwritten Rust. Generated
field projections and ownership helpers should remove repetitive app code without
hiding schema changes, cross-owner authority or uncertain effects. See
[kernel §13](kernel.md#13-developer-experience).

## 5. mosup and small module machinery

The inspected [mosup shell](../../../takt/.mops/mosup@0.1.1/src/lib.mo) has:

| Motoko operation | Rust equivalent |
| --- | --- |
| `new(Data)` | Construct child memory using the parent transaction; attach only the actor root through `Module::create` |
| `access(shell)` | Borrow the selected child record/handle through the attached root's checked view |
| `upgrade(from, convert)` | Compose typed child conversions in an UpgradePlan; apply atomically or let the library resume bounded traversal and activate the root |
| `clear(shell)` | Release replaced root references and explicitly retire superseded resources through bounded cleanup |
| `has_upgraded(from,to)` | Inspect authoritative root generation and migration status |

An empty Rust `Option<T>` does not by itself distinguish a new module, a missing
stored root, a retired source, and corrupt data. The persistent catalog supplies
those distinctions.

The attachment abstraction is `Module<Root>`; ordinary child modules are typed
memory records or handles with constructors and private domain helpers. The host
constructs one actor memory root, invokes child constructors in its transaction,
and reconstructs their behavior after reopen. Children need no catalog key or registration. Inline records remain available;
`ModuleRef` gives a child record independent retained/stable placement and
revision checks within the same owner and transaction. This does not provide
independent child activation outside the composed root migration.

Required cases:

- Add child memory through an explicit actor-root version conversion, preserving
  existing children; retain deliberate separate-root creation as an option.
- Reopen a module without rerunning its initial data constructor.
- Change one child representation through its version-owned helper, composing
  the affected parent conversion while adopting unchanged child collections.
- Keep two references to one stored resource aliased after conversion.
- Resume a partially completed conversion after another canister upgrade.
- Reject unknown schema/owner combinations without initializing empty state.
- Remove obsolete migration code after stored data and the fleet have moved.

The Rust equivalent can be more explicit than mosup internally while keeping
small modules compact for authors. No application should handwrite allocation
slot management or a historical chain of empty shells. Ordinary key-preserving
map conversion uses `rebuild_map` without manual cursors or lifecycle switches.
`rebuild_map_with` handles dynamically discovered typed children, and tracked
constructors/Cell conversion cover newly added state. Custom collection algorithms,
key changes and domain validation remain low-level extension work.

## 6. Takt requirements

The complete source contract is [src/memory/v1.mo](../../../takt/src/memory/v1.mo).

### 6.1 Engine state

| Persisted group | Fields/behavior to preserve | Storage shape |
| --- | --- | --- |
| Engine metadata | Settings, next execution/wake IDs, pending count, epoch and physical active-call accounting | Small root record |
| Executions | ID, definition version, immutable input, created/finished times, status, next node, expiry and graph snapshot | Execution table |
| Nodes | Parent/branch relation, step, data, visit/invocation, phase, task, wake and queue flags | Node table or bounded execution-local collection |
| Task attempts | Durable operation key, original input, safety, safe-until, retry counters, attempt, uncertainty, reply and external address | Bounded task record and immutable request bytes |
| Parallel joins | Child IDs, individual outcomes and remaining count | Bounded inline values or separate entries |
| Work and wake indexes | Ready/call queues, absolute wake keys and result expiry | Queue plus ordered deadline/result indexes |

The physical active-call count cannot simply be zeroed to permit an upgrade.
The deployment lifecycle first drains actual handlers. Reopening verifies the
resulting state and reconstructs transient accounting. Logical timeouts do not
release physical handlers.

The existing Motoko engine can rebuild bounded execution work indexes. A Rust
port must demonstrate the corresponding startup bound across all registered
workflows; it cannot generalize this into an unlimited scan.

### 6.2 Tracing, results and revisions

Trace memory includes visits, attempt records, cumulative progress, completed
visit order and a bounded event ring. Preserve sequence numbers, truncation
indicators, retained-window boundaries and paginated access.

Terminal execution retention removes execution-owned nodes, requests, traces
and revisions together. Source cleanup may be incremental, but deleted
execution identities cannot be reused and stale queue entries cannot accumulate
without bound.

Definition migration retains bounded, redacted inspection archives. The current
contract caps them at 128 and expires them from migration time using result
retention, or when the current execution is forgotten. Raw historical execution
objects should not remain indefinitely as an accidental storage root.

Current default examples provide qualification cases, not kernel constants:

- 64 active executions and 64 retained results per workflow.
- 32 live nodes per execution.
- 512 history events, 64 completed visits and four retained attempts.
- 16 KiB payload / 1 KiB error defaults, with workflow-specific overrides.
- Shared ceilings of 256 active executions, 10 logical calls and 40 physical
  handlers.

Preserve the configurable limits and their count/byte distinction.
[Source storage policy](../../../takt/storage.md)

### 6.3 Concrete payloads and generated graphs

Each workflow owns its complete `Progress` and error representation. For example,
[fanout memory](../../../takt/examples/reactor/fourcans/workflows/fanout/memory/v1.mo)
stores input, branch/reply stages, deadlines, observed results and saved requests.
Generated code aliases these types and checks the declared ports/stages.

The Rust generation path must retain:

- Stable node identities and typed transitions.
- Separate workflow-definition and concrete memory versions.
- Saved native/Reactor request plans before effect dispatch.
- Pure Rules functions and individually injected Operations.
- Synchronous local Dispatch recipes.
- Generated ScheduleWorkflow, AwaitEvent, child client and Receive endpoint.
- Authorized inspection and recovery, using typed state.

Keep scheduling, retries, joins, waits and child admission in the graph. Hosts
authenticate and admit work; they do not introduce child queues or launch caches.
One shared runtime registers all generated workflows.

### 6.4 Migration semantics

The [migration planner](../../../takt/src/Migration.mo) and
[installation facade](../../../takt/src/memory/lib.mo) separate graph transitions from
memory representation changes. Preserve that distinction.

A representation converter cannot decide that an attempted effect is safe to
repeat. A graph transition must separately establish operation compatibility,
preserve exact requests and identities, respect target size limits, and keep
physical calls and unresolved external addresses pinned.

Both Ready event visits with already allocated external addresses and entered
event waits remain on their original definition until resolution. Timed waits
retain their absolute deadline. A changed label, transport adapter or version
number cannot create a replacement request.

## 7. Reactor requirements

The source contract is [Reactor memory V1](../../../reactor/src/memory/v1.mo).

### 7.1 Persistent transport

| Persisted group | Required representation/behavior |
| --- | --- |
| Peer membership | Authenticated append-only identities; duplicate addition is harmless; no removal/reset API |
| Peer/lane metadata | Next sequence, accepted and acknowledged prefixes, due time and retry state |
| Incoming/outgoing frames | Peer, priority, sequence, origin, required reader and exact payload bytes |
| Incoming processing state | Due time, blocked state and retry delay |
| Addressed completions | Expected producer, response/event kind, route, optional outcome and fencing state |
| Topics | Current recipient collection for a topic |
| Publications | Frozen payload/origin/reader and captured recipient collection |
| Global counters | Completion/publication allocation and lifecycle/physical-call accounting |

Logical lane collections can use `(peer, priority, sequence)` keys in multiplexed
tables or durable lane handles. Preserve cursor ordering and exact prefix
semantics in either representation.

Receiver acknowledgment means that an accepted prefix is stored. Later local
processing must atomically commit the participant effect, remove the inbox item
and enqueue its result. Acknowledgment is not business success.

Requests and results are separate durable delivery legs. Early replies and
events remain stored even when their typed Takt visit is not ready. Duplicate,
late and fenced results require the existing explicit semantics.

### 7.2 Publications and subscriptions

[Events.publish](../../../reactor/src/Events.mo) detaches a recipient collection
synchronously, with no loop over recipients in the business commit path.
The kernel's collection-transfer primitive is required for this operation.

Register the subscription before child admission or a potentially publishing
effect. Admission failure removes the subscription in the same synchronous
protocol. Deliver bytes only to the exact waiting visit and expected producer.

Rechain listeners return unit and enqueue publications after block/reducer
commit. Backlog size cannot reject a business action or drop a notification.
Receiving acknowledges only what was stored; the sender retains any suffix.
Pending and blocked frames are never evicted or expired to reclaim capacity.

### 7.3 Scheduler and recovery

[Scheduler.mo](../../../reactor/src/Scheduler.mo) contains transient driver
registrations, priority queues, deadlines, timer generations and callback
permits. The port must keep them separate from durable transport records.

Preserve:

- Whole-message instruction budgeting with checks between bounded commands.
- Rotation between driver batches of at most 32 synchronous steps; changing that upper bound is a separate scheduler-policy decision.
- Shared physical callback permits and reserved control capacity.
- Published readiness/deadline changes, without full-registry polling.
- Demand-scheduled one-shot timers and no idle polling.
- Bounded continuation behavior and fair progress under sustained backlog.

The kernel supplies bounded maintenance steps and readiness. The host attaches
them to this scheduler. No storage object starts its own timer. A timer is
one-shot and can be consumed before a handler traps; test rearming after upgrade
and recovery through an authorized kick or later ingress/completion. Durable jobs
alone do not guarantee a wakeup.

Because transport backlog is unbounded, choose persistent ready/due indexes or
a gated incremental reconstruction plan. Do not reconstruct by reading every
queued frame in one post-upgrade execution.

### 7.4 Protocol evolution

Use ordinary Candid for Reactor envelopes and payloads. Preserve queued bytes,
reader versions, route names, sequence and origin through storage migrations.
An older receiver stores supported envelopes but defers payload processing
until its reader generation is sufficient.

The memory schema can change through explicit conversion. Wire contracts evolve
under the existing additive convention. Runtime storage-manifest checks do not
authorize an extra wire parser/canonicalizer or schema-comparison pass. Trust
typed serialization from authorized peers and decode directly.

Indefinite transport retry does not extend the financial replay window.

## 8. Rechain requirements

### 8.1 Runtime and storage

The [V2 memory contract](../../../rechain/src/memory/rechain/v2.mo) includes a shared
page pool, per-chain history and metadata, archive registry/ranges, pending
transfer, cleanup cursor and certification storage.

Required storage services:

- One shared reusable pool with persistent free-page metadata.
- Per-arena logical-page mappings, all referring to the same pool identity.
- Payload and index streams with absolute first/next positions.
- Bounded append preflight and atomic data/index/counter changes.
- Prefix reclamation that retains partially live pages.
- Cross-chain reuse of reclaimed pages.
- Archive transfer retries preserving the exact pending range and destination
  limits.

The existing [RegionLog](../../../rechain/src/storage/RegionLog.mo) uses 16-byte raw-log
descriptors and 64-byte block descriptors. Block descriptors retain payload
offset/length, ingestion time, parent presence and parent hash. A Rust V1 may
choose its own internal layout, but must preserve those facts and behaviors.
Compatibility with an existing deployed log would be a separate format task.

All 256 `Nat8` chain IDs are available. A physical MemoryManager allocation per
chain would already exceed a 255-slot manager once metadata is included; chains
must be logical partitions of shared storage.

A plain StableLog's append-only interface does not implement the required
archived-prefix reuse. Implement or qualify the pooled arena layer explicitly.

### 8.2 Dispatch and business state

[Chain.dispatch](../../../rechain/src/lib.mo) validates every reducer, prepares canonical
payload bytes, appends the block, runs reducer commit callbacks, advances the
chain and notifies its listener synchronously.

Preserve typed chains and private reducer ownership. Validation reads only the
action, own memory and immutable configuration. It has no mutation, timer,
clock read, other-reducer read or remote call.

Initialization views use selectors. Business initialization, temporary-index
cleanup and authorized reducer representation writes use the owning dispatch
boundary. Bounded pruning uses a private unrecorded maintenance chain that
rejects business actions.

No public method should expose memory handles with write authority, raw
containers or executable commit callbacks.

### 8.3 Blocks, hashing and certification

[Block.mo](../../../rechain/src/Block.mo) defines the current block hash over:

~~~text
SHA256("rc" || parent_present_byte || parent_hash_if_present || canonical_payload)
~~~

The canonical payload is CandidX, not ordinary Candid or the kernel storage
encoding. Preserve byte-level compatibility where the port claims interoperability.
The ingestion timestamp is descriptor metadata, not an added input to that
block-hash formula.

Certification includes per-chain tips under one shared runtime. Reconstruct
transient publication/load-detection state and publish consistent tips after
upgrade. Either retain the certification representation or specify a bounded
rebuild from the bounded chain set; verify actual certificates and witnesses.

Standard Rechain queries, archive authorization and chain bindings remain part
of the port's public contract.

### 8.4 Idempotency

[Idempotency memory](../../../rechain/src/reducers/idempotency/memory/v2.mo) stores the
bound chain, fingerprint-to-original-block/expiry records and an expiry index.

Value-changing participant methods remain their normal methods:
`transfer`, `transferFrom`, `approve`, `reserve`. Mandatory transaction
idempotency is enforced at their Rechain dispatch boundary.

Required behavior:

- Normalize equivalent account identities before selecting identity bytes.
- Preserve the exact identity bytes or frozen encoder across the replay window.
- Preserve caller and saved transaction metadata.
- Hash the framed identity components as the current fingerprint implementation
  specifies; do not add receipt/ingestion timestamps.
- Return the original block on duplicate success without dispatching again.
- Expire the temporary index 24 hours from the saved creation time.
- Refuse new admission at configured temporary-record capacity.
- Keep uncertain work blocked when its retry budget/deadline is exhausted.

No new Once methods, Commands store or separate receipt cache is needed.
Permanent blocks remain transaction evidence. Workflow storage keeps its own
progress and required block references.

### 8.5 Reader and archive recovery

[Reader memory](../../../rechain/src/memory/reader/v2.mo) is a useful small-module
prototype: source/chain binding, last indexed transaction, initialization state
and last hash.

Preserve binding before the first remote call, validated contiguous prefixes,
partial consumer acknowledgment and cursor/hash advancement only for accepted
records. Application of the accepted prefix and advancement of its cursor must
remain atomic under the Reader's synchronous callback contract.

Archive acknowledgment must validate destination, chain, count, contiguous
endpoint and creation-capacity constraints before source data is deleted.
Partial acceptance retains the suffix. A timeout or unknown response never
authorizes discarding source evidence.

## 9. Cross-library lifecycle

### 9.1 Initialization and upgrade

The Rust host needs explicit composition rather than arbitrary lazy globals:

1. Validate the chosen backing profile; initialize only on fresh installation and reopen existing anchors on upgrade.
2. Reopen the attached actor root and its saved maintenance job; recover deliberate additional roots if used.
3. Establish lifecycle gates and confirm the expected physical-call drain.
4. Construct the shared Reactor scheduler independently of unavailable transport
   drivers.
5. Bind ready storage owners, selectors, Rechain and Reader runtimes.
6. Bind Reactor transport and Takt Runtime/workflows when dependencies are ready.
7. Re-register listeners, typed endpoints, watches and cleanup drivers.
8. Restore absolute deadlines and resume eligible work.

The exact dependency graph may require staged binding. It must not require a
private scheduler for migration or a premature business dispatch against an
unready reducer. A single-root migration freezes all ordinary writes through
that root during copying and validation, including unchanged children. Deliberately
separate attached roots retain independent gates, as the kernel tests show.
The host and existing runtime establish the binary-upgrade boundary; this design assumes
canister-wide physical callback/call-context drain. The memory layer consumes that
guarantee and does not implement a callback ABI. The IC upgrade API does not
establish this application safety condition automatically. Durable logical response
addresses can remain pending while native callbacks cannot be recreated from IDs
alone.

### 9.2 Two different kinds of migration

| Transition | Authority and checks |
| --- | --- |
| Storage representation change | Owner's frozen source/target schemas, kernel migration protocol, byte bounds and resource ownership |
| Workflow-definition change | Takt's typed planner, graph/node/operation compatibility, physical-call drain and unresolved-address policy |

One release may perform both, but neither substitutes for the other. A kernel
root swap cannot certify that a new graph is safe to run.

Small module conversion code remains independently versioned, but activation in
the preferred model belongs to the composed actor root. Changing a child codec
changes enclosing record and typed-handle codecs, so the parent contract advances
as well. A semantic-only child change may preserve all those codecs; the parent
and actor root still must advance explicitly and run the intended conversion. A typed root plan invokes only needed child conversions; the engine
checks traversal/cardinality/codec consistency and activates the composed target.
Custom semantic conservation checks remain the converter's responsibility or
use low-level validation when a dedicated pass is necessary. Record those dependencies explicitly; module-local source
files do not promise independently writable siblings or independent cutover.

### 9.3 Byte and identity conservation

For any representation migration that claims to preserve an unresolved
operation, acceptance tests compare:

~~~text
before.request_bytes       == after.request_bytes
before.operation_identity  == after.operation_identity
before.external_address    == after.external_address
before.required_reader     == after.required_reader
before.creation_time       == after.creation_time
before.admission_expiry    == after.admission_expiry
~~~

Any permitted narrowing of a replay bound belongs to an explicit Takt migration
rule and never creates a later financial deadline. Preserve peer prefixes,
published recipient identity and archived block hashes with equivalent checks.

## 10. What to adapt from Motoko

The detailed source analysis is in [kernel §2](kernel.md#2-motoko-precedents-and-the-rust-boundary).

| Candidate | Concrete port task | Priority |
| --- | --- | --- |
| Persistent metadata anchor | Define kernel superblock, root catalog and fail-closed open | Required |
| Persistent/transient root separation | Generate explicit module declarations and runtime reconstruction | Required |
| Relocatable type descriptors | Generate versioned storage manifests without process addresses | Required concept; new implementation |
| Compatibility before recovery | Refuse unsupported root/schema combinations before typed access | Required |
| Sharing-preserving graph copy | Use durable old-ID to new-ID mapping when conversion relocates shared resources | Required for relocating conversions |
| Bounded copying/cleanup monitor | Track instructions, bytes and progress across messages | Required |
| Stable region mapping | Study page mapping/recovery for the Rechain pool | Useful reference |
| Root enumeration and barriers | Evaluate optional tracing of generated persistent graphs if explicit lifetimes are too restrictive | Optional; no prerequisite |
| Compiler/linker startup control | Qualify retained arena initialization, allocator separation and complete data/static initialization | Retained-backend gate |

Do not copy old compatibility chains, raw Motoko object layouts or internal
pointer tags into the initial Rust contract. Reuse algorithms and invariants
where useful; direct source reuse needs its own dependency and representation
review.

Use the common schema/accessor contract over the controlled retained wasm64
arena, including purpose-built startup and allocator integration. The current
hybrid kernel combines that arena with stable64 resource placement under one
namespace and transaction journal. Typed child handles connect both arenas.
Stable payloads depend on retained shared metadata, so keep-memory upgrades
remain required. Small stable-only/raw-library baselines
provide comparison; completing a stable-only kernel first is not required.
Tracing GC is not a prerequisite, while explicit layouts, allocation lifetimes
and startup qualification remain necessary. Select the release using measured
costs and authoring experience before committing the entire library port. The
schema/frontend model should support this experiment without promising identical
physical formats across backends. [Store §12](kernel.md#12-one-logical-kernel-over-retained-and-stable-memory)
defines the memory scope and existing-runtime integration boundary.

## 11. Acceptance plan

This is the target acceptance plan. Some kernel primitives already have evidence
in the [verification record](../docs/verification.md). Shop now implements a
composed root transition through changed children and a newly added module.
Dynamic map-contained child upgrades have dedicated fixtures; this acceptance
plan still includes full library integration and platform recovery work beyond
those memory-kernel tests.

### Stage A: roots, codecs and small modules

Implement P01-P05 and the synchronous access boundary.

Acceptance:

- Install one actor root containing two child modules and a scalar. Instantiate
  one child type twice without catalog names.
- Upgrade one child and add a third through an explicit parent conversion,
  preserving the unchanged children's values and handles.
- Keep separate-root tests for applications deliberately choosing that layout.
- Rebind without rerunning constructors.
- Keep root/kernel opening work independent of live-resource count and pending
  reclamation, including after a binary upgrade.
- Refuse unknown format, wrong owner and unsupported root revision/schema.
- Reopen an equal-shape renamed Rust root at the same revision; require an
  explicit higher-revision conversion for a same-shape semantic change.
- Verify scalar/variant/key byte fixtures across binaries.
- Compose Reader-shaped child memory and scalar reducer-shaped child memory
  under one attached root.
- Compile-fail checks prevent selector mutation and escaping borrowed views.
- Compile-fail checks reject impossible codec bounds and collection geometry;
  compile fixtures must instantiate the APIs to establish that const assertions
  execute in the actual build.

This establishes the mosup-like authoring experience before engine complexity.
Generate inspectable structural contracts and diagnostics from field/variant
names; compute identities and reject collisions during the build. Declare the
revision once at each memory boundary, inferred from its `vN` module, and keep
that revision separate from encoding identity. No per-record family/version
annotation or root-path identity is required. Freeze published encodings independently from additive wire
protocol rules. For a retained candidate, add changed-static/constructor upgrades,
disjoint durable/transient
allocation, missing-anchor rejection, and safe native runtime reconstruction after
drain. Transient async allocations cannot be reset after every message.

### Stage B: nested collections and bounded reclamation

Implement P06-P09 and P12.

Acceptance:

- Store execution → node → task data without serializing the whole execution
  on each node update.
- Preserve shared handles through reopen and conversion.
- Attach a large already populated module without walking all its descendants;
  preserve bounded cycle rejection for arbitrary shared ancestry.
- Transfer a recipient set into a publication while new subscribers use a new
  set.
- Consume and reclaim that set incrementally without affecting later subscribers.
- Repeatedly fill/prune queues and rings; verify order, retained limits and reuse.
- Interrupt scope deletion after every batch and resume without orphan growth.
- Explicitly dispose a parent and its newly unreferenced descendants while
  preserving a descendant still shared by another live parent.
- Refuse access through stale retired handles and recycled descriptor slots.
- Exercise object churn inside one permanently live map; storage and metadata
  should track bounded live state rather than all historical insertions.
- Reuse pages across different schemas without stale decoded cache entries.
- Charge edge/membership cleanup and prevent retention cycles across ownership
  and pins. Reclamation must not require old application payload decoders.

### Stage C: one real representation migration

Implement P13-P14 with frozen test V1/V2 contracts.

Acceptance:

- Compose changed child conversions through one typed plan with library-managed
  traversal; check deterministic replay and saved target identities.
- Apply a bounded conversion and root cutover in one transaction; insufficient
  budget must leave the original root usable and no resumable job behind.
- Freeze ordinary writes to all children during copying/validation; activate the
  complete target once, with no independently committed child cutovers.
- Migrate more data than fits in one update.
- Upgrade after every possible batch boundary.
- Check durable cursor/plan/generation consistency.
- Preserve aliases by retaining resource identities or, when moving data is
  necessary, through a qualified explicit mapping.
- Rebuild a map whose child value codec changes, preserving unchanged referenced
  resources; reject reinterpreting it through a new typed handle.
- Discover child-module work inside map-value conversion, including nested maps,
  independently placed children and shared source identities across entries.
- Add new collections/modules and replace Cell representations through tracked
  typed helpers; abort must reclaim only target allocations.
- Adopt an unchanged collection and prove source cleanup cannot delete it.
- Reject a target payload exceeding its limits.
- Report insufficient migration capacity while preserving source authority.
- Trap during cutover and verify the complete root switch rolls back.
- Keep adopted resources valid after activation without overwriting foreground
  changes, and abort preactivation work without reclaiming source-owned resources.
- Reject ambiguous key conversion unless the plan specifies a deterministic merge.
- Preserve durable progress across DTS pauses followed by trap; a slice pause
  itself is not a commit boundary.

Test V1/V2 fixtures qualify the machinery; they do not require speculative
production compatibility modules in the library implementation.

### Stage D: Reactor transport vertical slice

Port peer/lane storage, prefix delivery, completions and publication transfer,
using one shared scheduler.

Acceptance:

- Duplicate and partially accepted batches preserve exact prefix behavior.
- Pause a peer, upgrade sender/receiver and resume with identical bytes/cursors.
- Receive a reply before a workflow has entered its wait.
- Store a newer-reader payload and resume after reader upgrade.
- Keep exact recipient sets across publication and upgrade.
- Demonstrate startup cost independent of frame backlog.
- Inject allocation failure without acknowledging unstored data.
- Trap a reply callback and verify cleanup/protocol consumption cannot invent a
  result or authorize a replacement effect.
- Trap the scheduler timer and recover the persisted work through its wakeup path.

### Stage E: Rechain and one business reducer

Port P10, block dispatch, idempotency, a selector-bound reducer, certification,
Reader and the necessary archive path.

Acceptance:

- Validate canonical block/hash and fingerprint vectors against Motoko.
- Fail any reducer validation without committing any reducer or block.
- Trap at each write point and observe rollback of that execution's application heap/stable changes; qualify callback cleanup separately.
- Replay a successful participant request and return its original block.
- Preserve 24-hour creation-based expiry through upgrade.
- Archive/reclaim a prefix and reuse freed pages for another chain.
- Resume pending archive transfer and partially accepted Reader batches.
- Validate certificates and witnesses from actual canister execution.

### Stage F: Takt engine and generated workflows

Port typed engine state, shared Runtime, history, adapters and graph generation.

Acceptance:

- Local dispatch and workflow result are synchronous and inseparable.
- Timed waits keep elapsed time through upgrade.
- Unknown remote outcomes remain blocked; timeout does not free a physical slot.
- Retries reuse exact requests and saved identities.
- Ready and entered external event waits remain on their original definition.
- Parallel branches/joins retain individual state and bounded history.
- Admission limits apply before effects.
- Child scheduling uses generated client/Receive plus AwaitEvent.

### Stage G: integrated recovery and qualification

Run the same representative four-canister workload in Motoko and Rust, including
peer outages, staggered reader upgrades, physical-call drain, financial replay
expiry, tracing, terminal cleanup, archive rotation and blocked reconciliation.

Compare state and observable behavior, not implementation counters that are
defined differently. Compare stable, retained and hybrid candidates with matched
semantics, payload layout and cache budgets. Measure whole-execution instructions,
cycles, stable bytes/calls, page/region footprint, heap peaks, allocation reuse,
code size, deadline fairness, complete GC/reclamation cost and upgrade work. Record
compiler/replica/configuration and wasm32/wasm64 profile. Separate updates and
independent queries; query cache fills do not persist for later requests. The
[IC research](research/ic-execution.md) explains why pinned profiles matter.

Native tests alone cannot establish IC message atomicity or upgrade behavior.
Use real Wasm executions under PocketIC or an equivalent IC test environment.

## 12. Completion criteria and excluded shortcuts

The machinery is sufficient for the port when:

- A module author can declare a frozen child memory contract and constructor
  without catalog registration, physical slots or whole-state serialization.
- Existing children reopen safely after a composed root upgrade adds or changes
  another child, with exact frozen dependencies and conserved resource identities.
- Nested updates and recipient capture remain bounded.
- All temporary data has explicit, resumable reclamation.
- Cross-library commit and unresolved-effect invariants survive real upgrades.
- Published storage bytes, canonical blocks and wire messages each have
  independently tested contracts.

The following approaches do not meet those criteria:

- Serializing the entire canister heap in pre/post-upgrade hooks.
- Treating Rust native layout, `repr(C)`, or a version number as a migration.
- Allocating a MemoryManager slot for every execution, lane or schema revision.
- Replacing a decode failure with empty state.
- Duplicating aliased pools or subscriber sets during serialization.
- Returning an error after partial durable business writes.
- Replaying external effects while migrating storage.
- Adding private workflow runtimes, child launch caches or financial receipt
  stores.
- Removing pending notifications, resetting peer cursors or refreshing replay
  deadlines to simplify recovery.

The first implementation deliverable should be the Stage A-C memory prototype,
followed by the Reactor publication/response vertical slice. Those experiments
test the storage assumptions that all three larger ports depend on.
