# A Persistence Store for Modular Rust Canisters

**Design whitepaper · Draft 60 · 20 October 2026**

The public Rust type is `Store<M>`, with `store` used for application bindings.
“Kernel” in this paper names the underlying memory machinery. A `StoreId`
identifies its persisted namespace; the canister host returns a `HostedStore`
guard. This naming does not change serialized layouts or structural contracts.

The implementation is packaged consistently under `cdk-rsx`: the SDK hosts
`cdk-rsx-store`, `cdk-rsx-collections` supplies standard data structures,
`cdk-rsx-store-derive` generates contracts and bindings,
`cdk-rsx-const-sha256` supplies the compile-time structural digest, and
`cdk-rsx-platform` supplies the physical adapters. `cdk-rsx-wasm` prepares and
validates final artifacts; `tools/build-app.py` builds an application and its
descriptor-derived bounded Wire interface. `cdk-rsx-wire` shares the pinned local
IC Wire 0.5.0 fork for public and controlled peer protocols, exposed by the SDK as
`cdk_rsx::wire`. `cdk-rsx-bench` exercises storage
layouts. Crate names are build identities, separate from stored format and codec
domain identifiers. Applications import contracts and lifecycle types from
`cdk_rsx_store`, collection handles from `cdk_rsx_collections` or an independent
collection crate, and use the SDK's root marker and scoped accessors. Store has no
dependency on the standard collection crate and no compatibility reexports.

The SHA-256 dependency is a small, attributed specialization of the pinned const
implementation. It uses fixed shift/OR rotations during constant evaluation and
retains the same initialization, padding, round order and digest bytes. Contract
framing, recursive graph validation and its depth/visit bounds are unchanged;
this build-time implementation change does not introduce a new stored identity
version or bypass final-artifact/interface validation.

The canister SDK enables Store's existing Principal codec; standalone Store
users retain an explicit feature choice. Principal's fixed 30-byte object layout
supports direct field projection and compact sequence slots. Its canonical bytes
and existing ordered/hash key profiles remain unchanged; the optional wire-fixed
collection capability is not selected. Object and canonical encoding capabilities
are independent layout choices. The canonical application builder
coordinates shared library/tool outputs and destination publication, captures
artifacts before releasing their output locks, and publishes the checked receipt
last. These are build-time protections, not runtime memory checks. The
[build guide](../BUILDING.md#concurrent-builds-and-publication) states the
cooperating-writer and mutable-output contract.

This paper describes the architecture implemented by `ver1`, its qualification
results, the single-root canisters with bounded public Wire interfaces, and the remaining
design opportunities. Section 11 explains composed child memory and upgrades.
Section 11.4 describes the implemented root-as-actor-body lifecycle and atomic
IC installation boundary. Section 12.4 specifies the cdk-rsx runtime fork,
wasm64 build contract and upgrade drain boundary.
The separate [closed static-root experiment](../../research/experiments/2026-10-20-minimal-runtime/README.md)
implements direct typed module states and a retained native allocation arena to
screen the computation cost of removing the object/ownership/access engines.
It accepts only identical-raw-artifact KEEP after full business/transport drain,
leaks unreachable transient allocations across KEEP, and omits dynamic module
lifetimes and schema conversion. Its [limited IC qualification](../../research/experiments/2026-10-20-minimal-runtime/RESULTS.md)
passes arena rollback/reuse and composed drained-root KEEP/resume, including
rejection of changed artifacts and active work. The matched Heavy16 instruction improvement is independently qualified.
The user has selected this direct native model as the foundation for the next
SDK. The composable replacement now implements allocator-typed retained collections,
explicit owner-local version conversion, opaque modules and registered transient
teardown without restoring per-object bookkeeping. Its actual IC lifecycle and
matched Heavy16 gates pass; these are separate artifacts from the earlier
closed-root control. The implemented Store
below remains the ordinary SDK while stable integration and the complete
application authoring surface are ported to the qualified native foundation.
This paper replaces the earlier proposal as the current design reference. The [previous draft](research/kernel-draft2.md)
is historical research, not a list of implemented guarantees. The
[port requirements](needed.md), [implementation limits](../docs/status.md) and
[verification record](../docs/verification.md) complement this paper.

The selected direct-runtime foundation now has an isolated `srrt-arena` crate:
transparent native containers carry an explicit permanent retained allocator,
while ordinary Global allocations remain transient. A recursive `RetainedData`
derive excludes transient/code/static pointers, Global containers, trait objects
and public interior-mutability cells. Standard algorithms, ordinary owning
values and concrete Rc sharing replace per-entry Slot/resource bookkeeping.
Its allocator reuses the qualified Heap algorithm under separate retained-page
authority; safe APIs cannot reset a live Heap. Changed-alignment resize and
zeroed-growth contracts are tested. Private Heap/Slab/PageHeader/FreeBlock types
and allocation algorithms are explicit inputs to the separate ABI certificate;
unsafe reopen requires the accepted allocator/provider certificate before any
saved pointer is followed.
The [foundation notes](../../research/experiments/2026-10-20-minimal-runtime/prototype/crates/srrt-arena/README.md)
record 28 passing native/compile-failure checks. The exact-version reviewed
ic_principal 0.1.5 scalar is admitted as inline length/bytes; arbitrary opaque
external types remain excluded, and its physical ABI still requires certification. The complete RRT integration now passes actual IC lifecycle and Heavy16 gates,
in addition to the separate nested-conversion fixture. This does not admit
arbitrary Rust layouts or upgrades with unresolved asynchronous work. The
remaining Store chapters document the earlier SDK design pending its replacement.

The separate `srrt-abi` foundation compiles a target-specific physical type graph,
including private native container nodes. Its cold digest reads fresh compiler
metadata, without following saved objects or scanning collection entries. A
separate frozen-source digest covers version declarations and interpretation
dependencies such as custom ordering. Physical layout equality alone does not
authorize an upgrade. The complete startup gate must also accept the saved
compiler/standard-library/allocator class, successful old-runtime teardown and
the declared source-to-target memory conversion before opening native pointers.
The mechanism is merged; the composed startup gate passes the nested fixture's
actual IC tests. The frozen closed-root benchmark retains its exact-artifact
restriction; the full RRT port separately passes drained KEEP, fresh work after reopening,
and rejection of pending-work upgrades without state loss. See the
[certificate boundary](../../research/experiments/2026-10-20-minimal-runtime/prototype/crates/srrt-abi/README.md).

The native foundation now supplies a source-owned immutable
`SharedSlice<T>`/`SharedString` carrier with one retained allocation. Its actual
`repr(C)` count/length/zero-array header and element ABI are reflected; the
checked dynamic-tail/count/drop algorithm is also hashed into the closed source
catalog. It removes the extra Vec-header allocation from shared bytes/text and
keeps uniquely owned Rechain history bytes in Vec directly. No std private DST
layout is assumed and the existing ABI rejection stays in place. The isolated
`b2867851` artifact passes 156 affected native checks, the five full-app IC
lifecycle checks and exact-work Heavy16. It uses 137.455B complete instructions,
including 80.120B heap-page charges, versus 147.933B / 89.179B for the composable
baseline. Its 52 rounds versus 51 remain a measured cost; grown fleet capacity
is 391.75 MiB. The [qualification](../../research/experiments/2026-10-20-minimal-upgrades/shared-allocation/qualification/heavy16-audit.json)
is independent of the compact-access/Takt combination. Their integration must
be measured rather than adding the isolated savings. Colocating headers and
payloads is not a universal page-charge improvement.

A separate frame-carrier candidate stores `SharedFrame` directly in Reactor's
incoming map and outgoing queue. Prepared exchanges and routing snapshots clone
its immutable shared origin, route and byte owners before releasing the memory
guard, removing the outer frame Rc allocation at both stored transport edges.
Sparse blocked/deferred/reader-version holes, exact retry bytes, FIFO sequence
and stored-prefix acknowledgement rules remain unchanged. Its full prototype
native suite passes 224 tests, including reentrant incoming growth and owned
exchange payload/header identity through queue growth, partial acknowledgements
and retries. Larger inline map/queue rows and transient exchange vectors are an
explicit cost tradeoff; actual IC lifecycle and ordinary Heavy16 remain the
selection gates for this candidate.


The final-artifact transformer now has a typed-root startup mode: raw Wasm first
checks and consumes an old-code clean-teardown marker, replays new statics, then
requires the compiled catalog admission hook to accept before invoking the
original lifecycle. Consuming the marker prevents reuse by a later
skip-pre-upgrade attempt. The catalog includes explicit enum tags and reflected
payload layouts; unsupported enum representations fail the build. Sixteen
transformer tests and a separate allocation-forbidden Wasm certificate probe
qualify these mechanisms, not a complete retained-root upgrade.

The composable replacement's [reviewed native checkpoint](../../research/experiments/2026-10-20-compute-reset/minimal2-module-review.md)
separates owner-private Data from opaque Children. A service binds its nonowning
module reference once and lends one read/write frame across synchronous calls.
Ordinary collection operations then use native data guards without per-entry
Store bookkeeping. Bound access now reads only the live directory fields needed
for namespace, generation, state, pointer and binding-epoch checks; it does not
copy cold semantic/physical certificates. Related internal scheduling reads may
share one guard, released before application callbacks. These changes preserve
the frame loan and aliasing invariants and have their own full-workload and IC
lifecycle measurements. Ownership accounting occurs on module create/attach/detach;
conversion invalidates old typed bindings while retaining module identity.
Detached tickets left at frame end retire even when forgotten. Ordinary retained
Rc cycles and deliberately forgotten value allocations are still Rust leaks;
this design introduces no cycle collector. The isolated core, bindings and nested
conversion fixture have 46 passing native/doc/transformer checks. The
[actual IC nested fixture](../../research/experiments/2026-10-20-minimal-upgrades/README.md)
also passes changed-business-code KEEP, root/child V1→V2 conversion preserving
unchanged payload addresses, incompatible-layout and skipped-teardown rejection,
late-conversion rollback to working old services, repeated teardown/rebind and
fresh V2 installation. The complete RRT artifact `84f8084c` additionally passes
composed-root KEEP with exact durable counters and sampled block bytes, more
work after reopening, rejected pending-work KEEP and continuation of the original
wait. All seven generated graphs retain their work counts. Its
[Heavy16 audit](../../research/experiments/2026-10-20-minimal-upgrades/heavy16-audit.json)
checks the complete trace, exact work and maintenance boundary. This qualifies
a materially simpler foundation, not completion of the performance goal; the
[comparison](../../research/experiments/2026-10-20-minimal-upgrades/README.md)
records its remaining costs. Compact bound access and batched Takt state access
now also pass the combined full-workload and application lifecycle gates:
`b46bf9ea` uses 141.227B complete instructions / 51 rounds, versus 147.933B / 51
for the initial composable artifact. Grown fleet memory rises from 391.31 to
400.50 MiB. This does not establish faster completion than Motoko or inherit the
separate changes' summed savings. Real callback trap cleanup has a separate fixture.
The selected runtime still requires full business/transport drain for upgrade,
and stable collection integration and generated authoring conveniences remain
follow-up work.

The native Takt implementation now stores each execution's small live node set
in a sorted retained table rather than a general B-tree. It starts at one row,
grows with the live count, preserves full monotonic node identities and ascending
traversal, and releases an empty buffer. Replacement does not allocate. The
128-live-node bound stays in place; inserting/removing a middle row can move up
to 127 rows. This policy belongs to Takt, not the generic Store allocator.
The isolated [NodeTable artifact](../../research/experiments/2026-10-20-minimal-upgrades/node-table/heavy16-audit.json)
passes Heavy16 and the application lifecycle gate at 126.811B instructions /
51 rounds / 257 MiB grown fleet capacity, versus 141.227B / 51 / 400.50 MiB for
its compact-access/batched-Takt parent. It does not include the separate shared
payload change. The payload/access combination separately passes at 131.499B /
51 rounds / 387.625 MiB. The full combination is being qualified independently.

The executor and timer SDKs now expose explicit quiescent shutdown helpers for
old-code teardown. Their transient TLS containers initialize lazily and can be
taken completely, including the dummy SlotMap allocation and otherwise empty
queue capacity. Idle inspection does not recreate them. Shutdown refuses active
contexts/physical timer calls and runs captured-value destructors outside TLS
borrows; ordinary executor/timer restart remains supported. Seven native unit
tests and seven documentation checks pass. These helpers are one teardown
building block, not actual-IC qualification of the new minimal upgrade design.

The timer cancellation candidate also reconciles the IC's physical wake with
the earliest live registration. It prunes cancelled heap heads without scanning
buried entries, moves the wake later when necessary, and disables it when the
last registration disappears. Dispatch releases the heap before creating a
self-call or dropping captures, then forces a final rearm because the IC has
consumed the previous wake. Reentrant cancellation does not retain a heap or task
table loan, and inspection does not recreate released backing. The focused SDK
gate passes twelve native unit tests and seven documentation checks. Actual-IC
cancellation passes five focused checks: earliest/last and captured-destructor
cancellation, no empty global tick, live once/repeated/serial call ownership,
drained KEEP, and trapped one-shot cleanup. All eleven existing callback recovery
checks also pass; IC logs confirm the four intentional awaited callback traps.
These establish runtime behavior. Complete Heavy16 selection remains pending.

The preceding qualified [round-8 implementation](../../research/2026-10-17-round8.md) adds
packed Hash mutations, direct fixed-slot Map edits, caller-owned RTree removal
results and borrowed Radix mutation routing. Fresh native/static checks, the
repeated full suite and all three actual IC campaigns passed.
That round left Store format 9, Map format 4, Hash format 3 and Radix format 4 unchanged,
as do collection APIs and the root/module authoring model. Map keys and values
retain canonical wire encoding. Section 15 separates current qualification
from completed historical evidence. The subsequent
[playground remediation](../../research/2026-10-17-playground-remediation.md)
adds independent-app builds, finite recursive type contracts and stricter decoded
RTree cursor admission. The new compile-time contract identities supersede the
earlier prototype identities; no compatibility reader or migration is supplied
for that unreleased identity change. Its fresh qualification is recorded in
Section 15; earlier measurements retain their original source boundaries.
The [populated-app trial fixes](../../research/2026-10-17-trial-fixes.md) add the
header-aware Object policy, explicit maintenance completion and build/authoring
changes described here. Store format 10 records a conservative singleton proof
in existing shared allocator heads to avoid cold free-payload reads during
unlinking, while retaining eager coalescing. Format 11 additionally omits reverse
cycle-check links for ranked targets: immutable strict depth descent already
proves their acyclicity. Exact incoming counts and outgoing reference multisets
remain authoritative for alias lifetime and bounded reclamation. The dedicated
ranked-edge IC lifecycle gate and the combined native/populated-SDK gates pass.
The combined full heavy RRT, populated Chat, focused ValueSlot lifecycle and
sixteen-case Takt lifecycle gates also pass. The combined implementation is
selected; subsequent representation experiments remain separate. Existing benchmark
evidence describes its original formats. Section 15 separates completed
SDK, collection and populated-app qualification from remaining design work.

The [application conventions](../../convention.md) specify how to author memory
folders, root constructors and composed upgrades against this architecture.
The [application memory layout and goals](memory-layout-and-goals.md) explain the
intended code organization and the distinction between persistent attachments,
startup services and scoped views. [Automatic locality](automatic-locality.md)
covers physical placement separately; both arenas use the one Store namespace.

The [working-set placement proposal](../../memorywhitepaper.md) studies absolute
64 KiB alignment and placement shared across collections. Its current Python
model combines compact metadata, shared small segments and dense tree-node
pools, including sparse populated-ledger experiments; production promotion
still requires native and actual IC qualification. It does not
change the current allocator, ownership or upgrade guarantees in this paper.

Application builds embed their checked public `.wire.json` interfaces as
`icp:public cdk-rsx:wire` Wasm metadata and emit generated TypeScript clients.
Explicitly framed internal methods emit a separate raw-method inventory. Build
checks validate both inventories against callable names and modes; no runtime
interface generator or discovery method is added. Ordinary application and peer
protocols have no Candid reader or fallback. IC-defined management protocols
remain an isolated interoperability boundary. The [Wire guide](../docs/wire.md)
defines schemas, finite budgets, client representation and lifecycle arguments.

## Abstract

The goal is to use what we have learned from Motoko and its best practices to
build an even better memory store in Rust. Rust's types, ownership model, code
generation and control over representation provide opportunities to improve
performance, safety, upgrade behavior and developer experience. Existing patterns
guide the design and remain open to improvement as the prototype develops.

Takt, Reactor, Rechain and their application modules use persistent nested
collections, shared identities and independently versioned memory contracts.
Motoko supplies persistence of their reachable state. A Rust port needs an
explicit substrate that preserves these properties while allowing collections
to choose efficient representations.

The kernel separates durable identity, physical placement and executable
behavior. The application marks one actor memory root and composes module-owned
records and handles beneath it. Generated lifecycle hooks create that protected
attachment and run its typed upgrade to completion inside IC installation;
children need no individual catalog registration.
Opaque handles identify resources beneath the root; checked allocation and byte
access let collection plugins implement their own layouts. Encoded collections use
structural codecs independent of Rust layout. Direct retained collections instead
compile an explicit pointer-free native ABI into their handle contracts; source
type names and paths do not identify stored instances. A memory
revision is declared once per complete versioned module contract, separately from
its representation; ordinary member records need no family/version annotation.
Build-time recursive contracts protect root binding. Bounded commands, automatic
rooted lifetimes and a bounded migration engine preserve consistency without a
general tracing garbage collector. IC time slicing can suspend the installation
across execution rounds while its enclosing rollback protects the whole upgrade.

V1 exposes one logical kernel over controlled retained wasm64 and stable64
arenas. Each resource has persisted placement; typed handles can cross arenas
within the same namespace and owner graph. Module constructors choose an arena,
and subsequent child updates inherit that saved choice. One shared write frame and retention graph cover both physical stores; the IC
provides execution rollback, with no Store undo journal. There are no application-assigned numeric memory slots. Maps keep
searchable keys separate from value slabs, using shared allocation for
tiny maps and automatic placement groups for larger trees. The interface also
supports Cells, queues, history, blobs and an R-tree.

Qualification establishes byte-range isolation, reusable allocation, namespace
checks, independent migration and actual retained-memory upgrades above 4 GiB.
It does not establish universal performance superiority. Grouping improves
single-map index locality, while added validation and indirection can make small
value lookups slower. Those tradeoffs are measured and remain open to further
optimization.

## 1. Scope and principles

The unit of composition is a module with a complete persistent contract,
private mutation operations and read-only selectors. One actor root contains
module memories, ordinary fields and collections of further module memories. A
module-owned `memory/` directory freezes each representation in `vN.rs`; its
`mod.rs` selects the current namespace. Each successor owns the typed conversion
from its predecessor. The actor root's upgrade delegates to these
conversions and publishes their completed result together. A module's
implementation can change without changing other modules' representations;
changes to a nested typed representation can change ancestor schema fingerprints.
A semantic-only inline child revision may leave those fingerprints unchanged;
`ModuleRef` also incorporates its child memory revision into its handle contract.
In both cases the parent and actor root explicitly advance their revisions and
compose the conversion.
Nested collections are ordinary typed handles inside that contract, rather than
separate actor-level stores that an application must manually number.

The kernel owns memory access, allocation, identities, reference bookkeeping,
schema validation and bounded lifecycle work. The IC owns execution rollback. It does not own
Rechain dispatch, Reactor scheduling, Takt admission, effect certainty, remote
request identities or the IC async runtime. Those systems decide whether a
business operation or migration is eligible. Storage consistency alone cannot
authorize a refund, replace an unresolved request or prove a callback has drained.

Public endpoints and controlled internal protocols share one bounded, direct
Wire decoder. The decoder traverses the
input once and requires complete consumption; deterministic producer bytes still
underpin retry identities and block hashes. HRRT also borrows received fields
until accepted messages acquire their own owners. Those borrows never escape the
input's lifetime. These changes preserve Store's persisted layouts and ownership
rules; they do not replace persistent heads with arbitrary Rust heap objects.

HRRT starts a newly prepared coordinated request immediately when logical
capacity is available and the older coordinated FIFO is empty. It publishes the
exact request and identity before transport, retains Reactor's physical permits,
and handles synchronous errors within the current inline budget. Persistent RRT
keeps its existing queued admission path. Testing both changes together produced
a completion-time regression there, so that scheduling experiment was not
selected for RRT. Scheduling and codec improvements require combined application
measurements; their isolated gains cannot be added. The
[selected integration report](../../rrt/research/combined-runtime-selection-2026-10-19.md)
records matched heavy16, populated SDK and lifecycle qualification, including
remaining latency and memory tradeoffs. No region/tracing replacement is selected.

Persistent RRT saves execution and node phases, original prepared requests,
absolute wake keys, expiry and accounting. Its runnable queues, separate native
and coordinated call FIFOs, and deadline lookup are derived transient indexes
owned by its bound Engine. A fresh binding reconstructs them once from saved
state; explicit recovery resets them while retaining its definition checks and
uncertain-native-call reconciliation. Source and migrated target Engines own
independent indexes even when their operation namespace is preserved. Ordinary
turns borrow these indexes directly, without a runtime registry or Store access
to discover them; dropping an Engine releases them. They maintain no additional persisted scheduler queue
or wake map. This is a fresh prototype layout; there is no old-index adapter or
representation migration. Matched complete Heavy16 and actual IC queue-pop
rollback, immediate retry, fired-wait KEEP recovery and restored timer completion
have passed; see the [derived-index qualification](../../research/experiments/2026-10-20-compute-reset/scheduler-review.md).
Reconstruction remains startup/recovery work rather than ordinary-call work.
A fired Wait remains runnable from saved phase `Waiting` with no wake key until
its continuation is consumed, including across binding and explicit recovery.

Addressed workflow completion validates and locates its visit once. Reactor
materializes one owned outcome and keeps the original mailbox visible during
the synchronous reply mapping, then retires that exact mailbox and watcher.
The workflow captures accepted evidence and clears its validated address in
one saved node update. An ignored late negative still releases the completed
mailbox/address while preserving the blocked outcome and uncertainty. Direct
replies share the same capture rules; graph callbacks cannot reenter and mutate
the execution being interpreted. This completion coalescing is implemented as
an experimental candidate; 75 Takt and 43 Reactor native tests plus two compile
failure doc tests pass. Its [actual wasm64 completion gate](../../rrt/research/qualification/completion-rollback-ic-2026-10-20.json)
passes stale-target nonconsumption, mailbox visibility during mapping, IC mapper
trap rollback of the exact Calling visit/deadline/request/address/accounting,
successful once-only replay, and uncertain late completion through same-artifact
KEEP without a replacement request. The gate uses manual workflow stepping with
ordinary Reactor transport; it does not qualify native physical handlers,
changed-layout conversion or throughput. Full Heavy16 qualification is pending.

The safety obligations are fixed; implementation choices remain revisable:

1. Reopening committed bytes preserves reachable data and durable identities.
2. Unsupported formats, foreign handles and incompatible schemas fail before
   they can be interpreted as valid local state.
3. Mutations either commit together or restore their previous logical state.
4. Reclamation respects retained references and progresses in bounded steps.
5. Migration exposes a complete source or activated target, never a partial root.
6. A collection's layout and algorithm need not conform to Map.
7. Application code chooses semantic names and contracts, not physical slots.

`ver1` is an unreleased prototype whose current storage format is 14. It provides
no compatibility with earlier experimental layouts. Freeze a production format and toolchain
before relying on deployed-state compatibility.

The product requirements do not freeze the present byte-store architecture.
Concise application code, module-owned composable memory, one persistent actor
root and explicit typed upgrades take precedence over retaining today's
descriptors, handle widths, codecs or allocator organization. A shared application
API can use different physical access strategies for retained and stable memory.
The [next architecture experiments](../../research/2026-10-16-next-store-experiments.md)
tested compiled object access, compact allocation authority, scoped publication and
host lifetime. The current Store integrates the shared compiled object engine used
by module records and the Collections crate's Cell facade,
bounded read-window reuse and resource-private structural pools. Other experiments remain research, with
their omitted guarantees stated explicitly; they are not supported runtimes.

## 2. Motoko precedents and the Rust boundary

Motoko demonstrates the importance of a versioned persistence anchor, persistent
roots distinct from transient behavior, compatibility checks before
interpretation, preservation of aliasing and bounded relocation. Its compiler
and runtime also supply object layouts, root tracking, barriers and collection.
Those are not obtained by copying a heap image into a Rust program.

The transferable principle is to make durable interpretation explicit. A Rust
record's unspecified Rust layout, an allocator pointer, a vtable or a future is
not a persistent contract. Store supports encoded records and qualified handles,
plus explicitly declared `#[repr(C)]` retained values whose complete layout is
compiled into the collection contract.
Transient services, executable functions, caches and borrowed views are reconstructed
after upgrade.

The existing mosup shell suggests independently replaceable module roots.
`mo:fast` suggests specializing collection algorithms and representations for
known types and access patterns. Rechain's page pool suggests shared reusable
allocation beneath independent logical stores. These are useful precedents,
not requirements to reproduce their implementation details. Source investigations
remain in [design research](research/README.md).

## 3. Architecture and invariants

The application module graph, stored type contracts, collection implementations
and converters are known when building the canister. “Pluggable” collections
means independently implemented Rust modules linked into that build; there is no
runtime plugin loader or unknown module/schema discovery. A typed root binding
checks the installed contract against compiled constants, then ordinary code uses
its statically selected types. Runtime handles select data instances, not code.

The layers are:

```text
Application / Takt / Reactor / Rechain
    -> private module operations and read-only selectors
    -> typed root contracts, codecs and migration plans
    -> cdk-rsx-collections / independent collection crates
    -> public scoped access and generic conversion interfaces
    -> Store objects, resource identities, retention and allocation groups
    -> shared namespace, descriptors and tagged byte routing
    -> retained wasm64 + stable64 arenas | native test backing
```

A resource descriptor records identity, owner, retained/stable placement, lifecycle, kind/schema, logical
length, root and collection-specific auxiliary data, revision, and allocation
and retention membership. Persistent bytes describe data and maintenance jobs;
they do not preserve arbitrary Rust executable state.

The principal invariants are:

| Invariant | Mechanism |
| --- | --- |
| Identity survives placement and upgrades | Persisted kernel namespace, resource serial, catalog and saved handles |
| Reused storage cannot resurrect stale handles | Descriptor serial and allocation incarnation checks; counters never wrap |
| A resource has one owner | Owner-scoped access and same-owner retained edges |
| A saved root does not bypass allocator-control protections | Checked membership, current header flags and protected group/pool controls and backings |
| Structural changes preserve reference accounting | Generated visitors and mutation-scoped ledger changes |
| Persistent mutation failure cannot publish partial state | Immediate trap and IC execution rollback |
| Upgrade cannot silently recreate missing state | Separate format/create and open paths |
| An actor has one application root | Persisted actor-owner designation; other owners and named roots rejected |
| Root contract changes cannot bypass the declared conversion | Compiled revision, compact schema and recursive SHA-256 contract compared at binding |
| Detached application objects do not become hidden roots | Automatic disposal intent, final-pin accounting and bounded reclamation |
| Migration activation is bounded | Catalog root/generation switch after explicit target construction and validation |

This is an architectural boundary inside trusted canister code. Raw kernel
capabilities and custom collection implementations are trusted maintenance code;
the library is not a sandbox against malicious code in the same Wasm module.

## 4. Automatic identity without upgrade instability

### 4.1 Module discovery

The normal actor marks one root with `#[cdk_rsx::root]` and permits only that root's owner.
The named-attachment facilities below belong to raw stores; actor mode rejects
independent named roots. Child modules are ordinary root-reachable data.

The kernel provides one fixed default root attachment. The generated initializer
designates the actor owner, then uses `Module::create`; ordinary methods use
`Module::open`. Neither operation derives discovery identity
from a Rust type, its shape or a path from the root. Ordinary child modules are
values and allocated handles inside that root and need no catalog registration.

Plain `#[derive(Persistent)]` describes each record's structural codec. Complete
child and actor memory boundaries use `#[derive(Persistent, MemoryContract)]`
in `memory/vN.rs`. Actor roots additionally use `actor_memory!` to declare
installation behavior and the successor's exact predecessor/converter.
Compilation obtains N from the
final Rust module component. The catalog checks revision, compact schema and
recursive contract separately. Type declarations allocate no instances; the
generated initializer performs the actor attachment.

Advanced hosts can explicitly name additional attachments with `create_named`
and `open_named`. These labels share one namespace per kernel, independent of the
stored types. The empty label selects the default root. Labels are case-sensitive
UTF-8, at most 256 bytes, and have no 255-instance limit. Catalog resources consume
the same descriptor pool as other resources. Ordinary applications need no labels.

V1 derives a compact owner lookup key from a domain marker and framed label bytes.
The catalog stores and compares the complete label on create/open. A hash collision
fails explicitly; it cannot silently open another root. Duplicate creation returns
`AlreadyExists`, even if the requested Rust type differs. Opening an absent
attachment returns `NotFound`; it never runs an initializer. Opening with a wrong
memory revision, compact schema or recursive contract returns `SchemaMismatch`.

### 4.2 Nested resource identities

The kernel allocates an opaque public handle:

```text
ResourceId = (store_namespace: 128 bits,
              descriptor_slot: 64 bits,
              resource_serial: 64 bits)
```

Applications do not choose these fields. A root stores the handle returned by
`Map::new`, `Cell::new` or another constructor. Another map may store that
handle too. Reopening loads the saved root and its saved handles; it does not
recreate collections in constructor order.

Adding child memory or a nested collection does not shift existing identities.
Renaming a Rust type or moving its source module preserves its structural codec
when member names and contained codecs remain unchanged. Field and variant names
define their identities automatically; renaming one changes the schema. A memory
revision is separate: moving a contract from `v1` to `v2` advances that revision
without inherently changing its encoded shape. Changing an explicit root label
selects a different attachment and requires an application plan to move state.

The path through parent fields is not a child's durable identity. A child may be
repeated in several maps, aliased, or moved to another field while keeping the
same resource handle. Parent fields describe representation; saved handles
identify allocated objects. Build-time plan fingerprints are a separate contract:
a refactor that changes selected type/converter tokens or listed source content
can change a plan even when storage identities remain unchanged.

Every descriptor lookup validates the namespace-qualified identity. An immutable
read scope can reuse a checked block by its complete resource/block identity;
that cache entry already establishes its namespace and owner.
Slot reuse gets a fresh serial. Block identity is a local offset/incarnation,
used only with the qualified resource whose allocation it belongs to.
Committed retired identities are not reused. A trap restores identity counters
with the image; identities created only in that failed execution never publish
and must not escape its enclosing host boundary.

Native formatting obtains a 128-bit namespace from operating-system entropy and
persists it. The IC hybrid adapters validate one canister-local domain under exclusive
authority. Both arena anchors bind to the same kernel namespace. That configured
domain is part of the profile and stays unchanged across compatible upgrades. They are not globally
unique cross-canister addresses or authorization tokens.

Copying a native image copies its logical identity. Hybrid snapshots must capture
both backings from the same committed state: namespace checks cannot distinguish
two snapshots taken at different times in the same graph. Independent writable
forks or portable image import need a rekey protocol that V1 does not implement.

### 4.3 Upgrade sequence

The `#[cdk_rsx::root]` marker selects the actor's current memory module and initializer.
Its generated `canister_init` formats both backings, records the single actor
owner, constructs the current root directly and drains unattached allocations.
It does not replay historical constructors.

Generated `canister_post_upgrade` opens the retained image and requires the saved
actor designation. If the current contract is already installed, it validates
and opens that root. Otherwise it requires the exact compiled predecessor and
executes its converter. It does not discover or replay a historical upgrade chain.
Copying, publication, job cleanup and reclamation finish
inside this installation. An existing unfinished staged job is rejected rather
than silently adopted. Errors trap the whole installation; earlier successful
internal write scopes also roll back. IC time slicing preserves this outer
boundary across rounds. Section 11.4 specifies the driver and its finite limits.

Ordinary updates and queries reuse the startup service graph, acquire fresh
Store access and check the active root generation. They do not reopen the typed
root, reconstruct services or run startup conversion on every method. A folder called `root`,
the Rust type name and fields such as a shop name are source/data conventions,
not attachment keys. Missing state never triggers replacement initialization.
Dropping a runtime binding releases access authority, not persisted state.
Allocation metadata and counters survive with the graph. Raw hosts may separately
use the lower-level APIs for multiple named attachments or staged migration;
the designated actor does not admit those independent roots.

Changing a root's representation or declared meaning requires an explicit
migration to a strictly greater memory revision. Automatic discovery does not
infer conversion or make a missing image recoverable. Stable payloads remain
dependent on retained metadata. The complete hybrid graph therefore requires the
checked keep-memory startup profile described below.

### 4.4 Persisted root signature and upgrade rejection

On fresh installation, Store saves the root's compact `SCHEMA`, 32-byte
SHA-256 `OBJECT_CONTRACT` and memory revision in its persistent root catalog. The
contract is computed during compilation from the declared types reachable
through the root: field/variant names, codec bounds, collection key/value
contracts and nested child contracts. `ModuleRef` also incorporates its child's
memory revision. This is a signature of the declared storage types, not a hash
of live values, object counts or the current arrangement of allocated objects.
Finite descriptors represent recursive types; structural backreferences close
the compile-time traversal. Descriptor addresses and type names do not enter
the digest or persisted memory.

Encoded and native descriptors use separate compiler identity domains, even
when one Rust type implements both representations. Otherwise a native child
could be mistaken for an encoded ancestor, closing a backreference before its
native layout enters the signature. The derives supply those domain identities;
they are only traversal keys, never persisted identity bytes.

The compiler reuses shared type subgraphs while calculating these signatures.
A bounded bucketed cache uses exact compiler type identity and value/object
projection; local digest bytes select a bucket but never establish type equality.
A cached acyclic subtree needs no repeated ancestor scan. Recursive subtrees
retain the ancestor check, and cached subtree height preserves the depth bound.
Cache saturation falls back to traversal. These are build-time accelerators:
they neither change the structural digest nor add a runtime registry. Regression
tests compare cached and uncached signatures, including mutually recursive
graphs, deliberate bucket collisions and deep cached reuse. Full application
compilation remains a separate scalability check.

Unanchored module wrappers compose their standalone signature from already
computed child signatures. The same descriptor walk checks structural bounds
without repeating SHA-256 work; enclosing recursive graphs still use the full
descriptors. This avoids recalculating a complete application-owned memory graph
inside each generic wrapper's compiler evaluation.

Fixed graph-node and backreference SHA prefixes reuse their compiled states.
Collection and handle compact schemas truncate their named complete value
contract instead of independently walking the same graph again. These evaluation
boundaries preserve all digest bytes, recursive framing and graph bounds; the
same final root contract remains the upgrade check.

The compiler traversal memoizes shared subgraphs using exact compiler type
identity and the selected representation. A bounded bucket index avoids a
linear search through all cached types; digest bytes select a bucket but never
decide type equality. Proven nonrecursive subgraphs reuse their digest and
height directly. Recursive subgraphs retain the ancestry check needed for
context-dependent backreferences. Cache exhaustion falls back to traversal;
the existing depth and work bounds still apply. This changes compilation work,
not the stored signature or the canister's runtime access path.
An unanchored typed handle can compose already compiled child signatures after
a bounded descriptor check, avoiding a second SHA traversal inside a generic
handle constant. Encoded and native declarations of the same Rust type use
distinct compiler-only anchors. They must remain distinct even when both appear
under one root; merging them could hide a native layout change. The latter
corrects an earlier prototype identity bug, so signatures affected by that bug
change rather than retaining the incorrect identity.

The generated upgrade hook compares that saved signature against constants in
the new executable before opening the root with its expected type:

| Saved contract | Upgrade behavior |
| --- | --- |
| Exactly matches the current root's schema, contract and revision | Reopen the existing graph without conversion |
| Exactly matches the declared predecessor | Run the compiled predecessor-to-current conversion |
| Matches neither | Return `SchemaMismatch` and trap the installation |

For example, changing a persisted V1 field from `u64` to `BoundedString<64>`,
including inside a typed child or collection value, changes the root contract. Replacing
the binary without declaring a conversion is rejected. Editing the frozen V1
definition that a V2 converter consumes also changes its expected predecessor;
the saved V1 no longer matches. The supported path keeps the source contract
intact and defines the target types and conversion in V2.

A mismatch never falls back to an empty constructor. The generated hook traps
on failure, and IC installation rollback restores the prior executable and both
memory arenas, including changes from earlier internal conversion transactions.
The compatibility comparison uses fixed-size saved metadata and build-computed
constants; it does not scan every map or hash the live graph. Actual conversion
and reclamation remain proportional to the work they perform.

This serves the same safety purpose as Motoko EOP's upgrade compatibility check.
The acceptance rules differ: this Store uses exact contracts plus explicit
conversion, while Motoko checks a type compatibility relation that admits some
structural changes. Our check runs in the generated lifecycle code; the IC
provides retained memory, time slicing and installation rollback, without
interpreting the Rust schema. See the
[Motoko EOP research](../../research/motoko-actor-upgrades.md).

The signature protects declared representation compatibility. It cannot prove
that a converter preserves balances or other business invariants, detect a
change in a key's `Ord` behavior with unchanged codec declarations, or establish
that a handwritten codec describes its encoding truthfully. Meaning-only
changes require an explicit revision and conversion. An inline child's revision
alone does not enter its codec contract, so its containing memory boundaries
must advance as described in Sections 1 and 9. These limits are separate from
the guaranteed rejection of mismatched declared contracts.

## 5. Backing memory and IC execution

`Store<M>` uses a byte-addressed `Memory` interface with length, growth, reads,
writes and namespace authority. The hybrid superblock is at retained offset
zero, mapped to the controlled durable arena base. Physical stable offset zero
contains the secondary anchor binding that arena to the same namespace. An
external virtual-memory adapter could supply an exclusive range for the stable
arena while keeping the common metadata retained.

V1's stable adapter owns the entire stable64 address space. It uses no numbered
slot from `ic-stable-structures` or `ic-memory`. A future adapter could place
the stable arena inside one library virtual memory; hundreds or thousands of
collections would still be internal resources of the same hybrid kernel. The adapter would need
exclusive authority, paired namespace validation, correct bounds and zeroing,
and the Memory failed-write contract.

The familiar 255 IDs are a particular memory-manager convention, not an IC
limit on logical collections. Its default 8-MiB buckets are allocation policy,
not equal partitions of all stable memory. They impose no minimum map size here.
See [stable-memory slot research](../research/stable-memory-slots.md).

Several granularities must remain separate:

| Unit | Meaning |
| --- | --- |
| 64 KiB / 65,536 bytes | Public Wasm and stable-memory growth unit |
| 4 KiB on the inspected Linux path | OS page-map and stable-access accounting unit |
| 64 KiB in the checked current IC and PocketIC implementations | Deterministic mapping/tracking region; distinct from the growth API despite the equal size |
| Store buddy extent | Allocation and reuse geometry |
| Collection node/slab | Algorithm-specific data layout |

A requested byte range is not a promise that only those physical bytes are
mapped, nor evidence of a disk read. The current deterministic tracker charges
sixteen 4-KiB pages together: under the checked application-subnet configuration,
first access costs 80,000 instructions per 64-KiB region and first dirtying costs
another 80,000. A write-first access pays both. This applies independently to
Wasm heap and tracked native stable memory and resets for the next execution.
Stable reads whose entire requested 4-KiB source-page range is previously
unaccessed can instead use a page-map copy helper that avoids the stable
source's tracking charge; the destination heap still matters. Thus logical
page-use counts alone do not establish the bill.

The [current IC/PocketIC comparison](../../research/page-profiling/README.md)
pins production and test-runtime source paths and matched PocketIC 16.0/16.1
probes. They agree on this behavior; there is no demonstrated 4-KiB production
versus 64-KiB PocketIC discrepancy. Older source configurations remain historical
evidence in [IC execution research](research/ic-execution.md). Native
address-region counts below are not measurements of replica faults or charges.

Execution-budget comparisons use IC metered instructions, not cycle prices or
CPU instruction counts. Wasm operations, charged system calls and memory-tracking
charges consume the execution counter; fixed cycle fees do not. A collection-body
timer omits decoding and other runtime work that may already have paid memory
charges. Measure the generated endpoint through reply and teardown separately,
label observer overhead, and retain body timings for attribution. Scheduler-only
round overhead remains outside the canister counter. A no-op can depend on heap
placement, so its cost is not a fixed amount to subtract from other endpoints.
See the [instruction-accounting audit](../../research/2026-10-18-ic-instruction-accounting.md).

## 6. Shared allocation and descriptor resolution

Each opaque resource slot directly encodes an immutable retained descriptor-page
location and its position among that page's 64 records. Resolution uses checked
arithmetic and validates that page's allocation; it does not traverse a directory
or depend on the number of other pages. This persisted location is not a native
Rust pointer or an application-assigned memory slot. The resource serial still
prevents a recycled descriptor from reviving an old handle.

There is no fixed 65,536-resource table: capacity is constrained by backing
memory, checked `u64` arithmetic and identity counters. Freed descriptor slots are
reused before pages are added. Descriptor pages and owner index nodes remain
allocated at their high-water count; this is not a claim of practical capacity
for every representable slot.

Buddy arenas contain 1 MiB of allocation space with bounded metadata. Blocks
range from 256 bytes through 1 MiB; the current header is 64 bytes. The maximum
single payload is therefore 1 MiB minus that header. Large objects use chunks.
Physical backing memory grows but need not shrink; freed capacity is reusable.
Private structural pools subdivide selected buddy blocks into headerless slots;
the 64-byte header is paid once per pool backing, not once per private slot.

Shared allocator heads use one otherwise unused alignment bit to record a proven
sole free extent. A marked head proves both membership in that size class/domain
and absence of list neighbors. Claiming or coalescing it can update the nearby
head metadata without reading a remote free payload's header. Unmarked lists may
contain one or several extents; the ordinary linked-list path remains valid.
Insertion/removal maintains the proof without an extra successor read merely to
discover a singleton. Private allocation-group heads remain plain offsets.
Eager buddy coalescing and immediate reuse remain unchanged; no cache, extra
field, deferred merge or scan is introduced. This is the fresh format-14 layout,
with no reader for earlier prototype formats. Qualification is tracked in Section 15.

Direct descriptor resolution avoids scanning unrelated resources. Validation checks
namespace, serial, owner, lifecycle, kind and schema. Allocation reads additionally
check incarnation, membership, extent and live-allocation-start authority. Each arena
has one bit per 256-byte allocation granule, maintained at allocation/free
chokepoints. The layout packs these 512-byte bitmaps for 32 arenas into the first
16 KiB of one band. Its first 8-KiB buddy tree follows, then the first data arena,
then the other 31 buddy trees and data arenas. A 512-byte bootstrap keeps initial
descriptor/root allocations near that authority instead of displacing them
behind unused metadata. Data grows one arena at a time. This trades a larger
initial metadata reservation for nearby authority across many allocations;
it does not reserve 32 MiB of data at first use. The first arena's buddy tree
stays near ordinary root and descriptor access for allocation/free operations.

Compiled band arithmetic and two arena counts admitted at open replace the
per-arena magic checks and location cache. A live bit normally authorizes
interpreting the compact block header. For the exact complete `BlockId` in a
freshly admitted descriptor's current root, supported Store transitions already
prove that allocation start is live: replacement roots are checked before
publication, and free clears the descriptor and cache before clearing authority
or reusing storage. This read path skips only the repeated bitmap lookup.
Header identity, ownership, incarnation, flags and extent remain checked; no
mutation or callback intervenes between root admission and header access.
Nonroots, former roots, proposed replacement roots, free/reclaim and raw allocator
paths retain their bitmap checks. This maintained writer invariant is not a
comprehensive raw-image integrity check: independently clearing only a root's
live bit while preserving its descriptor/header is not detected by that root read.
Static layout contracts and changing-state authority remain distinct. Buddy tree state governs allocation and coalescing, but ordinary
block access need not walk its ancestors. An obsolete interior header cannot
authorize access after its start bit is cleared, even if its bytes survive
inside a larger allocation. Static layout facts do not justify trusting stale
or externally supplied handles.

Every resource has an allocation membership list. Separate exact-u64 Patricia
indexes resolve owner and resource-kind metadata with at most 64 branch decisions
plus a leaf. Owner metadata contains its retirement head; the module catalog is located through
that index rather than by scanning resource slots. `Store::open` checks fixed
anchors only. Descriptor pages, roots and retirement records are validated along
the paths actually used, with no startup sweep over live or retired resources.
Retention metadata allows cleanup without decoding application values. All index
publication, queue heads, allocator links and counters participate in rollback.
Allocation release publishes the changed revision/head words and clears the root
only when releasing that root allocation; other descriptor fields stay intact.
The descriptor cache receives the same changes before access facts are invalidated.
Adjacent allocation count/byte pairs use one combined read and write, with
compiled adjacency and checked arithmetic for both fields. Neighbor links,
live-start authority and allocator geometry are unchanged.

### 6.1 Automatic placement groups

A plugin may create Index, Payload or General groups under its resource:

```rust,ignore
let index = tx.new_group(resource, AllocationRole::Index)?;
let payload = tx.new_group(resource, AllocationRole::Payload)?;
let keys = tx.alloc_in(resource, index, key_bytes)?;
let values = tx.alloc_in(resource, payload, value_bytes)?;
```

The role expresses intent; each group has separate free fragments regardless of
role. Ordinary `alloc` remains available for dense shared placement. A group is
not a fixed physical partition, a map ID or an external virtual-memory slot.

The runtime group token includes its full ResourceId and local block incarnation.
Persisted local group words can be reconstructed only in their owning resource's
context. Passing a foreign runtime group with a local resource is rejected.
Public writes and root assignment reject allocator-control blocks.

A control occupies one 256-byte block. Initial refills are 1 KiB, increasing
through 4, 16 and 64 KiB as reserved capacity grows. A larger individual request
can obtain a larger extent. Group-local buddies coalesce only with the same
group. A coalesced extent of at least 64 KiB returns directly to the shared
allocator; smaller fragments remain available to their group. Refills create
only smaller free siblings, so grouped allocation's free-head searches stop below that threshold
and larger requests refill directly. A small final-member release trims one
fragment; explicit bounded `trim_group` returns more without moving live blocks.
Resource reclamation returns all reservations before freeing its controls.

`allocation_capacity` includes the allocator header when selecting usable
capacity, avoiding a collection's accidental double rounding. Reserved bytes
include live grouped blocks and unused fragments; they overlap allocated bytes
and must not be added to them.

Groups express locality opportunities, not guaranteed physical isolation.
Small groups can share pages, growing groups can have multiple extents, and
allocation order need not equal sorted-key order.

### 6.2 Resource-private structural pools

Trusted collection implementations can request fixed-size private storage from
the shared allocator without giving each node an exported block identity. The
kernel assigns each resource its own size classes, using an eight-byte-aligned
stride from 64 through 3,968 bytes. Each class is created lazily and owns a
256-byte buddy control plus 4-KiB buddy slab backings. A slab contains the normal
64-byte backing header, 64 bytes of slab metadata including a free-slot bitmap, then
`floor(3968 / stride)` slots. Private slots have no individual allocation header,
retaining edge or generation. Their links are actual tagged payload addresses;
the collection proves liveness, ownership and range at the private-access
boundary. A newly acquired slab initializes its metadata, not every unused
slot. Claiming a slot zeros its full aligned stride before applying the supplied
prefix. Free or unclaimed slots may contain old bytes; public checked reads,
byte loans and length queries reject pool backings, while private readers must
prove the slot is live. This avoids clearing unused capacity without exposing
stale bytes through the checked block interface.

Slot release reuses the existing scope-local cache of admitted class-control
identities on an exact resource, stride and complete BlockId match. Each nonempty
release operation admits the live resource; each slot still admits its slab and
checks the current free bit. Class
controls cannot be replaced while their resource remains active; retirement
rejects before reuse. No mutable control or bitmap bytes are cached. A miss
checks the independent live-start bit and reads the allocation header with the
immutable class prefix before admitting it. This adds no cache fields, public
API or persisted format and does not remove the normal slot safety checks.

The unsafe author API `free_private_slots(resource, addresses)` accepts a
caller-bounded slice of distinct live slots. The caller releases owned references
first and removes obsolete links before publication or return; no borrowed payload
may remain. Under exclusive access, every slot loses liveness immediately while
slab/list transitions stay current. The batch publishes aggregate slot/byte
counters and a resource revision before returning, with no application callback
between releases. Duplicate, stale and cross-owner addresses remain rejected;
a mutation failure traps and uses IC rollback. Empty batches do no Store work;
the Birth adapter still checks its restriction and may trap before forwarding
even empty input. Other adapters preserve the batch and their authority rules.
Backing cleanup and surrounding collection writes may publish additional revisions.
The single-slot operation uses the same path. No destructor or scope-wide deferred
queue completes a release.

The public `PRIVATE_SLOT_ALIGNMENT` constant guarantees eight-byte payload-address
alignment, established by compile-time allocator geometry. A collection may use
those low address bits for private tags; alignment does not establish ownership
or liveness and does not make a private address an application handle.

This is common allocation machinery, independent of the collection algorithm.
The sequence engine uses it for chunks and radix nodes; HashMap/HashSet use it
for descendants and small external entries, RadixMap for adaptive nodes and eligible
external values, and BloomFilter for directory and bit pages. Checked controls,
large entries and unpooled external values
retain their collection's ordinary allocation paths. Ordered Map, Cell and RTree
do not acquire a pool merely by using private-range access.
Pool slabs follow the owning resource's arena and do not introduce IC memory
slots, application-selected class numbers or a second ownership graph.

Each class keeps one active allocation slab outside its available-slab list.
Allocations fill that slab first; when it fills, the class selects and unlinks
an available slab or creates a new one. Returning a slot to a different full
slab makes it available without changing links in the active partial slab.
This avoids coupling front reclamation to writes in a distant allocation tail.
The class retains at most one completely empty 4-KiB slab for reuse, whether
active or listed. Additional empty slabs return to the
buddy allocator immediately. This policy bounds empty capacity per used class,
not live or partially filled capacity; tiny first use still pays for a control
and a slab. Retirement reclaims one physical member backing per work unit,
including any warm empty slab. Slab accounting is self-contained so reclamation
does not follow a control that has already been freed. Public block access and mutation,
root assignment and ordinary free cannot treat pool metadata as application data.

Resource descriptors include the size-class registry head. `allocated_blocks`
and `allocated_bytes` count physical controls and slabs; `private_slots` and
`private_slot_bytes` count live slots and their aligned capacities.
`pool_reserved_bytes` counts whole slab backings, including free capacity, and
overlaps `allocated_bytes`. These statistics distinguish logical density from
physical reservations. Pools are a locality opportunity, not a guarantee of
fewer IC mapping regions or instructions in every workload.

## 7. Map layout and payload-independent search

V1's ordered Map has a descriptor-only empty form, bounded compact storage, and
an independent B+ tree. Leaves hold up to 32 entries. Branches with compiled
fixed-width keys hold up to 128 separators; variable-width branches hold up to
32. The codec width and a conservative 3,968-byte branch budget can lower these
limits. Wider fixed-key branches reduce path depth at the cost of larger node
reads and split writes. Nodes use ordinary Store allocations, not pool slots.
Compact maps normally hold up to eight entries before promotion; key-size
constraints are part of the checked layout.

Internal nodes hold separator keys and child block references. Leaf index
blocks hold ordered keys and payload locations/lengths. Encoded values and
reference ledgers occupy separate bounded slabs. Branch routing compares keys
directly from the encoded node without allocating complete key/child vectors.
A compiled fixed key width permits binary search; variable-width keys use a
bounded sequential pass. The codec's encoded comparison preserves the key's
lawful, stable `Ord`; raw little-endian bytes are not assumed to have numeric
sort order. Custom ordering must remain pure and consistent across compatible
upgrades. Structural mutations keep fixed-width branches in bounded encoded
buffers and move separator/link ranges directly during splits, redistribution
and merges. Variable-width branches use owned key/link vectors. Changed branches
still publish their bytes; unchanged ancestors are neither materialized nor written.
Deletion carries minimum-change, occupancy and root-collapse results up its
path instead of reloading children and the root. General structural leaf changes
use bounded owned entry records; eligible point edits retain encoded positions.

Map admits its public resource and checks the untagged root allocation before
descent. Private child and leaf links retain their 16-byte size; two aligned
offset bits identify the compiled compact-leaf, full-leaf or branch extent.
Descendants use the shared private-range interface, avoiding repeated allocation
admission. The 48-byte node header records slab capacity in existing padding;
leaf records prove exact value and ledger ranges without a second allocator
length lookup. Allocation and release remain checked, private writes publish
revisions, and saved cursors require identity/revision admission before reuse.
The collection's structural invariants establish these internal proofs;
application handles receive no unchecked access.

This layout gives a precise requested-byte contract:

- Misses, membership checks, key ranges and key-only cursors request no value slab.
- A successful get requests only the selected encoded value's range.
- Range upper bounds are checked before fetching an excluded value.
- Retention ledgers are available for mutation and cleanup without becoming part
  of the selected value's read path.

Small values share a slab rather than receiving a minimum allocator block each.
When both codecs prove zero reference depth and the value has a nonzero fixed
encoded width, the compiled Map profile uses reusable payload slots. Existing
values keep their offsets as keys move; an insertion or replacement writes only
its new value bytes while rewriting the leaf index. The index's existing offsets
derive occupied slots, so no persisted free list or extra bitmap is needed.
Payload slots need not follow key order.

Fixed-width keys also permit binary leaf search through `Codec::compare_encoded`
at the compiled `12 + key_width` entry stride. This preserves `Ord`; retrieving a
stored key decodes only the selected representative. Variable-width keys retain
the bounded sequential parser. When both key and value have fixed widths and
known zero reference depth, a fitting insertion or replacement edits one owned
encoded index buffer and the selected/free value slot, preserving other offsets.
Insertion shifts the index suffix; replacement stores the supplied key just as
the general path does. Zero-width values require only the index, covering Set.
Operations returning an old value read it before publication; `put` and `insert`
do not request that value. No backing borrow survives mutation. Full-leaf new
insertion, insufficient slab room, variable encodings and reference-bearing
mutation choose the general algorithm before packed-leaf writes. Earlier compact
promotion or group setup can already have written state. Both paths keep
the same representation, reference rules and revision publication.

For that fixed-width, reference-free profile, `edit`, `replace` and the
existing-entry arm of `upsert` retain only the selected payload range and key
offset after borrowed leaf search. They decode the selected old value and run
any callback before persistent mutation. The writer changes the exact value
slot and, for `replace` or `upsert`, the supplied ordering-equivalent key bytes;
`edit` preserves the stored key. Zero-width values still publish the ordinary
revision. Other profiles retain the general algorithm. NodeStore delegates edits
only for this compiled profile. The path avoids materializing unrelated entries,
not every temporary value allocation.

When a full leaf's fixed-value slots fit within 3,968 bytes, its slab reserves
room for that leaf capacity. A compact root reserves only its compact capacity.
Unused capacity is reusable and adds no per-slot persisted metadata. Subsequent
payload writes cover live bytes; fresh allocation retains Store's zero
initialization. Larger fixed profiles retain demand growth. This trades reserved
bytes for fewer relocations while a leaf fills.

Insufficient capacity, splits and cross-slab rebalance can still repack bounded
affected contents. Variable-width or reference-bearing values retain the packed
slab path and its reference ledgers. This is not a claim that every mutation is
a narrow write. Large immutable payloads can instead be Blob handles.

Never-promoted compact maps use ungrouped buddy index and payload allocations
without group controls or reservations. Promotion copies their bounded contents
into automatic index/payload groups and releases the original blocks in one
command. Payload groups are unnecessary until actual payload or reference bytes
exist. Previously promoted maps can retain groups after becoming empty and reuse
them when refilled; physical cleanup remains explicit.

This policy arose from measurement: eagerly grouping every tiny map inflated
1,000 eight-entry maps to about 3.05 MiB. Delaying groups restored approximately
1.03 MiB while retaining key/value separation.

Map cursors are owned continuation state, checked against resource identity and
mutation revision. They can be resumed through a fresh read view, including after
reopen if their checked state remains valid. A live Rust borrow is not persisted.
Per-read metadata caches do not authorize stale or foreign cursors.

Cursor leaf decoding keeps owned keys and payload ranges rather than the encoded
key copies needed by mutation. An entry step may fetch a contiguous window of at
most 4 KiB from that leaf's payload allocation into an owned reusable buffer.
Its range is computed from the selected slots, whose physical order need not
match key order. The window can include neighboring values and intervening reference-ledger bytes;
it decodes only the returned value and does not interpret those ledgers. Key-only
steps request no payload. Exact `get`, bounded ranges and allocated `read_page` calls retain selected-value
reads, including checking an upper bound before fetching an excluded value.
This is bounded collection-directed prefetch, not a general Store page cache.

Generated query access carries an opaque proof that its exact scope excludes
Store mutation. Its cursor can reuse initial resource admission without repeating
revision checks for every entry. Raw cursors and update-scoped cursors retain
per-step identity/revision checks before using cached bytes. Uninterrupted
`read_page` and `read_keys` calls likewise reuse admission within their immutable interval.

## 8. Pluggable data structures

The Store supplies checked blocks, subrange reads/writes, allocation groups,
typed resource descriptors, retention and retirement. A collection supplies
node layout, algorithm, bounds, schemas, reference visitation and its public
mutation boundary. It need not store its nodes in Map.

These responsibilities are also crate boundaries. `cdk-rsx-store` owns the two
arenas, shared object engine, codecs, root/module attachments, scoped capabilities
and generic conversion engine. `cdk-rsx-collections` owns standard collection
layouts, algorithms, handles, views and collection-specific conversion helpers.
The dependency points from Collections to Store. Store neither imports those
structures nor lists their concrete types in generated field projection.

The shared `object::Object<T>` primitive belongs in Store because module records
need its compiled fields, allocation reuse and reference accounting. The public
`Cell<T>` in Collections is a transparent facade over that engine. This avoids a
second record implementation and avoids making Store depend on a convenience
collection. Object encoding is explicit; the wrapper does not persist Rust's ABI.

New variable-sized Object allocations reserve initialized headroom within the
smallest buddy class that fits the encoded value plus its 64-byte allocation
header, capped at the type's compiled maximum. Payload-only power-of-two rounding
would incorrectly force some fitting values into the next physical class.
Growing within the declared initialized extent reuses the allocation; exceeding
it allocates the next fitting extent and preserves the resource identity.
Replacement still tests the existing `block_len`, never uninitialized physical
slack. Fixed-size values reserve exactly their representation; empty values need
no payload allocation. This policy serves module records and Cell through their
shared Object engine without changing their codecs or stored contracts.

A collection handle implements `Codec` and, for generated module-field access,
`binding::MemoryField`. Its private scoped view contains
`binding::CollectionAccess<Handle, A>`. The same public capability is used by
built-in and external structures: it lends a reader/writer for one operation,
projects nested handles and supplies immutable-scope authority when the exact
captured scope excludes mutation. Query views cannot acquire write access, and
borrowed readers, writers and views cannot outlive their scope. Generated field
access therefore stays `self.memory.entries()?.get(&key)` regardless of the
crate defining `entries`.

This interface is for trusted code compiled into the canister. An implementation
must validate its resource identity, owner, kind and representation; maintain
retaining edges; bound decoding and allocation; and invalidate cached state when
its proof no longer holds. Unsafe private-link access has additional explicit
liveness and ownership obligations. Module privacy protects ordinary service
composition; it is not a sandbox against deliberately bypassing infrastructure.
No runtime registration, plugin lookup or collection-ID assignment is introduced.

Cross-crate ordinary operations remain generic Rust calls, with small capability
and facade methods inlineable by the compiler. The separation requires no new
persistent indirection, framing or allocation. Those source properties are not a
performance measurement: final Wasm optimization, code placement and IC page
access still need matched qualification. Independent collections choose their own
algorithmic tradeoffs. The [external collection example](../examples/custom-collections/README.md)
implements a structure, scoped view and upgrade adapter using Store alone.

### Direct retained collection representations

The intended public collection choices are **native retained** and **encoded
stable**. Encoded collections on retained backing are deprecated. After existing
applications and benchmarks migrate, remove that construction capability and
its placement options entirely; no compatibility mode will remain. Native
owning values, variable-size data and missing operations must be implemented
within the native family, retaining the shared Store ownership and upgrade
contract. Owning and dynamic native values now have native regression coverage
and [actual IC lifecycle qualification](../../rrt/research/qualification/native-safety-ic.json).
The native RRT applications have matched complete-workload qualification for
the [adopted performance increment](../../rrt/research/perf-round1-ic.md#phase-three-selection-against-exact-current-main)
and the [selected combined phase-four implementation](../../rrt/research/phase4-ic-results-2026-10-19/README.md).
The latter includes behavior corrections, ranked ownership and inline payloads;
its [combined Takt lifecycle rerun](../../rrt/research/qualification/perf-round1-phase4-takt/README.md)
also passes. The subsequent private-head implementation uses the same checked
ownership and upgrade boundaries, with its own
[collection lifecycle](../../rrt/research/native-map-lifecycle-ic-2026-10-19.md)
and [application qualification](../../rrt/research/takt-native-heads-final-2026-10-19.md).
Other ownership/allocation experiments remain separate candidates. Historical
encoded-retained measurements do not measure the native retained implementation.

`retained::Map<K,V>`, `retained::HashMap<K,V>`, `retained::Vec<T>`, native queues,
histories, Cell and immutable Bytes use native
value access under the same Store/root ownership domain. `stable::Map` and the
other explicit stable facades choose encoded stable allocation at construction.
A module can declare `entities: retained::Map<Id, Entity>` beside
`history: stable::Map<Id, Event>` without changing its opaque memory handle,
service binding, root attachment or upgrade composition.

`#[repr(C)] #[derive(Clone, Copy, Retained)]` declares a native value. It needs no
`Codec`. The derive hashes field offsets, size, alignment, names and nested
native ABIs; each collection includes this and its own geometry in its ordinary
handle contract. Native HashMap/Vec also include the segment directory format,
compiled slots per segment and scalar span widths; changing segmentation cannot
silently reinterpret an old handle. Fixed native slots include scalars, booleans,
arrays, records and typed owning handles. Each handle includes the native
ResourceId field offsets and its complete typed descendant graph. An opaque
child-module handle can be stored inside a native map; its memory definition,
privacy, binding and root upgrade composition remain the same as for a stable
parent. Raw resource IDs and ordinary allocator pointers are not native values.

`Native` derives an opaque fixed slot for application records and enums. Options
and variants use explicit tags; bounded dynamic fields own immutable native
payload resources. Short byte/text values fit inline, and empty vectors need no
payload resource. Native Cell stores the slot directly. Hot heads can hold shared
payload handles so updating a counter does not reconstruct the input. Collections
may also store these immutable slots inline to avoid a Cell per record. Scoped
memory `lower`/`lift` resolves those values within the existing capability; it
does not expose a second store or module access system. Materializing dynamic
application values may copy payload bytes but does not run their canonical Codec.

Ordinary BoundedBytes/String remain owned Vec/String values with deep Clone.
Their private soft origin can reuse unchanged external NativeBytes in the same
Store opening after identity, owner, liveness, revision, kind, schema, storage
and root admission. Reopening invalidates these hints. They pin no resources
and never enter codecs, Native ABIs or contracts. Actual Read/Write scopes
forward the optional stamp; constructor, migration and custom adapters default
to copying. Raw mutation of immutable NativeBytes must publish its resource
revision even when observers are detached owned snapshots carrying hints; a deep
Clone is not an exception to the unsafe mutation contract.

`retained::ValueSlot<T>` is an immutable native payload value for heads that
benefit from avoiding a separately owned Cell. One compiled policy embeds native
slots up to 384 bytes and uses an ordinary Cell for larger slots, preserving the
payload allocation bound. Concrete Native/Retained derives and scalar slots
select exact backing bytes for the native slot or the 32-byte Cell handle.
Generic and custom Retained implementations use a conservative 384-byte buffer;
they do not automatically gain an exact buffer merely by being instantiated.

The associated buffer is sealed, initialized and pointer-free. Retained's
unaligned I/O keeps fallback storage independent of the payload's alignment.
Build-time checks prove the buffer holds the selected representation. There is
no runtime representation tag or consumer feature flag. ABI2 includes the actual
buffer size/alignment, inline policy, selected representation and complete typed
child contract. Old fixed-buffer ABI1 images are rejected before interpretation;
no compatibility reader is retained for that abandoned prototype.

Copies preserve owning aliases and multiplicity through the containing head's
normal tracked mutation. ValueSlot has no Codec or independent mutable identity.
Scoped `service(&slot).get()` lifts a detached value without exposing Store.
Per-command finalization and bounded reclamation remain ordinary Store operations.
The [combined qualification](../../rrt/research/final-compact-body-qualification-2026-10-19.md)
covers fitting owning slots, 64-KiB fallback, alias multiplicity, reattachment,
stale copies, late traps, changed-binary KEEP, rejected contracts and partial joins.
Application performance is measured separately from those lifetime checks.

The earlier [generic-const compiler probe](../../rrt/research/compact-value-feasibility-2026-10-19.md)
was rejected because downstream crates also needed unstable generic_const_exprs.
The implemented [associated-buffer route](../../rrt/research/selected-value-storage-route-2026-10-19.md)
selects concrete buffers in derives while exposing an ordinary associated type
to generic users. Its conservative generic/custom buffer is a current compiler
tradeoff, not a second persistence mode.

`ByteSlot<N, TEXT, INLINE>` separately gives library authors a compiled inline
byte capacity, defaulting to 32 bytes. Larger actual values still own native byte
storage; inline capacity is not a payload admission limit. Capacity, text/bound
semantics and external identity layout participate in its contract. Reactor uses
256-byte body slots while keeping route and operation identifiers compact. Its
widened incoming, completion and publication records use IndirectMap's compact
key/address index and private value slots, avoiding fifteen wide values in each
tree node. This policy improves the measured heavy workloads but has small- and
large-payload regressions in the focused matrix; it is not a universal optimum.

A [field-change diagnostic](../../rrt/research/native-cell-field-edits-2026-10-19.md)
finds many wide Takt Node publications that change small flat fields or a subset
of an initialized optional task. Those extents estimate byte work, not measured
savings. No projection API is selected. Native root access now borrows a bounded
slice of the current retained region. Store no longer copies root payloads into
a control cache or refreshes those copies after native mutations.

The first [direct Cell read screen](../../rrt/research/native-cell-cache-2026-10-19.md)
rejects a metadata-plus-direct-block variant: it removes cached payload refresh
reads but regresses native time, including large values already uncached by the
control. Its extra admission calls and changed native getter inlining prevent
attributing the result to cache policy alone. That historical variant is not the
current implementation: the current path retains typed root admission and removes
the extra payload image for all native roots.

Takt embeds immutable Data, Error and prepared Request values using
`ValueSlot<T>` and its shared 384-byte selection policy. Larger native slots
retain ordinary Cell storage. The Request envelope and argument bytes remain
immutable, and getters still materialize owned snapshots only when needed.
Replacing the earlier private Cell<Request> changes the complete Takt memory
contract: old layouts are rejected before typed access, with no compatibility
reader or prototype migration. Private node and execution records and parallel
outcomes use NativeMap. Repeated saved
transitions copy the admitted slot, with exact dynamic owning aliases tracked by
the containing record. This removes a separate payload resource for small values
at the cost of larger heads. The historical fixed-buffer [Takt experiment](../../rrt/research/takt-embedded-payloads.md)
passes 54 native Takt tests. A matching host screen lowers median work time by
about 37% for a 304-byte slot with an external child; a 1 KiB fallback slot costs
2–4% more host time and 16.2% more allocated bytes. These are native screen costs,
and do not predict IC savings by themselves. The selected combined implementation passes
the full matched heavy and populated Chat performance gates, plus the focused
ValueSlot and Takt lifecycle gates. None of these establishes complete Motoko
feature parity.

A [native head-storage screen](../../rrt/research/experiments/takt-head-slots/README.md)
tests removing Takt's private Node and Execution Cell resources by storing their
wide slots directly in a native map. It rejects that representation: the B-tree
reserves fifteen full values per node, increasing singleton allocation from
23,296 to 52,224 bytes for the 1,632-byte model and regressing one populated
creation case. Faster host lookups do not establish lower complete-call costs.
The implemented alternative separates the compact index from wide values.
`retained::IndirectMap<K,V>` owns both under one resource: the existing native
B-tree indexes reference-free keys to private fixed slots. These addresses never
escape as application identities. Its contract and ownership rank include the
actual K/V types and private storage geometry. Mutations account for owning-edge
multiplicities before publication; removal reuses slots and eventual retirement
uses the Store's bounded cleanup. Existing inline Map shares the tree engine.

`retained::NativeMap<K,T>` adapts this layout to domain values through `Native`.
It lowers before resolving a current slot and lifts detached values through the
current scope. Its compiled slot bound does not limit immutable fields that use
the ordinary Cell fallback. Replacement of a missing key does not insert it;
replacement does not provide an independent per-entry identity across key reuse.
Applications needing independently shared mutable values still use typed Cells.
The ordinary opaque memory handles and generated field projections are unchanged.
IndirectMap selects the unit or boolean result of put/replace inside its
mutation callback, avoiding return of a discarded wide previous slot. It still
reads the old slot for exact owning-reference reconciliation, but statically
reference-free values skip that read for put/replace. It publishes the same
revision; insert/remove continue to return the old value. The
[combined qualification](../../rrt/research/persistent-request-origin-mapper-2026-10-19.md)
records complete heavy Four and Chat costs, actual changed-contract rejection,
maximum-size request KEEP and the retained native large-request regression.

Takt's private execution and node keys are monotonic logical identities; neither
their addresses nor mutable Cell identities are public. They therefore use this
pooled representation without changing callback addressing. Each execution still
owns its separate node map, so forgetting it detaches that graph without a global
scan. Terminal completion replaces an empty node map to retire its warm slab;
running graphs retain their pools. Physical handler ownership remains in its
separate ledger. Typed migration rebuilds the destination representation through
the same collection API. This replaces the prototype layout directly, with no
compatibility adapter for its earlier private Cell heads.

A node owns one immutable input snapshot for its current visit. Its task uses
that same snapshot for handler launches, retries and reply decoding. It does not
persist a second copy or a second owning occurrence. Advancing replaces the
input and clears the previous task together. Typed migration converts that input
once, retaining exact saved requests and the existing unresolved-effect fences.
Definition kinds are fixed: task steps cannot become data-changing timed waits;
the JSON generator establishes that contract before emitting executable arms.

Parallel outcomes likewise have private branch keys rather than independently
shared mutable identities. Their NativeMap owns the outcome slots and their
exact external references. Publication precedes the remaining-count decrement
and child removal; ordered reads still choose the first declared failure.
Joining checks ordered native outcome tags before lifting payloads. A failure
lifts only the first declared error; successful joins materialize their final
ordered data vector directly, without an intermediate vector of application
outcome enums.
Migration lowers converted outcomes before publishing map entries. Small joins
can use more space because the private slab has a 4 KiB minimum. The
[native comparison](../../rrt/research/native-join-results-2026-10-19.md) records
that tradeoff; the [actual partial-join KEEP gate](../research/experiments/partial-join-ic/README.md)
qualifies partially completed joins, large owning fallback values, branch order,
terminal preservation and bounded reclamation. This replaces the private
Cell-result contract without an old-layout reader or migration adapter.
The [selected full-workload qualification](../../rrt/research/qualification/takt-join-results-full-ic-2026-10-19/README.md)
also covers the existing typed-migration, unresolved-handler and rollback gates.
Application speed and small-join space tradeoffs remain separate from the
collection's lifetime guarantees.

Bounded natural numbers use a distinct native numeric slot: up to 32 actual
magnitude bytes fit inline, and larger magnitudes own immutable native bytes.
A large declared bound does not reserve that many bytes. The native contract
includes both numeric meaning and the bound, preserving full 256-bit financial
values and larger admitted values without routing through their wire codec.

Native reads interpret only initialized live slots. Every unsafe `Retained`
writer initializes its complete physical extent, including padding and inactive
payloads, without copying uninitialized Rust bytes. Generated records clear only
the compiled gaps between fields and their trailing padding. Generated enums and
options clear only tag padding and inactive payload bytes; active children
initialize their own extent. An enclosing writer never clears an active child
again. Native lowering and lifting inline across their collection boundary so
the optimizer can remove intermediate slot images. Generated enum slots are private
to a child module so safe application code cannot forge a tag/payload mismatch.
Cold continuation decoding validates representation before a native read.
Ordinary accesses do not scan values or revalidate the whole graph. These native
extensions replace missing functionality rather than preserving an encoded
retained fallback.

Store's public collection-author API lends checked retained blocks or an unsafe
scoped arena capability. The latter admits one resource and allows its trusted
implementation to follow its own live private segment links. The exclusive
write borrow excludes growth, reentry, retirement and aliasing references until
the callback ends; mutation errors abort. The unsafe native arena callback does
not publish an additional descriptor revision: collection authors must not retain
revision-dependent observers across a direct mutation. Managed object/block writes
and allocation retain their own revision rules. Private links must remain inside
that resource's live payloads. Selected bounds are checked without scanning all segment metadata.
This is a capability extension, not a second allocator or ownership graph.

Native Map is an ordered B-tree. The integrated implementation uses separate
segmented pools for leaves, bottom branches and higher branches, concentrating
upper routing levels independently of the numerous bottom branches. Its native
count/height header preserves allocation-pool selection through splits, root
collapse and free-slot reuse. FORMAT 5 starts each pool with one node and grows
geometrically before using the usual segment size. Small nested maps therefore
avoid a full segment on their first insertion; existing nodes do not relocate.
Native tests cover this extension. Earlier FORMAT 4 independent-call measurements
and actual incompatible-format rejection are recorded
in the [selected qualification](../../research/experiments/2026-10-18-retained-upgrades/selected-qualification.md).
Leaves omit child slots; branch allocations stay together. A 32-bit private link
stores the retained byte offset divided by four and a branch/leaf tag; node
strides round to four bytes. Allocation verifies representability and alignment
before publishing a segment. Reads decode the offset directly and check the
selected node extent/count, without loading a segment directory. The directory
is used when allocating new node slots. This relies on the same trusted private
owned-live-payload invariant; it is not a full corrupted-image validator.
The root directory, all three pool geometries, count/height encoding, links and explicit format are
bound into the native collection contract. Relative offsets survive backing
relocation and KEEP; no host pointer is persisted. Native HashMap
uses open addressing, backward-shift deletion and rehashing growth. Hash/key/value
spans are grouped into small tiles within each segment: up to sixteen slots and
roughly one KiB per tile, with one slot for larger native values. A successful
lookup reuses one selected-segment proof for its hash, key and value. Tile geometry
is part of both compiled native contracts. This improves field proximity without
adding allocations or expanding the directory; tracking-region alignment still
depends on the actual arena address. Native Vec uses directly indexed slots in
growing segments. HashMap and Vec iterators retain their selected segment bounds
inside the immutable scope instead of reloading the directory for every element.
Map/Vec growth need not copy their existing payloads. The shared allocator's
one-MiB allocation ceiling does not bound total collection size. Batch
`with_reader`/`with_writer` callbacks reuse one admission for a hot loop; ordinary
single-operation methods retain the usual scoped field syntax. No borrow crosses
an await or becomes a persistent pointer.

Unchanged native handles survive KEEP by adoption. A changed native ABI is
rejected unless a typed upgrade is declared. `UpgradeRetained::rebuild_retained_map`
uses the existing bounded alias/continuation/cutover engine, batched source reads
and target writes; only its saved continuation values use a private codec.
Changed HashMap/Vec element layouts still require an authored conversion adapter.
Logical insert, replacement and removal collect child-edge deltas while the
arena is borrowed, then apply them through Store after that borrow ends. Unchanged
references cancel; new edges are retained before old ones are released. Native
replacement first uses a compiled `Retained::same_references` proof: generated
records compare only owning fields, enums compare their active payload, and
typed handles compare complete resource identities. An unchanged proof skips the
temporary edge buffer and sorting, while ordinary checked payload mutation still
runs. A conservative false result retains full delta collection; true must prove
identical edge identities and multiplicities. No persisted layout, root contract,
runtime admission check or ownership graph changes. Physical
node moves, rehashing and segment growth do not change ownership. Reference-free
slots compile out this accounting. Owning clear visits live values and releases
their edges; bounded prefix operations limit one maintenance call. Last-root
detachment invokes the existing bounded reclamation machinery. Saved native
conversion continuations also visit and retain their child references.

The [direct retained guide](../docs/retained.md) specifies eligibility, authoring
and remaining limits. The [IC review](../../research/2026-10-18-retained-native-ic.md)
and dedicated PocketIC benchmark distinguish new correctness/performance evidence
from prior encoded-collection qualification. Native access removes element codecs;
it does not remove IC memory-region tracking or establish universal heap parity.

V1's standard collection crate includes:

| Structure | Implemented representation |
| --- | --- |
| retained::Map / HashMap / Vec | Direct native B-tree, open-addressing table and segmented slots, including typed owning handles |
| retained::Deque / HistoryRing / AppendLog | Shared segmented circular queue engine, bounded histories and monotonic append positions with prefix pruning |
| retained::Cell / Bytes | Native value slots and immutable raw payloads in the shared ownership graph |
| Encoded Map / Set | Compact and B+ forms, separate index/payload, ranges and key cursors |
| HashMap / HashSet | Local hash-trie growth, exact collision chains and unordered traversal |
| RadixMap | Compressed byte prefixes, adaptive private nodes and ordered prefix/range traversal |
| BloomFilter | Split-block approximate membership, sparse directory and logical epoch clearing |
| Cell | Independently mutable compiled object or bounded variable record |
| Deque / Queue | Chunked endpoints, lazy radix chunk index, bounded prefix pruning |
| HistoryRing | Indexed retained window, durable absolute sequences and seekable scans |
| AppendLog | Absolute append positions, indexed paging and bounded prefix pruning |
| NodeStore / NodeId | Typed recursive logical nodes with explicit owning-store lifetime |
| Blob / BlobBuilder | Immutable chunks, incremental construction and radix-indexed reads |
| RTree | Independent spatial nodes, quadratic splits and bounded intersection cursors |

The R-tree already demonstrates a structurally different plugin. It admits the
public resource and checks the root when starting traversal, then uses the common private author interface for
compiled 400-byte descendant nodes. Internal writes publish revisions and frees
remain checked. Its owned search continuation can survive reopening; a transient
per-frame proof permits private access only while its tree identity, revision and
query remain valid. Decoding clears every frame's proof, so each supplied frame takes
its own ownership, incarnation and exact-extent admission when reached. Checking
one frame does not authorize another decoded frame. No proof is serialized.
Each decoded node uses a bounded nine-entry array and an occupied length. At
most eight entries are persisted; the ninth is temporary split workspace.
Decoding fills a caller-owned node and returns only success/failure through the
byte callback. Search and root collapse reuse one buffer outside their loops.
Removal fills caller-owned storage and returns whether it found a match. Each
branch reuses one child buffer across candidate subtrees and consumes its contents
only after success. Insertion and splitting still carry owned node results.
The transient node occupies 448 bytes on the supported 64-bit targets, and
recursion is limited to 64 levels; neither establishes an exact emitted-stack or
temporary-allocation bound. Persisted nodes remain
400 bytes, and encoding, admission, ordering and node-load budgets are unchanged.
A future specialized R-tree could group bounding-box nodes separately from object
records; it can use the same placement API without adopting Map's slab format.
Deque and history use a lazy radix-32 chunk directory for indexed lookup and
seek once before linked scans. AppendLog reuses that engine with absolute
positions and bounded explicit prefix pruning. Log and Ring publish their next
absolute position in the shared mutation metadata update. Ring eviction and append
carry one current metadata/header state through the operation, and prefix pruning
publishes its final state once. Reference-free discarded values need not be
decoded; reference-bearing values still release their counted edges. The engine
uses eight-byte internal links, a 56-byte sequence header, 256-byte radix nodes
and 16 bytes of chunk links. Fixed object values of at most 64 bytes occupy exact
slots without a per-value length word; other inline or external values retain
bounded framing. The full indexed engine, cursors, prefix pruning and reference
ledger remain in use. The tail position is derived from the first occupied slot
and resource length instead of being persisted twice. A tail push/pop within its
current chunk updates the value and resource metadata without rewriting an
unchanged header. Front movement, structural changes and full-ring overwrite
still publish the affected header. Public resource and external allocation identities keep
their generation checks. Chunks and radix nodes now occupy resource-private pool
slots; the header and external values remain checked buddy allocations. Ordinary
cursor steps lazily copy the live chunk suffix into an owned byte window and
decode only the requested value. The window covers at most 32 slots and 2,304
initialized bytes; a `u64` window needs at most 256 bytes and external descriptors
at most 512 bytes. Its initialized high-water length is reused across chunks.
These are logical window bounds, not allocator-capacity or transient-peak claims.
Prefetch does not decode future values, retain references or fetch external
payloads. Pages keep exact requested slot-run reads and invalidate any existing
window before advancing; an empty page does neither. External payloads retain
their individual checked reads. Raw/update admission precedes cached-byte use,
and immutable queries use the existing sealed scope proof. The compiled
placement policy gives radix nodes the chunk's slot class when that chunk
payload is between 256 and 512 bytes inclusive. Their logical payload remains
256 bytes; sharing the bounded class lets related index and data allocations
reuse the same slab stream. Outside that range radix nodes request their compact
256-byte slots, avoiding amplification for wide or tiny chunk profiles. This is
one deterministic collection policy over the shared pool, with no application
setting or alternate legacy mode. Raw and update-scoped steps keep their
per-step revision checks; scoped queries can reuse their immutable admission proof. Prefix truncation and Log pruning share one
admitted state, clear/discard a span without decoding reference-free inline
values, and publish the final header/metadata together. External values and
reference-bearing entries retain their required individual release work. Allocation,
freeing and graph work can advance revisions separately. R-tree deletion condenses the
affected path, reinserting entries at their original level without flattening
healthy subtrees; all node loads consume the deletion budget. NodeStore provides
a finite schema for typed recursive logical links without introducing cyclic
resource ownership. The R-tree spatial policy uses area enlargement and area first,
then exact half-perimeter ties for degenerate bounds. Quadratic seed selection
and distribution likewise distinguish distant collinear entries without changing
rectangle semantics, duplicate handling or cursor budgets. These spatial
heuristics belong to the collection, not the allocator.

HashMap consumes a stable64-bit hash through a sixteen-way directory with
32-group leaves. Both node forms use a 776-byte layout. Splits redistribute a
bounded set of distinct-hash groups rather than rehashing the whole collection.
Equal hashes still require full key equality; collision chains can be linear.
HashSet reuses this engine with unit values.

When both compiled object widths are fixed, their sum is at most 16 bytes and
both reference depths are known zero, a singleton group stores the key/value
object encoding in its existing sixteen-byte entry area. A four-byte leaf
bitmap distinguishes inline pairs from external links; zero-width and all-zero
encodings are valid. This profile includes eligible derived records and uses
`encode_object`/`decode_object`, whose bounds are independent of canonical
encoding bounds. A full-hash collision promotes the old object bytes into an
external chain without decoding its value; that chain may remain external after
shrinking. Other profiles use canonical external
entries with their saved reference ledgers. Small external entries use pools;
large ones retain checked allocations. Replacement preserves the stored equal-key
representative and reference multiplicities.

Point routing borrows encoded nodes and returns an owned group, without a node
vector. Inline pairs need no separate entry read. External fixed key/value
prefixes through 256 bytes can be fetched together; other profiles read the
selected value separately. Equality precedes value decoding. Contains never
decodes a value, although an inline pair's bytes share its node read. Hash format
3 includes geometry and the inline profile; eligible types also contribute their
object schemas and recursive object contracts. Superseded prototype formats have
no compatibility reader. These remain unordered maps, not a worst-case
constant-time or collision-resistant index.

Fitting inline mutations retain admitted encoded leaf positions instead of
building a decoded group vector. Replacement writes the sixteen-byte pair area;
a new distinct-hash group appends its hash and pair and updates the leaf header.
The existing multi-range publication writes those bytes and resource metadata
together. Equality, the stored key representative, callback rejection and
revision checks retain their ordinary semantics. Full leaves, exact-hash
collisions and external entries use the established structural algorithm and
reference accounting.

HashMap and HashSet also accept an owned `extend_batch` array of at most 64
entries, with the bound checked during compilation. Owning the array before
borrowing the writer prevents iterator callbacks from reentering storage. The
selected public path retains ordinary insertion order inside one scoped writer,
including narrow writes for eligible inline profiles. This avoids changing
allocation history merely because the input was supplied as an array. Equal
keys preserve their stored representative; HashMap batches keep the last
supplied value, while duplicate HashSet keys do not change the collection.
Arbitrary streaming `extend` remains a separate operation with its existing
iterator contract. No reservation hint, persisted batch mode or allocation
policy flag is added.

Key-preserving HashMap conversion scans its frozen source directly, carrying the
located entry instead of looking the same key up again. A fresh target receives
each key once, so the adapter omits a separate destination membership probe.
Target insertion still uses the ordinary algorithm in source-cursor order;
regrouping writes changed later placement costs in the rejected experiments.
Active nested-entry replay reconstructs that entry by its durable key. Ordinary
cursor revision checks remain unchanged, and full-hash collision-prefix
resumption can still be quadratic across many bounded turns.

HashMap/HashSet `clear(budget)` drains entries directly in cursor order through
the directory, avoiding repeated first-key lookup and keyed removal. Each removed
entry consumes one budget unit; traversal stops before later children once that
budget is exhausted. The compiled hash-directory depth bounds recursion. Saved
external reference ledgers release every key/value occurrence without decoding
keys or values, hashing or equality checks. Inline pairs need no separate entry
free or reference release. Surviving partial leaves and changed ancestors
are written once during that traversal, emptied nodes are freed, and the final
root/length publication preserves resource identity. One bounded stack buffer
holds up to 64 external-entry or node-slot addresses across the traversal.
References release before queueing; addresses remain allocated until an explicit full or final-partial
flush through `free_private_slots`. Drained nodes queue after descendants. No
codec callback or private-slot allocation intervenes; occupied bits keep queued
backings live. Ordinary large entries and the root retain checked frees.
The entry budget is independent of buffer size. Backing cleanup, ordinary frees
and reference updates can publish further revisions; this is not one total
metadata write.
Zero budget remains a no-op. No callback runs between removing a child and fixing
its parent; mutation failures trap under IC rollback. The public API is unchanged.

RadixMap orders bounded byte keys lexicographically and compresses common paths.
Its sparse node capacities are 4, 16 and 64, with a dense 256-child form. This is
an adaptive byte-radix design, not an ordered-codec assumption for arbitrary Rust
types. Empty keys, zero bytes and keys that prefix other keys are distinct.
Prefix and lower-bound traversal prunes irrelevant subtrees; key-only access does
not decode values. A private compile-time cursor projection omits the returned
key clone for value-only streams while retaining the working key for bounds and
order. Key and entry streams keep their owned-key path and the same revision
checks; no public iterator option or new framework is required.

Mutation routing borrows node bytes and materializes a complete node only when
structural repair needs it, within the same read callback. Ordinary descent and
terminal updates avoid collection-owned prefix and child vectors; overflow
prefixes keep their existing additional checked read. Replacing a terminal, or
removing one with at least two children, writes only its twenty-byte presence and
value area. Leaf deletion, splits, child changes and unary compression retain
the established structural paths. No backing borrow crosses mutation.

Descent records the admitted ancestor, exact child-slot offset and
complete tagged child link. Saving a child at the same link skips parent
publication; a relocated child changes only that eight-byte slot. Exclusive
synchronous traversal keeps the live ancestor's layout stable, with no callback
or backing borrow crossing the edit. Removing a child still loads and repairs
its parent for occupancy/compression; root changes publish normally. Existing
child writes/frees and final metadata preserve revision invalidation and value
reference accounting. Removal path records are 32 bytes per ancestor, bounded
by the compiled key limit (at most 4,096 edges): up to 128 KiB of element storage
before vector capacity and allocator overhead. Committed-memory snapshots do
not establish the transient peak.

For compiled fixed object widths through 16 bytes and known zero reference
depth, the existing sixteen-byte value area contains the object encoding itself.
Ordinary derived records qualify without a custom wire codec; object widths and
canonical encoding bounds are independent. A
separate terminal-presence byte distinguishes absence from unit or all-zero
values. Node geometry is unchanged. Radix format 4 incorporates this compiled
profile, width, object schema and recursive object contract into its identity.
Other profiles keep canonical external encodings and their reference ledgers.
There is no old-format reader.

Other values remain separate from routing and overflow prefixes. Complete
external encodings through 1,024 bytes, including the eight-byte header and
reference ledger, use resource-private power-of-two pool classes; larger values
keep ordinary checked allocations. A tagged external reference carries either
its exact initialized encoding length or its complete ordinary allocation
identity. Codecs never receive capacity slack. Replacement retains new reference
occurrences before releasing old ones, including across storage classes; the
enclosing IC message publishes the change atomically. These cutoffs belong to
the collection policy, not the shared allocator.

Hash collections and BloomFilter require the explicit `StableHash` contract.
Equal keys must have equal, upgrade-stable hashes; `HASH_SCHEMA` participates in
their recursive contracts. The opt-in default uses fixed XXH64 with seed zero
over canonical codec bytes. Its `HASH_SCHEMA` identifies the hash projection
independently of `Self::SCHEMA`; the collection graph separately includes the
canonical key representation, even when Hash stores object slots. Custom
projection salts must preserve that separation to permit recursive key types.
Built-in scalar and byte/text projections are fixed
separately; tuple and option projections compose child hashes. Handwritten
equality and hash compatibility remain author obligations, not a runtime scan.
Changing the hash mapping requires rebuilding from keys; Rust's unspecified
default hash behavior is not a persistence contract.

BloomFilter retains bits, not keys or their references. Its type contract
includes the key graph for hashing, while its reference-depth graph omits those
non-retaining key dependencies. Under a valid hash
contract, successfully inserted keys have no false negatives until clear; a
negative result rules out membership. Positives may be false positives. Capacity
and seed are saved configuration, not an exact item
count or promised false-positive rate. Clearing advances a checked epoch and
retains allocated pages for reuse; it is not physical reclamation. Detaching the
filter uses normal resource retirement. Changing its hash or shape requires an
authoritative source of keys. Hash and Radix bounded clearing instead removes
entries and releases their references; entry budgets are not instruction limits.
The [collection guide](../docs/hash-and-prefix.md) describes the scoped API and
root-owned module composition.

Collections trap on persistent mutation failure; the IC restores the execution.
Detached edit callbacks and preflight checks may return ordinary errors before
performing persistent writes.
Custom codecs and reference visitors must be bounded and truthful. A plugin
cannot bypass these contracts merely because its algorithm is specialized.

## 9. Codecs, aliasing and lifetimes

Persistent codecs describe owned `'static` types; borrowed execution views are
not storage values. Plain `#[derive(Persistent)]` generates little-endian record/variant codecs,
structural schema fingerprints, size bounds and durable-reference visitors.
No ordinary record declares a family or revision. `Record` exposes structural
reflection; `MemoryContract: Record` adds a positive `VERSION` for a complete
memory boundary. `#[derive(MemoryContract)]` generates that declaration for both
children and actor roots, inferring the revision from the enclosing `vN` module
during constant evaluation. It forces the revision, object contract and complete
codec validation to evaluate during compilation, even if a concrete boundary is
unused. Generic library boundaries are also supported: the module revision is
checked immediately, and the instantiated recursive representation is evaluated
at the concrete root/resource boundary. Type and const parameters preserve their
Rust bounds; their actual field contracts determine the signature. Low-level
generated/test contracts may implement the trait directly.
Instantiated generic records provide the same compile-time type anchors as
concrete records, allowing the graph memoizer to reuse repeated closed subgraphs.
Type IDs recognize compiler-local nodes; they are never persisted or included in
contract hashes. This avoids repeated generic DAG expansion without weakening
recursive contract checks or adding runtime work. Large composed roots can
exceed rustc's heuristic constant-evaluation budget while computing SHA-256;
generated hash constants allow that lint locally, retaining the explicit
256-edge depth limit, 16,384-visit limit and all codec/layout validation.
Compact schema IDs reuse the completed contract hash instead of computing it
again. These are compilation costs; signatures contain no runtime reflection.
The pinned shell and application builder select Cargo content fingerprints for
Rust compiler inputs. This prevents older source timestamps in a different
checkout from reusing an incompatible derive or library artifact, while identical
inputs can remain cached. Both the checksum feature gate and `build.fingerprint`
selection are required by the pinned Cargo. Build-script `rerun-if-changed` inputs
still use mtime checks; content mode alone does not qualify generated-file input
freshness. Source receipts and separate generator checks remain necessary.
`actor_memory!` separately supplies the actor's installation behavior. Field and variant identities are
derived from their normalized Rust names during macro expansion using a frozen
32-bit polynomial hash. All IDs within one schema are checked for collisions;
ambiguous schemas fail compilation with both names identified. There are no
manual numeric tags, runtime name hashing, string lookup or runtime sorting.

The canonical value codec encodes record fields in generated-ID order with fixed
integer IDs and bounded lengths. Maps and variable object-field tails use that
codec. Enums use dense zero-based wire ordinals in that same
canonical logical-ID order, preserving efficient integer dispatch. Logical
variant IDs remain available through schema introspection. Whole normalized names
also contribute to the compile-time schema fingerprint, so substituting a name
with the same 32-bit ID does not by itself preserve the schema. The existing
64-bit `SCHEMA` remains the compact value/resource check. Root binding additionally
compares `Codec::OBJECT_CONTRACT`, a domain-separated SHA-256 digest computed at
build time from the actual stored object representation and recursively included
child representations in a finite descriptor graph. Recursive type edges emit
structural backreferences instead of recursively evaluating child constants.
Each contract or reference-depth traversal permits 256 active descriptor edges
and 16,384 visits; exhaustion fails compilation. A compile-time cache reuses a
subgraph digest only when the active ancestry cannot change its backreferences.
Eligibility scans count toward the visit budget; these bounds measure traversal
work, not just distinct types. No schema cache or graph traversal runs at binding.
The canonical value identity remains `Codec::CONTRACT`. A
collection handle includes the contract of the representation it actually stores:
Encoded Map uses its key/value wire contracts; Cell and encoded sequences use
object contracts. Direct retained Map/Vec use native value ABIs; retained HashMap
also includes its key hash contract. `ModuleRef` incorporates the child revision. This is a strong digest,
not mathematical collision freedom, a heap-content hash or proof of handwritten
codec correctness. Custom composite codecs must propagate their child contracts;
opaque codecs and fixed library layouts retain their trusted schema declarations.
Canonical framing and migration alias checks still use compact `SCHEMA`;
object admission derives its compact schema from `OBJECT_CONTRACT` alone, so
object-backed handles follow the representation actually stored. A canonical-only
custom-codec change can therefore leave a child object's identity unchanged.
The root catalog still separately checks the root's canonical `SCHEMA`.

An ordinary record's structural fingerprint describes the encoding domain,
member IDs, normalized member names and nested codec schemas. Its Rust type
name, source path and enclosing memory revision are excluded. `ModuleRef<R>`
is a distinct version-checked wrapper: its nested codec includes `R::VERSION`
and the child's object representation graph. Two separately declared Rust types with identical shapes
therefore share a codec; Rust's nominal type checking still distinguishes their
values. Matching recursive graph shapes likewise ignore Rust names; equivalence
between differently unfolded self-recursive and mutually recursive graphs is
not guaranteed. There is no hidden per-type family registry. Declaration order can change
without changing the representation; renaming a field or variant is a schema change. The naming scheme adds no runtime hashing
cost and changes neither record framing size nor enum-header size. It cannot
establish speed for every workload: bounded encoding, copying and storage access
still contribute. See [automatic field identity research](../research/automatic-field-identities.md).
Native struct layout, pointers, closures, Vec allocation headers and TypeId do
not establish the persistent representation.

The explicit object ABI accompanies the canonical value codec. ABI version 2
adds `OBJECT_PREFIX_SIZE` and `OBJECT_MAX_SIZE` alongside `OBJECT_SIZE`,
`OBJECT_ALIGN` and `OBJECT_CONTRACT`. Derived records use canonical field order
and constant prefix offsets; enums use
an explicit tag and aligned payload. All leaves have explicit little-endian
encodings, and alignment is at most eight bytes. Layout version, size, alignment,
offsets, tags and recursive member identities participate in the object contract.
Build checks force nested layout bounds and alignment validation.

Bounded text and bytes with a capacity at most 256 bytes have an inline length
and reserved payload. Larger bounded values and custom variable codecs retain
their variable representation. A derived mixed record places each fixed field
inline in a compiled prefix and gives each variable field an eight-byte
`u32` offset/length descriptor there. Canonical variable encodings follow the
prefix in deterministic field order in the same allocation. `OBJECT_SIZE` remains
`None` for these records; the prefix and maximum describe actual bounds rather
than pretending that variable data has a fixed size. Decoder checks enforce
descriptor order, bounds and complete consumption. Fixed prefix fields support
narrow access, including beside large variable fields. Variable-field access
still decodes/rebuilds the complete object; it is not independent allocation per
field. Existing handles to Cell, Blob or collections remain appropriate when
independent data identity or growth is useful.

Structural equality does not establish semantic equality. Changing an integer's
units can preserve its bytes while requiring conversion. The complete memory
revision captures that change and must advance explicitly. An index key's ordering
is also a semantic contract outside the codec fingerprint: reordering fields of a
key with derived `Ord` may preserve its codec while changing comparison behavior.
Such a change requires an index rebuild through a versioned conversion. See
[structural schemas and memory revisions](../research/structural-schemas.md).

V1 supports exact-schema reopening. Unknown fields/variants or changed dependent
representations are not silently accepted as a compatible version. Future
additive-reader policies would need explicit rules. Store's `Codec` and compiled
native ABI describe persisted objects; they are not IC Wire or Candid transport
codecs. Public Wire interfaces, framed peer messages and deterministic
Rechain payloads have separate contracts from the Store encoding used to save
their buffers and handles. Selecting Wire does not re-encode native retained
records or replace Store's codecs.

Opaque byte fields cannot reveal a protocol change through geometry alone.
Current RRT module memories include a zero-extent semantic Wire marker in their
compiled contracts, rejecting roots containing the old queued Candid format
before resume. Producers retain the exact new request bytes for retry and
consumers share the declared Wire contract. There is no old-queue converter,
format autodetection or compatibility reader.

Copying a durable handle preserves alias identity but neither writes state nor
retires it. Persisting typed handles creates counted edges; removing or replacing
them releases the corresponding counts in the same command. Cross-owner and
cross-kernel edges are rejected. Independent resources may share a retained
child under their common owner.

The resource retention graph is acyclic, even when the compiled types are
recursive. A separate compile-time reference graph computes
`Codec::REFERENCE_DEPTH`: plain values have depth zero, records take their
members' maximum, and a resource handle adds its containing resource level.
Recursive ownership paths yield `None`; acyclic fully described contracts retain
a finite rank. Typed resource constructors persist this immutable depth.
A ranked source may retain only a ranked target of strictly lower depth.
The runtime publication check compares the two actual descriptor values; no
ancestor or descendant traversal is needed for this common typed graph. This
checks that a stored/forged handle matches the compiled proof rather than
rediscovering the schema.

Persistent compressed tries count outgoing references for every resource, and
all targets keep exact incoming counts. Ranked targets need no reverse list:
strict descent prevents a ranked node from reaching an unranked node, so a
cycle search beginning at an unranked source cannot encounter a ranked ancestor.
This removes neighboring-edge reads and writes for ranked targets while retaining
alias multiplicity, command-scoped disposal and bounded descendant reclamation.

Graph mutation uses the Write scope's coherent decoded descriptors. A callback-free
retain/release admits each traversed allocation once, retains only decoded path
identities and publishes the changed graph fields and revisions directly. It
refreshes the source descriptor after allocation/free changes its backing list;
no borrowed payload or cached admission crosses application code or an IC entry.
Unchanged native reference multisets and physical value moves already skip edge
mutation entirely. The counted graph remains the bounded, type-opaque cleanup
plan for actual ownership changes. This candidate changes computation, not the
persisted graph format or per-entry memory tracking; its Heavy16 result remains
unqualified until measured against the ordinary feature-off control.

A native-only [degree investigation](../../rrt/research/graph-degree-2026-10-19.md)
measures the population for a proposed first inline ranked edge. Immutable
child/result records often remain singly linked, while reused owning-payload
Node Cells can reach two targets between attaching a replacement and detaching
its predecessor. An allocation bound therefore depends on lifetime peaks, not
only committed degrees. No inline-edge layout is implemented by that probe;
its allocation byte counts are not IC instruction or throughput measurements.

Recursive owned types, opaque `ResourceId` fields and custom codecs without a
finite depth use an exact fallback. Edges to unranked targets additionally link
into the target's incoming list. Publishing `parent -> child`
walks the parent's reverse ancestry looking for the child. It does not scan the
child's descendants. Detached sources, leaf targets and unranked-to-ranked attachments have direct
safe paths; a ranked subtree cannot point back to an unranked source. Arbitrary
shared unranked ancestry is limited to 1,024 distinct visited resources, including
the source, and 4,096 reverse edges per publication. Exhaustion rolls back. A ranked source cannot bypass its
proof by falling back to an unranked target. This is not a promise of unlimited
arbitrary cyclic or unranked graph mutation.

Creating a module establishes its protected owner-root anchor before running
the initializer. Subsequent resources under that owner participate in automatic
graph lifetime accounting. Persisting a handle pins its target. Removing its
last persisted reference, or leaving a new resource unattached at commit, makes
it eligible for retirement. Moving a handle between containers in one command
preserves it; a Rust copy of a handle alone is not a durable pin. Shared children
survive until the last pin disappears. Commit examines only touched candidates.
Ordinary `Actor::update` and `Module::update` perform no physical reclamation
prepass. Logical detach and retirement still finish in the write scope.
The generated actor root publishes its cached retirement readiness only after
that scope and its Store loan have ended. A dormant update compares transient
bits: it does not read the saved retirement queue, allocate or arm a timer.
Physical cleanup follows counted edges, without decoding application values or
tracing the Rust heap. Raw unrooted owners and native hosts retain explicit
maintenance APIs. Actor mode rejects other owners and independent named roots.
The owner-root anchor is immortal. Trusted raw resources may retain it, but
releasing such an edge or reaching it during recursive disposal does not dispose
the anchor. Explicitly retiring the actor anchor remains an error.

Explicit actor maintenance uses the generated `root::reclaim(budget)` outside a
business scope, or `Actor::reclaim` in a native host. It runs one fresh ownership
scope with no automatic prepass and returns `ReclaimProgress { work_units,
pending }` after disposal finalization. `pending` reads the existing owner's
retirement head, including descendants queued by that scope; it needs no graph
scan, additional stored field or second root admission. Budget zero reports
status without reclamation. A turn is an edge, allocation, fragment, control or
descriptor operation, not a whole resource or an IC instruction allowance.
Low-level in-scope `reclaim_step` reports only its own turns: zero can precede
new retirement work at finalization. Deferring that work preserves valid
detach-and-reattach sequences. An empty queue does not mean backing capacity
shrinks or that still-pinned shared children should be deleted.

Ordinary SDK actors automatically drain ready physical work through one
coalesced timer, at most 128 work units per callback. Remaining work schedules a
fresh callback; completion leaves no polling timer. A captured guard exists
before the timer future's first poll, so terminal task failure after rollback
retries with a delay from one second up to 60 seconds. The timer service retains
its direct retry policy for system-transient reject codes 2 and 6. A pending
zero-progress result fails instead of creating an immediate retry loop.

A host with a shared scheduler registers a maintenance driver, then installs
`root::set_reclaim_waker(fn())` during runtime restoration. The notifier only
changes scheduler readiness; it must not synchronously enter Store. This
removes any default reclamation task; the shared timer service may discard one
already-scheduled global-timer entry without running it. The driver uses cached
`root::reclaim_pending()` and calls `root::reclaim(128)` in its own turns. RRT
uses its existing Reactor Maintenance priority. Startup seeds readiness from
the saved actor retirement state and wakes after restoring runtime wiring, so
existing debt does not need a new business update. Installation, actor opening
and root conversion still drain their root queue synchronously before returning;
that lifecycle path is separate from bounded ordinary callback maintenance.
Full-workload closure must include an empty Store retirement queue, including
work deferred beyond workflow and transport completion.

The [focused deferred-reclamation IC gate](../../rrt/research/deferred-reclamation-2026-10-19.md)
passed with fresh wasm64 artifacts on the pinned PocketIC 16.1 server. Ordinary
default maintenance drained a detached 40-document subtree in three idle ticks,
with no business or explicit-reclaim updates. A late detach trap restored the
saved graph and cached readiness. A deliberately held saved queue survived idle
rounds and drained during changed-binary KEEP while preserving a shared child.
The shared Reactor producer also recovered autonomously from an actual first-poll
trap, delivered its saved 19-byte frame once and returned idle without a manual
wake. Native tests cover the default timer's terminal-failure backoff; that
default failure path was not fault-injected on the IC. These are lifecycle and
wake-recovery gates, not a full-workload performance or PageLog qualification.

## 10. Synchronous commands, failures and caches

### 10.1 Build-time contracts and runtime state

The compiler should establish everything determined by the program: field and
variant identities, collision freedom within a schema, canonical encoding order,
codec bounds, finite reference-depth proofs where possible, recursive type-graph digests, memory
revisions, converter signatures, initializer decoder signatures and typed
collection geometry. Explicit resumable plans also compile their code identities.
Ordinary operations should not reconstruct these facts from names,
reflection or schema descriptions. Generated code carries constants and typed
access paths into the executable.

A release may target exactly V1 → V2. The build knows both complete contracts,
all child types and the selected converter. Reading the saved root version and
migration phase confirms the expected predecessor or, for explicit resumable
APIs, the expected job. It does not discover an unknown schema. Catalog binding
checks revision, `SCHEMA` and `OBJECT_CONTRACT`; a job also checks its source/target
contracts against the catalog phase, active resource and generation. Collections
retain their compact kind/schema checks at access boundaries. No runtime schema computation or
module loading is involved, and these fixed header checks are distinct from the
static validation already performed by the build.

Other checks concern changing instances: a saved handle may have been retired,
an operation may exceed its work budget, or an allocation may belong to another
owner. The kernel checks those facts at access or publication. They do not
justify scanning the complete image before each method.

Opening the kernel and locating its root must use persisted direct indexes.
Opening is not a recovery sweep or a comprehensive integrity audit. Reclamation
and migration likewise resume from saved progress and consume explicit budgets.
The distinction is between static contracts, which belong in the build, and
state-dependent invariants, which require bounded checks against the state being
used. Removing the latter would allow stale handles or failed publication to
corrupt the graph; repeating global scans does not make them more effective.

### 10.2 Commands and access caches

`Store::write` supplies owner-scoped access, shared caches and deferred ownership
finalization. It has no undo journal, savepoints or local rollback protocol.
Persistent mutation failures trap; the IC restores the whole execution across
retained and stable memory, including earlier successful scopes. Installation
uses the same enclosing IC rollback boundary. Native recovery tests supply a host
snapshot boundary. Ordinary domain rejection does not itself undo successful
writes: validate business conditions before mutation. A pure `edit` callback can
reject before its detached value is written back.

`binding::Actor` holds the installed root binding and startup service graph.
An update opens one `Write` frame; all views of its services share that frame,
its coherent metadata caches and its pending disposal set. Reads during an update
use the same writer's current facts. A query lends an immutable `Read` instead.
Each collection operation takes a short borrow and releases it before returning.
`edit` holds its exclusive borrow until writeback; reentrant bound operations
inside it are rejected, preventing stale snapshot overwrite. Constructor callbacks
may use their supplied trusted raw writer but must not reenter a bound service.

Trusted raw `Module::update` and `ModuleRef::update` callbacks instead work on
detached record snapshots. Before publishing a changed snapshot, they compare
the record revision with its starting revision. Only a changed revision requires
rereading the record: conflicting nested payload changes abort with `Busy`,
while reference-metadata changes and nested child construction remain valid.
An unchanged outer snapshot preserves nested writes. This guard adds no work to
ordinary bound field and collection operations.

Read and write views cache bounded descriptor and allocation metadata. After a
full descriptor decode and admission, Read retains only resource metadata,
placement, inbound reference count and reference depth. A cache hit uses the
complete resource identity under the unchanged immutable Store/owner scope; a
miss still performs the full identity, incarnation, owner, active-state and
placement checks. Write keeps complete descriptors because its state can change.
This projection reduces transient bookkeeping without eliminating or narrowing
persisted reads, changing cache policy or relaxing compiled contracts. Immutable
allocation entries retain only admitted payload length and control flags under
the full resource/block identity, rather than retaining unused allocator fields.
A cache miss still validates the complete header before projecting those facts.
Store also
lazily caches descriptor-page and owner-metadata locations. Arena geometry is
compiled; admitted arena counts are updated on growth without a location cache.
Caches keep their first entry inline, with bounded tree-backed spill storage;
a small operation need not allocate heap bookkeeping just to validate one resource.
These derived caches are transient and are never authoritative persistence.
Initializing a fresh descriptor page writes its unused slots directly; those
slots have no live identity to admit or cached authority to invalidate. Live
descriptor updates retain their normal cache-coherence path. This avoids
displacing useful admitted descriptors with unused entries, without changing
the persisted layout or adding another cache.
The SDK retains the Store and its bounded location caches between synchronous
scopes, checking it out under an exclusive host lease for each scope. Descriptor
and current-root header misses decode fixed stack buffers; Store keeps
no second cache of raw metadata bytes or overlapping-copy patch index. Native
root access lends its bounded current slice from the same immutable retained-region capability. Object reads
use the backend's bounded byte loan, with reusable scratch for copying backends.
A loan cannot cross growth, mutation, release or its callback. Nested immutable
loans remain valid without keeping a RefCell cache borrow.

The backend `Memory` trait is unsafe: each capability exclusively owns its byte
domains and must supply faithful initialized bytes throughout its lifetime.
Wrappers preserve that authority, and native image clones copy the bytes rather
than introduce another writer. Shared telemetry cannot mutate payloads. The IC
adapters already require exclusive domain construction. This authorizes reuse of
decoded admissions without adding runtime leases or epochs.

Read admission caches, write access proofs and scratch remain scope-local.
Store retains at most 64 decoded write descriptors under its unique backing
capability. A resource slot selects one entry; a collision replaces that entry.
Every hit still checks the complete Store/resource identity, serial, owner and
current liveness. Managed metadata mutations keep cached descriptors current.
Only successfully finalized write scopes return the cache to Store; cached
handles never keep resources alive. Fresh binary startup clears transient state,
and actor installation/open drops constructor or conversion admissions after
root cleanup.

A lazy eight-pointer directory allocates only the eight-entry groups actually
used. The first access does not allocate the full 64-entry table; larger working
sets can use all eight groups. This bounds transient footprint and avoids
repeated descriptor decoding across ordinary calls without persisting access
proofs or adding a second source of ownership authority.

Managed metadata publications update decoded write descriptors directly. There
is no raw-byte cache to patch on every write. Direct payload writers cannot change
that metadata, so there is no payload-cache refresh, forced root recopy or second
byte budget. Freeing revokes checked allocation admissions before reuse. A fresh
Store open starts empty. Resource revisions invalidate ordinary revision-backed
cursors; root generations invalidate obsolete actor bindings.

Native Map reservation carries its decoded Header across allocation as owned
facts, then acquires a fresh arena loan for the writer. The writer publishes the
updated Header once at finish instead of saving and decoding it again. Private
ref-free value replacements skip the old wide-slot read when the operation does
not return that value; owning values still perform exact reference comparison.
These follow-up removals await the combined performance gate.

Each owner record holds its protected root slot/serial directly and a permanent
vacant/raw/rooted mode. Module opening and conversion use that anchor and still
validate catalog kind, schema, label, generation and compiled root contract.
General resource-by-kind discovery, same-kind descriptor lists and their create/
retire neighbor rewrites are removed. Root admission rejects an owner that has
already admitted raw resources, even after their reclamation. A rooted mode
selects automatic disposal for subsequent resources. Descriptors are 224 bytes;
64 still occupy one 16-KiB buddy backing, including its header. FORMAT14 rejects
former layouts before interpreting allocator or owner metadata. These grouped
computation changes await the combined native, lifecycle and Heavy16 gate.

Allocating or splitting free space preserves checked facts about disjoint live
blocks. Release/coalescing invalidates the write scope's block-access cache before
reuse, and promotion to allocator-control metadata invalidates the affected
entry. A group refill passes its already detached extent directly into splitting,
without publishing and immediately removing it from the same free list. On
release, coalescing instead produces an unlinked free extent. Large group extents
return directly to the shared allocator; smaller ones enter the group before any
final-member trimming. The freshly admitted live member supplies
its immutable group identity and pins its control; this internal release path
reuses that proof while public group operations retain their checks. No application
code runs before publication, and IC rollback covers a trap during the mutation.
Write cache hits still check current descriptor liveness, ownership and
serial; they cannot authorize a retired resource. Immutable read scopes can reuse
a complete checked block identity before repeating descriptor work. Allocator
list links are not served from this access-fact cache. Private projections read
only the needed descriptor fields while keeping the same identity and liveness
checks. An operation with a freshly checked descriptor does not check it again
without an intervening mutation. `write_blocks` validates one resource and all
specified block ranges, writes their payload windows, and explicitly publishes
optional collection metadata with one new revision for that batch. Metadata
publication writes the affected descriptor words, preserving allocation and
reference links; cache updates change the corresponding fields in place.
`write_block` and `set_meta` use this same publication path. Complex operations
such as Map splits can use several batches and independently change allocation
or graph metadata; there is not yet one publication for every whole operation.
This batching is not a transaction layer: failures trap and the IC supplies
rollback. No destructor commits pending writes, and no cache borrow reaches
collection decoding or application callbacks.

Collection infrastructure can decode a checked block slice into an owned value
through `read_block_with`, `read_entire_block_with` or `read_bounded_block_with`.
Retained backends lend bytes for the callback; copying backends reuse scratch
within the execution scope. Scratch keeps its initialized high-water length across
shorter reads, initializing only a newly grown tail. Each backing read overwrites
and exposes exactly the requested prefix; the unused suffix stays private.
A backing error skips the callback, and a successful retry overwrites the full
exposed prefix. Nested loans use separate vectors while callbacks run. This is
workspace reuse, not cached payload data or a retained pointer. For a cold stable allocation with a maximum
payload of at most 3,968 bytes, the bounded variant can copy its allocation header
and bounded payload in one backing read after live-start admission by bitmap or
the exact current-root proof described above. It validates
identity, kind and actual extent before lending only the actual payload to the
decoder. Invalid headers can therefore copy at most 4,032 bytes into private
scratch before rejection; neighboring bytes are never exposed. Retained reads
keep exact-payload borrowing after ordinary admission. Scratch loans allow nested reads
without holding a cache borrow across the decoder. No borrowed bytes escape and
no decoded snapshot is cached across mutations. Cell, Map index/payload nodes,
sequence payloads and spatial nodes share these primitives.

`read_window_into` fetches a checked range directly into a collection-owned
bounded buffer. It rejects an excessive request before growing that buffer or
accessing the backing. Both backends copy once into the destination, so stable
memory needs no intermediate scratch copy. Backing/admission errors clear the
output. Existing callback primitives remain available for borrowed decoding
within one read. Collection policy chooses the window and its validity interval;
the Store does not introduce a universal prefetch cache or a second read-session
object. Sealed immutable access proofs
allow generated read-only views to reuse admitted facts for their whole scope;
update views receive no such proof because other service operations can mutate
the Store between steps.

Fixed objects have a second scope-local admission cache. The first access checks
the complete resource identity, kind, representation schema, logical length and
current root allocation. Cold stable reads within either Read or Write scopes
may fetch the allocation header and prefix ending at the selected field together,
when that prefix is at
most 3,968 bytes and fits the arena. Complete object capacity and allocation
authority are checked before only the requested field reaches the decoder.
Read-ahead bytes remain private. Retained, already admitted and distant-field
accesses keep narrow reads. Payload writes keep their existing path. This avoids separate overlapping
reads in eligible cases without promising that later operations will not touch
the same tracking region. Subsequent fields reuse admitted facts, not payload
bytes or native pointers. Root/length changes, retirement, free/reuse and control
promotion invalidate affected facts. Each access resolves the current backing
range, so memory growth cannot leave a cached Rust pointer. Scalar writes keep
the valid object location while publishing the resource revision before return.

Trusted collection implementations can use private-range operations after
admitting their owning resource. Their unsafe interface requires proof of live
allocation ownership and extent; backing address and range checks still protect
Rust memory safety. Private offsets cannot be accepted from business arguments or
used after free/reuse. Short immutable loans and exclusive mutation operations
prevent invalidating a view during use. These operations are available beneath
future collection layouts, not special cases in application bindings.
The shared `read_private_block_with` helper decodes an admitted private range
into an owned result through retained lending or stable scratch; Map, sequences,
RTree, HashMap and RadixMap use that helper. Bloom uses the same public private-range
interface with fixed-size buffers. The public
`ALLOCATION_ALIGNMENT` constant guarantees 256-byte block-offset alignment at
build time. `PRIVATE_SLOT_ALIGNMENT` separately guarantees eight-byte private-slot
payload alignment; neither alignment promise grants private-access authority.
Checked allocation release similarly reuses its initially admitted block metadata
through final free instead of repeating the header read within one operation.

A reference-free encoded Cell replacement uses the codec's static zero-depth
proof to omit decoding its old value. Native Cell replacement similarly uses
the slot's compiled zero-depth proof to omit loading the old slot. It admits the
typed retained current root and its actual allocation once through
`StoreWrite::with_retained_root_mut`, checks the slot extent, refreshes coherent
copies and publishes one revision. Constructor and migration adapters preserve
their existing mutation authority. Edits, reference-bearing replacements and
unknown reference graphs still inspect the needed old state.
`codec::with_encoded` uses bounded stack storage
for codecs declaring a supported small fixed representation, with an owned
buffer for other codecs. `codec::EncodedBytes` keeps owned encodings of up to
32 bytes inline in collection workspaces, with a vector for larger encodings.
Map mutation keys use it to avoid a heap allocation for each short decoded key.
It changes transient entry size, not stored bytes or key ordering; measurements
must account for both allocation savings and larger workspace entries.
`alloc_initialized` writes a supplied prefix during
allocation and zeros the remaining requested payload without first clearing and
then rewriting that prefix. These are common collection primitives, available
to future structures without changing ownership or rollback rules.

Cache and codec optimizations are shared infrastructure; geometry and traversal
policy belong to the collection that defines them. Spatial grouping can improve
hits while making some gaps more expensive to reject. Qualification therefore
keeps hit/miss distributions, single versus batched access, and retained versus
stable placement separate. Successful benchmarks do not establish uniform gains
for every workload or future collection.

Generated view lifetimes cannot escape their access closure, including inside a
returned future. Query views lack `MutAccess`; ordinary writes fail compilation.
The SDK additionally rejects mutable scope acquisition during query execution,
including synchronous guards and cancellation destructors. This classification
does not change executor scheduling or task lifetimes. Owned snapshots and opaque
identities may leave a scope; later access checks their current validity. End the
scope before `await`, then obtain a fresh scope on resumption.

## 11. One actor root and composed module upgrades

### 11.1 Application composition

Persistent ownership and transient service composition are separate graphs. The
root attaches exact-version opaque child handles, ordinary fields and collections:

```text
actor memory root
  inventory: inventory::memory::v1::MemoryHandle  // retained
  settings:  settings::memory::v1::MemoryHandle   // stable
  branches:  branches::memory::v1::MemoryHandle   // stable
    inventories: Map<BranchId, inventory::memory::v1::MemoryHandle>
```

A child owns its complete memory contract and a public handle wrapper whose inner
`ModuleRef<Memory>` is private to that module. `#[persistent(transparent)]` forwards
the handle's encoding and recursive contract without extra framing. Parents may
store, share, move or omit it; they use public service methods to operate on the
child. Raw Store/codec/constructor interfaces remain trusted infrastructure: this
encapsulation is not a sandbox against deliberately bypassing those interfaces.
The wrapper is an opacity boundary, not a nullable shell: it adds no allocation
or stored bytes. Removal of persistent attachments determines retirement; the
wrapper needs no separate wipe or destructor protocol.

After installation or conversion, the root's `bind` function constructs transient
services from saved handles and injects dependencies. `Rc` shares the same service
instance with another service. `#[derive(Bindings)]` lends lightweight typed views
of those existing objects. An Inventory receives its own identity, not its parent
or a path from the root. It can therefore be attached in a root field, a nested
module or a map value without changing its public operations. Dynamic children
bind on demand; startup need not traverse their population.

A private service field `memory: Memory<Mem::State>` puts the record type in its
ordinary Rust type position. The wrapper comes from `cdk_rsx_store::binding`;
it is distinct from the low-level backend trait named `Memory`. `Bindings`
generates `bind(memory: Mem::MemoryHandle, dependencies...)` using the companion
handle convention in each memory module. The generated owner-local constructor
unwraps the handle and stores its typed identity. Rust verifies that the declared
state matches the companion handle's record type. Public constructor signatures
do not expose private state types or associated-type projections.

`MemoryContract` generates a typed memory view for its record. The service's
scoped view has that generated type as its private `memory` field. An operation
can write `self.memory.listings()?.get(&id)` or `self.memory.name()?`.
Field visibility remains the owner's Rust visibility. The extensible
`MemoryField` trait maps collection handles to scoped collection capabilities
and ordinary values to owned values; custom structures can implement it without
a compiler whitelist. Full-record `get` and `edit`, construction and service
access remain available through the underlying `Bound` capability.

Generic libraries use the same authoring path. `Memory<Mem::State<D, E>>` takes
the opaque `Mem::MemoryHandle<D, E>` and generates `StateView<A, D, E>` inside
`ServiceView<'a, A, D, E>`. Generic parameters are compiled into ordinary
monomorphized accesses; this does not introduce dynamic dispatch or payload
erasure. Concrete and generic services retain the same privacy and query/write
capability boundaries.

A fixed-object field accessor checks the saved module revision, admits the current
object identity and exposes only the generated field window. Retained memory
lends that range; cold stable reads in either scope may prefetch their checked header
and bounded prefix as described in section 10.2. A generated
`set_name(value)` method writes only the fixed field and publishes a new revision.
For a reference-bearing fixed field, it compares that field's old and new edge
multiplicities, retains additions before publication and releases removals after
it. Aliases in other fields remain counted without decoding those fields.
Mixed records use a compiled prefix with fixed fields and eight-byte offset/length
descriptors, followed by packed canonical variable fields in the same object
allocation. Fixed prefix fields retain narrow access; variable-field getters and
setters still decode/repack the complete object. Growth may relocate the object
allocation without changing its module identity. All paths observe replacement on the next access;
no decoded record snapshot is cached. View construction copies identity and access capability
without decoding a record or acquiring a storage borrow. Dependencies still
borrow the existing startup graph. `Memory<T>` has no persistent codec or raw
handle getter; parent attachments remain opaque `MemoryHandle` values. Build-time
checks reject public memory fields, incompatible binding modes, multiple memory
fields and unsupported state-path syntax. The derive recognizes the written
`Memory<Mem::State>` declaration, including qualified wrapper paths and memory
module aliases; it does not resolve arbitrary aliases hiding that declaration.

`root::read(|app| ...)` lends read views; `root::with(|app| ...)` lends write views
sharing one execution frame. Service methods have no Store argument or parent
forwarding closure. A Checkout view can call its injected Inventory view directly.
Each operation releases its short access borrow before another service operates.
The collection authoring model separates allocated pages from lazy traversal.
Scoped iterators implement `Iterator<Item = Result<T>>`: ordinary Rust adapters
can bound work with `take`, collect a fallible page or fold without first making
a whole-collection vector. Results are owned decoded values. No iterator grants
a persistent mutable reference or hides a write in `Drop`. After an access
error an iterator yields that error once and ends. Bidirectional Map traversal,
key/value projections and the corresponding sequence/log views remain collection
code, not a second access protocol in Store.

A scoped cursor retains traversal state, any bounded owned byte window and the
same access capability, not a long-lived Store borrow. Each step releases its
short borrow before returning.
Update-scoped cursors reject source mutation before using cached state; immutable
query cursors may reuse admission only under the sealed proof for that exact
scope. Map entry cursors may prefetch a bounded leaf payload window; Map key-only
steps request no value payload. Hash and Radix key traversal skips value decoding,
but node reads can include inline value bytes. A scoped cursor cannot escape its
scope or cross suspension. Ordered Map keys and sequence positions support a new
seek in a later scope against current state, not a persistent snapshot; unordered
Hash streams have no key-based continuation. RTree's separate owned
`SearchCursor` supports explicit encoding and later continuation; its identity,
revision and per-decoded-frame admission rules apply before private access.
Untrusted bytes are supported: decode enforces the 64-frame bound and strictly
increasing depths, and traversal admits each reached decoded frame independently.
Applications authorize the tree and rectangle independently. Altered positions
can skip or repeat matching results; authentic pagination is an application
requirement beyond these storage checks. See [spatial cursors](../docs/spatial.md).

Richer mutation helpers preserve this ownership boundary. An edit callback changes
an owned value while its collection holds the write capability; it must not
reenter bound memory. Cheap discard operations remain separate from operations
that decode and return a previous value. Bounded clear/retain passes preserve the
collection's identity and release only the removed retaining occurrences. Whole
construction, transformation and independent copying still cost work proportional
to their complete input. Copying a handle only aliases its resource; copying a
tree creates new nodes but retains the same child identities carried by its
values. No convenience method makes arbitrarily large work fit one IC message.

Map/Set `clear(limit)` removes bounded leftmost-leaf prefixes while preserving a
valid remaining tree. A non-root leaf yields at most
`leaf_count - leaf_min + 1` entries per descent, stopping at one below minimum;
a root leaf may yield the remaining budget. When a right leaf can lend, clear
moves `min(donor_surplus, remaining_budget + 1)` entries together: one repairs
the deficit and the rest supplies the next prefix deletion. An exhausted budget
still moves only the repair entry. Both leaves retain valid occupancy, the parent
separator follows the donor's new first key, and leaf links do not change.
Ordinary keyed deletion, left borrowing and branch repair keep their existing
rules. This is a compiled deletion policy, not an application option.

Entry movement preserves destination-before-source saves without changing
reference multiplicities. Actual deletion releases each saved occurrence once,
without value decoding; leaf and resource metadata publish per batch. Merges and
payload repacking still occur when required. The entry budget bounds removals;
each repair moves at most one leaf's surplus. The [bulk-clear investigation](../../research/2026-10-16-bulk-clear-investigation.md)
also proposes a synchronous, identity-preserving Store content reset, which is
not implemented. A full reset could discard backing blocks
and outgoing reference occurrences without maintaining the discarded tree, while
bounded prefix removal must preserve the suffix. Deferred constant-time logical
reset would require additional lifetime machinery and remains a separate
proposal. Bounded prefix deletion is distinct from either full-reset proposal.

New children may be used before attachment and detached children may move between
parent attachments within that shared scope. Finalization retires candidates still
unattached when the scope ends; transient handles or service `Rc`s never pin them.
Descendant reclamation is bounded and can finish in later updates. Separate
`root::with` closures are separate finalization boundaries even within one message.

`ModuleRef::new_in` chooses the child's physical arena; bound construction restores
its saved placement. Both arenas share one owner graph. There is no per-child
catalog registration, globally named instance or numeric slot. Inline records
remain possible where an independent identity and private module boundary are
unnecessary. Structural contracts describe types; handles identify instances.

Every frozen parent version pins exact child versions. Service implementations may
use `memory::current`; a frozen parent schema must never use a child's changing
`current` alias. Updating a child contract is explicit in the next parent
contract. Child modules own their complete types and conversions, while parents
own composition. This permits frozen child-contract imports without importing
live implementation code or another reducer's business state. A child boundary
declares its own memory revision. Inline record codecs do not incorporate that
revision; `ModuleRef<Child>` deliberately does, so it can reject opening a child
under the wrong semantic revision even when record bytes have the same shape.
Parents pin the child successor, advance the affected root revision and invoke
the converter explicitly. Neither representation performs an implicit upgrade.

An actor V2 upgrade imports actor V1 and calls child V2 functions where a child
representation changes. Fixed bounded child records may compose further child
functions through one `UpgradeContext`. Unchanged fields and handles are retained;
changed maps are declared with `cx.rebuild_map(old, value_mapper)` after importing
`cdk_rsx_collections::UpgradeCollections`. Those collection-specific methods are
extensions over Store's generic conversion engine. A separately
placed child is converted with `cx.upgrade_module(old_handle, child_converter)`,
which preserves its placement and manages replacement/retirement of the child
record. Rebuilt maps preserve their source placement too. The library
owns traversal, progress and activation. Children do not start nested kernel
transactions or activate roots independently. Code ownership stays modular while
publication has one outer boundary.

Conversion locality follows memory ownership. Each application converter reads
only its own frozen source record, values and collections. It must not read
ancestor, sibling or unrelated module state through memory, services or selectors,
nor depend on an already-converted sibling. A parent traverses its own attachments
and delegates changed opaque handles to child-owned converters; it never inspects
the child records itself. Every nested child follows the same rule. The shared
`UpgradeContext` supplies SDK identity, alias and allocation bookkeeping, not
cross-module application-state dependencies. This is an authoring convention
supported by module privacy, without runtime read tracking. It preserves local
conversion definitions while the actor still publishes one atomic root upgrade.

The actor driver uses the bounded engine internally and finishes it before
installation returns. The following lower-level modes describe that engine and
the explicitly staged policies available to raw hosts.

The root job stages the complete target graph in bounded steps,
keeps the source graph unchanged, validates the target and switches the root once.
The existing root freeze gates ordinary writes during this conversion. Old-root
reads can continue where the host keeps compatible readers available. The model
does not promise that sibling modules remain writable during a root migration.
Conversions fitting one kernel transaction can use `UpgradePlan::apply` to
convert and publish atomically. `begin` and bounded `step` calls provide
library-managed progress beyond that scope's work allowance.
These are kernel execution choices, not an IC requirement to return between
steps: one installation can span platform execution slices while remaining
atomic, as discussed in Section 11.4. `rebuild_map_with` passes the same typed context to
each value converter. It can discover changed child modules, Cells and nested
maps dynamically; persistent frames resume their work depth first before the
containing entry is published. Completed entries are not replayed.

Typed composition has a deliberate cost: changing a child schema changes
`Cell<Child>` and `Map<Key, Child>` codec fingerprints and can propagate to the
root contract. A map with changed value representation must be rebuilt by
bounded traversal and conversion. This does not imply copying every descendant:
unchanged maps, cells and blobs inside each converted record can retain their
handles. The implemented `ModuleRef` is typed and revision-checked; it is not
version-neutral indirection that hides changes from its parent.

New descendants use `cx.create` or `cx.create_in`; their constructors may write
only resources created by that invocation. The engine saves the returned value
and identities, checks that every birth is reachable, and tracks them for abort.
`convert_cell` handles bounded value changes. Replaced resources and the obsolete
root receive explicit deferred disposal at cleanup. Adopted/shared descendants
remain live while referenced; omitted descendants are reclaimed incrementally.
The advanced `discard` operation covers detached source resources managed
explicitly by raw hosts. Ordinary rooted resources already acquire automatic
disposal intent; application converters do not enumerate every omitted child.
The engine's birth pins and cleanup ledger protect incomplete targets and
preserve adopted aliases. This is counted ownership, not recursive tracing GC.
The graph spans both physical arenas of one kernel. Stored handles retain the
same namespace and identity regardless of the referenced resource's arena.
Independent stores still cannot exchange those handles.

The shop root contains opaque attachments: retained Inventory, stable Settings
(which owns the shop name), and stable Branches. Branches owns the directory of
Inventory handles and delegates their upgrades to Inventory. Root code only
composes attachments, version conversions and transient dependencies; domain
operations and lifecycle test probes stay in the owning module. Workflow has a stable child module;
quickstart and world use retained storage by default. Root V2 delegates inventory/stock conversion to
child-owned functions, preserves settings V1, adds a stable pricing module and
publishes once. Workflow and world also wrap their child memory in explicit V1
root contracts. Separate dynamic fixtures exercise map-contained children, nested
maps, cross-arena allocation and shared aliases; this remains typed conversion
code rather than an automatic inference of arbitrary representation changes.

### 11.2 Current root catalog and source layout

The catalog stores the exact attachment label, compact schema, 32-byte recursive
contract, memory revision, active root, generation, migration job and freeze state.
Module checks use a fixed 104-byte header rather than rescanning labels. Actor
binding also captures the validated catalog revision. Normal actor access still
admits the catalog's current resource identity, owner and liveness; an unchanged
revision reuses the lifecycle proof without reading the catalog allocation again.
A changed revision takes the full generation/freeze/migration check. This proof
is reconstructed at binding, not refreshed by an ordinary call.

The generated actor initializer installs a root once using `Module::create`.
`Module::open` validates it. Raw stores may use `create_named` and `open_named`
for additional attachments; designated actors reject them. A private
startup service graph retains direct memory identities and exposes domain
operations and read-only selectors through generated views. Rechain integration invokes writes only from its authorized
commit boundary; this memory API is not a replacement dispatcher.

Source organization gives the root the same module structure as its children:

```text
shop/
  root/
    mod.rs              root attribute and transient dependency composition
    memory/
      mod.rs            pub use v2 as current
      v1.rs             inventory V1 + branches V1 + settings V1
      v2.rs             inventory/branches V2 + settings V1 + pricing V1
  inventory/
    mod.rs              child operations and selectors
    memory/
      mod.rs
      v1.rs             complete child V1 contract and constructor
      v2.rs             child V2 contract and value conversion
  branches/
    mod.rs              child directory operations; no sample-data insertion
    tests.rs            construction, movement and detachment probes
    memory/
      mod.rs
      v1.rs             private Map of Inventory V1 handles
      v2.rs             child-owned conversion of the directory and inventories
  settings/
    mod.rs
    memory/
      mod.rs
      v1.rs             unchanged child contract
  pricing/
    mod.rs
    memory/
      mod.rs
      v1.rs             new stable child and policy Cell
```

Ordinary code imports the relevant `memory::current as Mem`. Frozen root files
pin exact child versions. Root V2 imports root V1 and declares
`actor_memory!(Memory, from v1::Memory => upgrade)`, delegating changed inventory
values to inventory V2. The library supplies cursor encoding, bounded traversal, phase dispatch, activation and
cleanup. A later current-alias change cannot retarget a frozen conversion. The
generated hook owns installation-time execution; the application establishes
business eligibility and any required callback drain. Frozen predecessor types may be reused when a child representation is unchanged.

The service graph is a statically compiled Rust object graph, not a persistent
registry or hot plugin system. Rebinding runs after the selected contract has
been installed or converted. Fresh installation constructs the current version
directly; it does not replay historical constructors. Older contracts remain only
while an intentional conversion or frozen dependency needs them.

### 11.3 Internal traversal engine and explicit resumable APIs

The normal actor API in Section 11.4 hides these execution details. It uses one
internal plan that cannot escape a successful installation. The source-manifest
requirements below apply when a raw host explicitly persists a job across calls
or executable replacements.

`UpgradePlan<S, T>` binds a typed conversion function to frozen source/target
memory contracts for one attachment. The target revision must strictly exceed
the source revision; their structural schemas may be equal for a semantic-only
conversion. The saved source/target revisions, compact schemas, recursive
contracts and plan identity are
checked on reopen and execution. Root composition constructs `T` from `&S` through
`UpgradeContext`; child converters can declare collection replacements and
explicit discards. Collection crates implement `CollectionConversion`, providing
source/target handles, a bounded cursor, item types and traversal/publication
operations. A transient session can reuse a source traversal and bounded target
builder during a turn; an entry capability can carry the source location already
found by that traversal. An active nested entry can still be reread by its saved
cursor after reopening. The engine flushes the session before saving continuation
or validating the completed collection. `cx.rebuild_collection::<Adapter>` integrates that adapter into the
common engine. The standard `UpgradeCollections` extension implements Map,
HashMap, RadixMap, NodeStore and Cell helpers; a custom crate can expose its own concise helpers.
`rebuild_map` returns the target handle immediately and records a pure,
key-preserving value mapper. There is no stored Rust closure or suspended stack.

Resumable initialization creates target handles and saves the root's declaration
chain. One engine resource owns declaration blocks and collection frames. Each frame
stores its last completed cursor and, while a child task is active, the current cursor,
encoded target value, declaration chain and child-task cursor. A copying turn
reconstructs callbacks by replaying the bounded root converter and active
ancestor entries only. Completed entries' declaration blocks are freed; there is
no replay or rescan of all previously converted entries.
Completed-entry cursor writes are amortized over the bounded turn. Entering a
nested child still saves its active-entry state before yielding; flush and
reference-publication ordering preserve the same continuation and alias rules.

A private persistent alias index associates source resource identity with replacement
identity and source/target contracts. Shared maps, ModuleRefs and Cells convert
once, including when reached through different entries after reopening. The first
conversion defines the shared replacement; later compatible aliases reuse it.
Requesting a different target kind/schema fails. Authors must not assign different
semantic conversions to one shared source merely because its aliases have
separate paths. The private alias index is temporary upgrade bookkeeping,
reclaimed with the engine. Its replacement changes allocation and traversal costs;
ordinary collection benchmark parity does not establish upgrade peak-memory or
instruction parity. Source-plus-target and continuation/index storage must all
fit the installation's capacity.

The earlier global 128-declaration table is gone. Root and individual entry
converters remain bounded application code; their temporary declaration chains,
constructor work and recursion must fit the selected runtime and per-item limits.
Dynamic cardinality is handled by saved frames and the private persistent alias index,
not by collecting every child task in one transient vector. Each adapter's frame
size is compiled as `56 + 2 * Cursor::MAX_SIZE`, with overflow and maximum-allocation
checks. Allocation, reading, saving and replay use that same bound for completed
and active cursors; no saved capacity field or fixed global cursor cap is needed.
Map, HashMap and RadixMap save logical keys, then reconstruct traversal under
current admission. Hash collision chains can make a complete rebuild quadratic;
bounded entries do not imply bounded collision work. Key-preserving helpers do
not silently change equality, hash projections or Radix key bounds.
Work budgets charge each item's maximum cursor/source/target encoding
bounds before payload work; they
are cooperative units, not instruction metering of arbitrary constructor code.

Each newly created/rebuilt target must be reachable from its returned record,
following the newly declared birth graph. Unused targets and superseded sources
retained in that declared subgraph are rejected. This check does not scan arbitrary
adopted collections. `create` constructors run once and their saved return bytes
are reused on replay; they cannot mutate existing source resources. Child/root
record bytes and active entry bytes are checked against saved values on replay.
These checks concern mutable migration state, not runtime discovery of schemas
or converter code, which were compiled into the canister.

`upgrade_plan!` generates the 32-byte plan identity at build time. It hashes an
explicit ordered source-file manifest, an optional revision and normalized
source-type/target-type/converter-expression tokens. File dependencies are
tracked for rebuild; source bytes and a runtime hashing routine are not emitted
into the canister for this operation. The author includes relevant helpers,
contracts and configuration or changes the explicit revision. The macro does
not infer all transitive behavior or prove purity. A saved job resumes with the
original reviewed behavior and identity; record-schema checks are separate.

Execution has two forms. `apply` invokes composition once, converts all declared
collections and activates the target within one write scope. Budget exhaustion or
mutation failure traps; IC execution rollback (or a native test-host snapshot)
restores the source and leaves no job. Success
returns an active target and a cleanup handle; source retirement can continue in
bounded later turns. It is atomic conversion/cutover, not a guarantee that every
byte is reclaimed in that transaction.

`begin`/`open`/`step` operate a persistent job for larger state. The low-level
phases remain:

```text
Copying -> Validating -> Ready -> Cleanup -> Complete
    |          |          |
    +----------+----------+-> Aborting -> Complete
```

The library charges cursor/source-value/target-value encoding bounds before
reading each item and publishes typed results through its adapter. The adapter
validates completion; Map checks matching cardinality without a second full-map
semantic comparison pass. The helper advances the low-level validation phase
automatically. Dedicated domain validation or a conversion not expressed by a
collection adapter can use `Migration` directly. That advanced API remains the
engine beneath typed plans, not a compatibility layer.

The host establishes business eligibility and physical callback drain before
starting. Ordinary writes through the source root, including unchanged siblings,
remain frozen until cutover; separate catalog roots in raw multi-root stores
retain independent gates. Ordinary actor installations expose neither phase
between replicated calls.
Work budgets are cooperative accounting, not instruction metering. Composition
and callbacks must be bounded and deterministic; compile-time identities and
replay checks cannot prove arbitrary code correct or free of external effects.

Unchanged resources keep their handles. The engine tracks births for abort and
requests deferred disposal of the obsolete root/replaced resources after cutover.
Shared/adopted descendants retain their identities and remain usable while their
pins exist; cleanup does not wait for those aliases to disappear. A later final
unpin honors the saved disposal intent. Constructors expose a restricted birth
capability, not arbitrary source writes; `cx.read()` is read-only. Low-level
same-owner maintenance remains trusted and can bypass module gates if misused.
No arbitrary-graph rewrite, general reparenting or tracing GC is implied.

A kernel/allocator format change is separate from a module migration: the
bootstrap must recognize the source before writing. Opening old bytes with a
new schema and treating a failure as a fresh install is never an upgrade plan.

### 11.4 The root memory module is the actor body

The actor declares its selected root once with `#[cdk_rsx::root]`.
The macro generates initialization, a pre-upgrade drain guard, post-upgrade and allocator integration.
Root V1 declares `actor_memory!(Memory)`; a successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Fresh installation constructs
the selected current root directly. An upgrade checks the saved predecessor
contract and runs the typed conversion to completion inside the generated
`canister_post_upgrade`. Shop has no public migration-maintenance phase.

```rust,ignore
// root/mod.rs
#[cdk_rsx::root]
pub mod memory;
```

Child and root contracts derive `Persistent, MemoryContract`; only the outer
actor additionally uses `actor_memory!` for installation behavior.
Root V2 imports its exact V1 type and constructs the target record, adopting
unchanged handles, delegating changed child versions and allocating new fields.
The library owns traversal, alias preservation and cleanup. Children can be
inline records, ModuleRefs or entries in maps. They need no global registration.
Normal actor upgrades need no application-authored source-file manifest or plan
identity because the internal job never escapes a successful installation. Frozen predecessor
contracts remain explicit build inputs; runtime does not discover modules.

Public constructors use their declared bounded Wire argument tuple. A private lifecycle can
select `init_decode` with `init_max_arg_bytes`, and independently
`upgrade_decode` with `upgrade_max_arg_bytes`. The generated entries check byte
length before copying, then run the selected synchronous decoder before Store
initialization or reopen. Init returns the typed constructor argument; upgrade
validates and returns unit. Callback paths and byte-bound constant expressions
resolve in the root declaration's scope. Native compilation checks their result
types and evaluates the `usize` bounds. A private raw
constructor contributes no typed constructor declaration to the public Wire interface. These
hooks select one compiled protocol, not a decoder fallback; the archive's init
and KEEP arguments are Wire even though the management call carrying them is
Candid. Quiescence, root admission/conversion, binding and runtime restoration
retain their existing order.

The driver loops the bounded migration engine inside one synchronous
installation: at most 128 copy items and 64 KiB of logical encoding work per internal
step, followed by physical reclamation in sixteen-unit write scopes. If the first
item's compiled bound exceeds the byte allowance, installation admits that one
item and consumes the allowance. This ensures progress for valid independent
collection contracts; it does not enlarge the transient heap or IC limits.
Explicit staged `WorkBudget::new` remains a strict byte/count budget. Each scope
releases transient caches and finalizes its ownership candidates before the next. The generated
hook returns only after conversion, activation, job cleanup and reclamation
complete. Any error traps installation; the IC rolls back all write scopes
together with executable replacement. Native callers that
merely return `Err` do not have this enclosing rollback guarantee.

IC deterministic time slicing can suspend this synchronous work across rounds.
Other replicated calls wait until installation succeeds or fails; nonreplicated
queries may observe the previous committed snapshot. No partial conversion is
published. Internal write scopes do not replenish the finite whole-install
instruction or stable-memory access/dirty-page allowances. The current public
[IC limits](https://docs.internetcomputer.org/references/resource-limits/#memory-limits)
list 8 GiB stable read and 8 GiB written per upgrade message; time slicing does
not permit an arbitrary full-dataset rewrite. The qualified replica accounts
distinct 4 KiB accessed/dirty stable pages; writing also consumes access budget,
so this is not an independent 8 GiB source plus 8 GiB destination allowance.
Source-plus-target storage, per-item work and shared runtime/retained capacity
remain limits. Exceeding installation limits fails the
upgrade; there is no automatic public staged fallback. Store does not duplicate
IC rollback with an install-only or normal-operation undo journal. Root conversion
remains synchronous, independent of the CDK executor.

Key-preserving Map conversion streams the frozen source and reads each already
located payload directly. Its collection-owned target writer buffers one current
leaf and the right branch spine, avoiding repeated searches and rewrites for
strictly increasing keys. It uses the existing node, split and save primitives,
including actual payload-capacity transitions, compact promotion and the full
leaf state preceding a split. Matching final leaf occupancy alone would not
preserve that allocation history, especially for heterogeneous values.

The writer publishes a normal readable tree prefix before the engine saves its
continuation. It reloads payload locations after a repack so buffered entries
cannot refer to a freed slab. An active nested source entry can still be reread
by its saved key. Store knows neither B+tree nodes nor a bulk-built collection
mode; ordinary Map operations acquire no migration machinery. Arbitrary-order
`from_iter` and `extend` retain successive-insertion semantics.
The same writer serves `Map::copied`, `Set::copied` and the ordered Set merge
operations: these paths can prove sorted unique output internally. They produce
the ordinary tree format and retain nested resource occurrences exactly as
successive insertion does. Callback transforms and arbitrary input do not acquire
an unchecked public sorted-input promise.

Earlier dense, headroom and proportional-reservation builders failed subsequent
operation gates and remain historical research. The allocation-history writer
is a different implementation; its construction, later-operation and memory
gates are recorded separately in the
[bulk/migration experiment](../../research/experiments/2026-10-17-bulk-migration/README.md).

Unchanged collection handles are adopted. Changed collections retain their
source until cutover and cleanup; streamed traversal does not eliminate this
overlap. Consuming source-block reuse remains a
[performance-gated experiment](../../research/experiments/2026-10-17-bulk-migration/driver/README.md).
The flat exclusive-source experiments demonstrate real reuse and IC rollback,
but are not part of the SDK: their later writes regress when recycling changes
physical placement. Lower peak allocation alone does not establish a better
runtime layout. A future design must preserve aliases and legal source reads,
then make released capacity available without those regressions.
Freeing individual entries is insufficient. Reuse cannot bypass installation
limits. Conversions spanning committed messages need explicit progress and
forward-recovery semantics; the generated actor lifecycle has no such fallback.
Physical retirement also consumes the installation budget; omitting a large
collection is not a constant-work physical free.

The lifetime rules in Section 9 apply to the entire actor graph. Migration jobs
temporarily pin unfinished targets and alias bookkeeping across internal
write scopes, then release those pins during cleanup. These are kernel-owned
installation state, not extra application roots. Adopted children remain live;
omitted children are reclaimed when their old references disappear.

The root catalog checks the build-time `OBJECT_CONTRACT`, compact `SCHEMA` and explicit
revision described in Section 9. Same-contract replacement opens the current
root without reconverting it. Unmarked stores and unfinished jobs left by an
explicit staged API are rejected. The ordinary marker emits initialization, a pre-upgrade quiescence guard and
post-upgrade hooks. The guard checks runtime liveness, without serializing the
root: the controlled startup/retention profile preserves the durable arenas.

The Motoko compiler also emits hidden standard lifecycle hooks and checks a
recursive type description before actor initialization. Its type relation and GC
are different mechanisms. See [Motoko findings](../../research/motoko-actor-upgrades.md),
[IC installation execution](../../research/ic-atomic-upgrade-execution.md),
[root implementation](../../research/root-as-actor-body.md) and the
[verification record](../docs/verification.md) for evidence and qualification limits.

## 12. One logical kernel over retained and stable memory

### 12.1 Namespace, descriptors and physical routing

The IC host supplies `HybridMemory<RetainedMemory, StableMemory>` to one kernel.
The retained bootstrap owns the resource namespace, counters, descriptor
locators and both arena allocator heads. Descriptor pages
remain retained. A resource descriptor stores its selected `Storage`; allocation,
group control, payload and retention-trie blocks follow that resource's arena.
Root cells and catalog records are resources and can also be placed explicitly.
This separates common identity metadata from each collection's storage choice.

The internal high address bit selects the stable backing; the remaining bits
are its byte offset. `ResourceId` does not acquire a storage tag: callers still
hold one namespace/slot/serial handle. `BlockId` carries the tagged address and
allocation incarnation. Range and descriptor checks reject an allocation whose
backing disagrees with its owning resource. Collection plugins continue using
checked byte reads and their own layouts rather than implementing backend calls.

Both backings have their own buddy free space and locality groups. Retained
arenas claim pinned contiguous runs from the shared 64-KiB page provider. Each
run has one metadata page and a 1-MiB buddy payload; 64-KiB alignment allows dense
placement without reserving gaps between runs. The provider's persisted owner
and exact-run boundaries are the only extent directory, reused by native Vec
snapshots. Stable encoded storage retains its packed metadata-band geometry.
The retained 512-byte bootstrap is `ICRMEM14`, format 14; the stable 512-byte anchor records its
format and the same namespace. Format requires fresh backing; open validates the
saved backing configuration and the pair of anchors. This prototype intentionally
rejects earlier kernel formats rather than retaining a compatibility path.
Identity validation is not snapshot consistency: restoring mixed-time snapshots
of the same namespace remains invalid. A host must restore both arenas from one
committed snapshot.

Retained byte operations and safe Region windows exclude runtime/free holes and
the provider controls beside the root. A mutable Region reborrow preserves the
same bounds authority. Trusted native collection traversal keeps direct physical
addresses after resource admission; it does not translate or revalidate each
node through a global page index. Only cold block admission resolves an extent
through the provider, with a bounded transient geometry cache. Independent live
bits, resource ownership and allocation incarnations remain authoritative.
Coalescing a wholly free retained arena detaches its free-list membership and
cached admissions before returning its exact run. Reuse receives fresh allocation
incarnations; runtime pages reclaimed for Store are initialized before lending.
These changes pass the grouped native Store, Collections and Bench gate; actual
Wasm lifecycle and matched Heavy16 qualification belong to the combined provider
integration and remain pending.

### 12.2 Module placement and reference composition

```text
Store<HybridMemory<RetainedMemory, StableMemory>>
  attached actor root (retained)
    inventory: ModuleRef<Inventory> (retained)
      listing map -> retained stock cells, stable blobs if explicitly chosen
    settings: ModuleRef<Settings> (stable)
```

`Module::create_in` selects the outer module's storage; ordinary `create` uses
the retained default. `ModuleRef::new_in(tx, Storage::Stable, constructor)`
allocates a child record and runs its constructor in a stable allocation scope.
`ModuleRef::new` inherits the caller's scope. Child updates restore the resource's
saved scope, and nested choices restore the previous scope on return. This is a
construction policy for new resources, not a relocation command. Existing maps,
cells and blobs keep their persisted placement whatever the caller's current
scope happens to be. This currently includes deprecated encoded-retained
collections; the intended collection API removes that option as specified in
the direct retained representation section. Module and Store metadata placement
is a separate concern from collection representation.

Inline records share their container's bytes and cannot be placed independently.
A typed child handle provides that boundary without names, catalog registration
or hand-assigned slots. Handles from retained objects can target stable resources
and vice versa; they share the same owner, retention graph and lifecycle checks.
Cross-owner references and handles from independently formatted stores remain
rejected. Cycles are rejected across both arenas, so this does not introduce GC.

An IC trap restores both backings, including reference accounting and allocator
changes. Store does not provide local returned-error rollback. Bounded retirement
follows each resource's actual backing and updates shared descriptor metadata.
`Stats` reports totals; `storage_stats(Storage)` separates owned bytes, address
high-water and arena counts. `physical_bytes` counts currently Store-owned runs
plus its root bytes, excluding shared provider controls and runtime/free holes.
`logical_bytes` is the nondecreasing Store address high-water, not live occupancy
or the whole Wasm memory size. Returning pages permits reuse without shrinking
the Wasm image.

### 12.3 Upgrade and runtime contract

The wasm64 platform uses one persisted 64 KiB page authority for runtime and
retained Store extents. There is no fixed runtime/retained capacity split.
Stack/statics occupy[0, 2 MiB); the common control page begins at 2 MiB, with only
its first 512 bytes admitted as Store root storage. The known bootstrap page at
16 MiB stays protected. Initial linear memory is 16 MiB+64 KiB, and the intervening
pages are shared free capacity. Growth claims only needed pages under the 6 GiB
platform maximum and configured canister limits. Wasm size is the address
high-water, including free capacity, and never shrinks after page release.
Stable payloads retain their separate 64-bit stable64 address space.

The common page holds a two-bit owner table plus run-start/end bitmaps and
compact word summaries. Metadata ends at byte 50,560 of that page. Owner bits
separate runtime, Store and control; start/end bits identify exact runs without
a second allocation catalog. Claim/release/query operations allocate no Rust
objects and do not reenter user code. Exact release is an unsafe live-run
contract, with owner and boundary checks rejecting partial/double releases.
Normal GlobalAlloc Layout and the Store's admitted arena geometry establish that
contract. A stale pointer reused after free remains invalid; no generation map
is introduced. The same persisted engine serves native byte-image tests.

Runtime allocations through 16 KiB at alignment at most 32 use Layout-derived
classes and compact buddy spans inside shared 64 KiB pages. Different classes and
codec/general preferences share backing pages. Span headers/free links are
local to payload, without an external descriptor or tag per object. Large or
more-aligned layouts own direct runs. Wholly empty pages return to the provider;
live pointers do not move across ordinary calls, await or unrelated growth.
Explicit realloc preserves old bytes/ownership on failure. Span rounding,
header space, alignment and fragmentation still limit usable capacity.

Safe retained region operations validate owned windows, including indexing;
they cannot lend runtime pages, provider controls or holes as Store bytes.
Trusted native collections admit an arena/segment before following their own
physical links and keep direct typed access without per-node translation.
Runtime growth modifies disjoint pages and preserves retained pointers. Native
Vec relocation is permitted only when no loan exists. Recycled retained claims
zero already committed bytes before publication; newly grown Wasm pages are
already zero. Runtime alloc_zeroed initializes its requested payload. An engine
growth failure may return allocation failure, while IC memory/cycle enforcement
may trap and roll back the whole execution.

The build transformer validates exact memory/global/data geometry and adds the
IC retention section. KEEP first executes a raw guard at the protected 16 MiB
bootstrap before any reset, data replay or Rust code. Format 3, provider facts,
saved bounds/complements and Store installation must match. Earlier physical
formats reject before reset; there is no compatibility reader or migration.
Only then does startup clear[0, 2 MiB), replay initialized statics and invoke the
new entrypoint. The first allocation validates saved page authority and reclaims
only old runtime ownership by scanning compact metadata, never old payload.
Recovery completes before new argument decoding; Store reopen does not repeat
it or discard newly decoded upgrade buffers. Store runs remain owned and pinned.
The host still requires quiescent async work before upgrade; old Rust futures
and vtables are not persisted. This is ownership recovery, not secure erasure.

The host retains one exclusive hybrid-Store lease per synchronous scope. Its
bounded admitted-location/decoded-descriptor caches survive between scopes and
are reset at binary startup; ordinary views never cross await. Store format and
recursive root contracts are checked before adopting metadata and typed roots.
IC query discard and trap rollback include runtime controls and both backings.
Stable capacity is cached under its separate exclusive lease, avoiding a size
syscall for every stable read/write. Stable-only payloads still depend on
retained metadata and cannot reopen after discarding the retained image.

Typed public endpoints default to finite Wire budgets: 2 MiB encoded bytes,
64 MiB conservative decode allocation accounting, 9,437,184 visited nodes and depth 64.
Applications can declare other constant request/response budgets. The byte check
precedes argument copying and the decoder checks full consumption. The encoder
charges traversal nodes and depth, caps output growth, and finishes a bounded
response before publishing reply bytes. It does not count references to already
live input as new allocations. The defaults admit an ordinary near-2-MiB byte
vector; bulk byte adapters avoid per-element work. These SDK defaults do
not replace execution-context-specific IC transport limits. Domain admission,
authorization and truthful custom Serde implementations remain application duties.

SDK argument/reply processing and the SDK wire facade select codec partial
slabs in this same runtime engine. There is no 32 KiB codec partition or fallback
allocator. Selection is synchronous; returned owned buffers have ordinary Rust
lifetimes. Custom serializers can use `cdk_rsx::codec_allocations` for the same
placement preference, while calls directly to cdk-rsx-wire do not select it.
The transient allocator control object uses its Heap's natural alignment and
only natural tail padding: 1,304 bytes at eight-byte alignment on wasm64. Its
location does not determine payload addresses or the separate retained Heap's
protected bootstrap offset. Startup clears the object with all other SDK statics.
Natural alignment does not guarantee that the linker places all hot SDK state
in one 64 KiB tracking region; qualify locality on the final artifact.
Neither a codec scope nor message completion frees live objects. Allocation and
memory-access charges inside codec intervals must not be called pure parsing
costs; measure the complete endpoint as described in the
[runtime guide](../docs/runtime-memory.md).

The [shared-page experiment](../../research/experiments/2026-10-19-shared-pages/README.md)
now passes native and actual-artifact lifecycle qualification. Frozen `b4294990`
passes the 65 transition and 24 boundary cases across KEEP, live buffers across
await/query/trap, sparse 1.5 GiB runtime release/reuse, retained addresses above
4 GiB, zeroed reuse, pre-reopen decoded upgrade arguments and raw rejection of
the old physical profile. Its official PocketIC 16 source/artifact receipts are
separate from the custom performance server.

The [populated SDK screen](../../research/experiments/2026-10-19-shared-pages-sdk/README.md)
passes 96 intervals / 856 updates on current Wire/provider/Store code `be687a22`.
Relative to the first-ten snapshot, summed instructions fall 14.017% for heap,
8.743% for retained and 1.380% for stable, with exact unchanged external-control
instructions/cycles. Current populated RSX Wasm capacity is 16 MiB + 64 KiB.
This is a combined stack comparison, not an isolated allocator effect. Against
the older `296f6309` control, 100k distributed heap preview remains 8.754% higher
and stable preview 9.375% higher. Full-workload results belong to their exact
runtime/application source and are reported separately from this SDK screen.
Historical [1 GiB profile evidence](../../research/2026-10-18-runtime-heap-1g.md),
prior cache qualifications and the
[ten-item simplification batch](../../research/experiments/2026-10-19-page-locality/simplification-batch.md)
remain receipts for their own sources. Native correctness and scoped lifecycle
checks establish no IC throughput result.

Typed module/map conversions preserve source storage. Constructor defaults do
not relocate old resources. Explicit cross-backing relocation and recovery from
stable bytes after intentionally discarding retained memory remain future work.

### 12.4 cdk-rsx: the Wasm application runtime

The Store engine remains independent of async execution. Its application host
is now **cdk-rsx**, a local source fork of the modern IC Rust CDK. Six local crates
provide the API, system bindings, endpoint macros, executor, timers and management
helpers. The shared Wire runtime is based on upstream 0.5.0 with a controlled
single-decode path. Management types and their fixed external Candid adapter
remain outside the core SDK dependency graph. Canister builds use
`wasm64-unknown-unknown` with one controlled
platform profile. System imports, memory geometry and startup operands follow
that ABI; stable64 offsets remain 64-bit. Native targets exist for testing. There is no
old CDK storage module, stable serialization helper, legacy executor adapter or
alternate host crate.
Raw stable-memory access belongs to the Store backend, not the application SDK.
Build checks reject dependencies that reintroduce the competing runtime/storage
crates. The pinned build profile uses the workspace-local nightly-2026-10-15 compiler,
edition 2024 and resolver 3, with Rust 1.99 as the declared language/library
minimum. The default compiler profile enables deterministic SIMD128; relaxed
SIMD, threads and user multi-memory are rejected. The native `cdk-rsx-wasm` tool uses wasmparser and
wasm-encoder to validate complete instruction bodies against an explicit IC
feature profile before and after startup transformation. It checks exact system
import/entrypoint signatures, protected memory ranges and metadata uniqueness.
Native tools do not inherit the canister's linker flags.

An opt-in [page-touch diagnostic](../docs/page-profile.md) adds static
synchronous source scopes through the independent `cdk-rsx-page-profile` crate.
The SDK feature enables marker calls and allocator-excluded diagnostic scratch;
the final-Wasm instrumenter owns supported memory observation and attribution.
Ordinary builds leave the feature disabled, with internal hooks expanding to the
original block before monomorphization. Logical 4-KiB touches, modeled
64-KiB first-event ownership and observed IC instructions remain distinct;
ancestor totals overlap. This diagnostic is not a new persistence system or a
claim of actual replica fault telemetry. Source/native checks, emitted-artifact
checks and actual IC calibration establish distinct coverage; profiled artifacts
use fresh installation and do not promise upgrade-continuous counters.
The [matched RRT/HRRT qualification](../../rrt/research/page-profile-2026-10-19.md)
also checks the disabled feature against the selected ordinary heavy-workload
controls. Enabled instrumentation substantially increases instructions and
changes budgeted scheduling and batch packing. Its page totals describe that
instrumented execution, not an exact decomposition of the ordinary workload.
First-event ownership is not removable cost: later code can need the same
regions, and broad Store scopes can include application callbacks.

System principal reads use bounded stack buffers. Larger system-copy results use
the bindings' uninitialized-buffer APIs and publish the Vec length only after
the complete copy. This removes redundant initialization at that audited
boundary; ordinary Store reads still use initialized slices. Fixed-width codecs
use array chunks, without persisting Rust container layouts or native pointers.

Public typed `#[cdk_rsx::query]` and `#[cdk_rsx::update]` methods encode their
parameter tuple and direct return value using bounded Wire. `WireType` generates
native-only metadata from the same DTOs; Wasm contains no public Candid header
cache, subtype interpreter or runtime type table. Serde field and variant order
is the public contract. Build-time schema checks reject unsupported Serde
representations unless the author supplies an explicit truthful representation.
Shared DTO crates can depend on `cdk-rsx-wire` without depending on the IC SDK.

The pinned runtime and derive are based on `ic-wire 0.5.0`. The common facade has
no Store or Candid dependency; the SDK facade adds synchronous codec allocation
selection. Public payloads use the IC method name as their contract selector.
Explicit internal frames additionally carry method identity and direction.
Consumers own authentication, deterministic DTO order, exact saved retry bytes
and `bytes`, `allocation`, `nodes` and `depth` limits. Decoding preserves the
bounded visitor and complete consumption without serializing values a second
time. Borrowed native decodes keep their input alive; saved state owns its values
before release. Generated public endpoints use owned arguments, which may live
across await. Canonical producer-output checks belong in host qualification;
there is no runtime canonicalizer, old queued-Candid reader or codec negotiation.

Reactor carries saved reply route bytes directly into completion matching.
Inline routes compare borrowed bytes without materializing Strings or byte
vectors; external routes retain the ordinary owned-byte comparison. Producer,
completion kind, route content and duplicate checks still precede depositing
the outcome. This changes no transport bytes or subscription identity.

Outgoing Reactor selection walks only the offered queue prefix. Within one root
scope, scoped Wire views encode saved native routes, operation identities and
bodies directly into the request packet. Inline and contiguous external bytes
are borrowed; segmented values use contiguous scratch only when required by the
Serde byte interface. The byte loans end before mutation or await. The physical
call keeps at most three original lane endpoints for acknowledgement validation,
its epoch and permit; it does not retain an owned copy of the decoded Batch.
New traffic cannot extend those offered acknowledgement endpoints. Workflow
request admission uses the exact compiled persisted-record size rather than
constructing an encoding solely to count bytes. These changes preserve the
existing byte/item limits, oversized-first-frame behavior and saved retry data;
performance qualification requires the matched full workload.

Fourcans ingress now accepts one compact request and returns its durable receipt
ID; workflow construction and initial execution occur later through an
Interactive driver on the same Reactor scheduler. This deliberately changes
admission timing: queue acceptance does not promise successful workflow
admission. `request_status` reports Pending, Started with the actual workflow
execution ID, or Rejected with the original admission problem. Inspection keeps
its existing execution-ID contract. Caller, peers, input numbers, relative delay
and receipt time are captured before enqueue. Workflow creation, wake and replay
expiry times are derived once at actual admission: waiting in the ingress queue
does not consume a workflow's scheduled delay or replay window. Once an effect
has a saved identity and request, retries preserve its exact timestamps and
bytes; admission does not refresh an existing effect. Started receipts expose
receivedAt, so receipt-to-completion latency includes the application queue but
excludes time spent in the IC ingress queue before receipt.

One module owns a fixed-capacity `retained::PageLog` of reference-free 160-byte
records. The append index plus one is the receipt ID; the same slot becomes the
durable receipt, avoiding a second index or per-request module. A persisted FIFO
cursor and slots commit with workflow creation in one root scope. Recovery derives
pending work from length minus cursor and reinstalls its shared driver. Ingress
checks cached immutable authorization, finite inputs and queue capacity. The
16,384 slots are fully reserved at installation, with at most 4,096 pending
requests; ingress never allocates storage and never evicts or reuses receipts.

PageLog puts each page's append count beside its records. An allocation occupies
exactly 64 KiB: the Store's 64-byte prefix, a 16-byte collection header, up to
409 complete records and unused tail bytes. The final page admits only the
remaining 24 positions. Its 41 pages reserve 2.5625 MiB plus a small immutable
directory, replacing the vector's roughly 4 MiB backing and separate length-page
write. Startup checks the full-pages/partial-tail/empty-pages prefix and rebuilds
a transient appender containing private offsets and the exact Store opening
identity. Each operation re-admits the live resource and owner, obtains a fresh
sparse region and checks the selected payload before native reads or writes.
Retirement invalidates bindings; reopening and KEEP rebuild them. No pointer,
resource pin, runtime schema lookup or revision-publishing mutation is cached.

A successful append changes its local count and one complete slot in the same
absolute 64 KiB payload region. Filling a page also advances the transient tail,
so the next append need not reread the old page. Native changed-byte comparisons
and boundary tests check this layout; they are not IC page-metering evidence.
Whole ingress still touches root authority, Store admission, codec and runtime
state, so its actual read/dirty union and instruction reduction require matched
IC tracing. Queue and workflow admission counters remain distinct, and
queuedRequests must be zero before declaring the workload drained.

The [generic PageLog lifecycle gate](../../research/experiments/2026-10-19-packed-admission-pages/lifecycle/README.md)
passed with ordinary generated roots: boundary-crossing trap rollback, exact
append IDs and all record words, changed-binary KEEP/appender restoration,
capacity rejection and retired cached-handle rejection after replacement.
Retirement here qualifies logical liveness, not physical reclamation. The
[matched Heavy16 packet](../../research/experiments/2026-10-19-packed-admission-pages/heavy1500m/README.md)
separately records combined PageLog, deferred-reclamation and scheduler results,
including completed work and empty candidate Store retirement queues. Its
instruction and page totals are whole-workload measurements, not an isolated
collection speedup or pure CPU cost.

The current 160-byte admission layout and admission-time clocks passed focused
native delay/reopen/rejection tests and a freshly installed, complete IC workload
in the [current comparison](../../research/experiments/2026-10-20-motoko-current/README.md).
This does not claim a KEEP upgrade from the abandoned 176-byte application
schema; PageLog's generic lifecycle behavior and that prototype layout change
are separate qualifications.

Raw `query`/`update` attributes require exactly one owned `Vec<u8>` argument and
result plus `max_arg_bytes`. Guards run before the generated pre-copy length
admission. Handlers decode their protocol and return reply bytes directly, with
no Candid blob wrapper. A codec failure after mutation must trap to preserve IC
rollback. `Call::with_args` uses bounded Wire and `Response::wire` decodes the
direct return value. Controlled frames and fixed external management protocols
use explicit raw bytes. Oversized successful peer replies are uncertain outcomes,
not evidence that a remote effect failed.

`root::with` and `with_store` delimit synchronous Store
access; application code returns owned data before an `await` and reacquires
access afterward. The advanced lease API remains available. The call layer
rejects scheduling an IC call while that lease is held. This is a call-boundary
check, not a compiler proof about arbitrary user-written Future implementations.
The controlled compiler also enables and denies `must_not_suspend` for advanced
Store leases. Its incomplete nested-type propagation supplements scoped access
and the runtime guard; it is not a complete effect system. `root::read` supplies
an immutable service view, rejecting mutation through its access capability.

Native descriptors derive the public Wire interface from endpoint and constructor
types with the selected revision's Cargo features. Raw methods emit the separate
`cdk-rsx:raw-methods` section. The final validator checks the combined callable
names and modes and rejects overlaps, duplicates and reserved declarations.
Raw schemas remain explicit protocol declarations. No interface-query export,
handwritten authoritative interface or application codec fallback is generated.

The [app builder](../tools/build-app.py) accepts an independent Cargo manifest,
package, revision features and output directory. It builds the native library,
invokes generated `root::wire_interface()`, builds wasm64 with the same feature
selection and validates the final artifact. It publishes `.wire.json`, generated
TypeScript bindings and the matching runtime, with receipt hashes. The
[build guide](../BUILDING.md) specifies the workflow; example builds use it too.

The research-only [parallel stage driver](../research/experiments/build-parallel/README.md)
overlaps native interface generation and raw Wasm compilation in separately
owned targets, using the canonical stages. It preserves feature equality,
source verification, artifact checks and publication; failures stop both workers
before releasing their locks. The normal CLI remains sequential.

RRT workflow build scripts pass their authoritative JSON to the Takt generator
through `include_str!`. The compiler therefore records its content as a build
input, including JSON used from helper Rust modules. This avoids the pinned
Cargo content cache's mtime-only handling of runtime file reads registered with
`rerun-if-changed`: an older-timestamp, same-size JSON change must still regenerate
the workflow. The generator consumes the included source directly; it adds no
second schema or canister runtime work.

The research-only [provisional screen builder](../research/experiments/provisional-interface/README.md)
can omit the native application/descriptor stage when a reviewed manifest freezes
the qualified control's complete interface inputs, lockfile, feature selection
and artifact hashes. It uses the ordinary wasm64 compiler profile, full Wasm
contract checks and final-artifact tools. Its historical DID reuse experiment
is not a qualification of the new Wire builder.
Its receipt says unqualified and its completion marker is `SCREEN_SHA256SUMS`;
both builders invalidate either old marker before replacing an artifact set.
The file list is a reviewed assumption, not an inferred type-equality proof.
Exports check names and modes only. A selected candidate still requires the full
canonical build, exact freshly generated interface and behavioral qualification.
The tiny actual-Wasm proof produced byte-identical canonical/screen artifacts and
rejected a changed endpoint type and feature selection. This establishes the
build mechanism, not application throughput or a cold/warm build speed ratio.

The historical [Candid experiments](../../research/experiments/2026-10-17-candid-wasm-size/README.md)
and [adoption report](../../rrt/research/optimized-candid-adoption-2026-10-19.md)
retain their original artifact boundaries. They are evidence about the replaced
public codec, not performance claims for Wire. The codec placement preference is
independent of the format. Fresh complete-workload, populated-application and
actual async/upgrade qualification applies to the new integration.

The timer runtime's private self-call requires the global-timer hook and rejects
external callers. It sends a framed Wire `u64` task-ID request and receives a
framed unit response using its private method identity. Its raw-method metadata
participates in the export union and is excluded from the typed public Wire inventory. The existing
task executor, callback accounting and cleanup remain in use. Other reserved SDK
names, modes or public declarations are rejected during artifact validation.

Future, callback and timer allocations live in the transient allocator. They
survive ordinary message boundaries, including suspension, until completion or
cleanup. Rebuilding this allocator while the old binary still owns callbacks
would invalidate those allocations. Therefore the root marker generates a
pre-upgrade guard that requires zero outstanding CDK call callbacks and an idle
executor. Canceling a future does not erase its outstanding callback obligation.
The executor also accounts for timer dispatch contexts. This check occurs at
upgrade, not on every ordinary Store open. Callback scheduling maintains a
constant-size counter; no global scan of stored application data is introduced.

Deployment stops/drains the canister before replacement. A direct upgrade with
in-flight runtime work is rejected and leaves the old executable intact. The
management helper's `InstallMode::Upgrade` always requests retained memory and
runs the guard; it does not expose flags to skip that guard or replace memory.
A controller using raw management calls remains responsible for following this
contract. After quiescence, IC installation atomically replaces the executable,
rebuilds transient state, checks/converts the root and resumes service. DTS can
slice root conversion without exposing a partially converted graph.

An optional `runtime = || { ... }` root argument runs synchronous setup returning
`()` after fresh initialization and after root conversion, with Store released.
A named function may also supply this expression.
Applications reconstruct timer registrations there, using durable schedule data
from the root when required. Registrations and ordinary Rust futures are not
persistent roots. Timer cleanup releases executor contexts, and cancellation
cannot resurrect a deleted timer or retain a dead context that blocks upgrades.

The [fork report](../../research/cdk-rsx-fork.md) records provenance, intentional
removals and qualification. The memory format is unchanged by the fork. This is
a prototype runtime with focused IC recovery tests, not a claim that every CDK
API, timer/cancellation combination or production workload has been qualified.

## 13. Developer experience

The actor declares its selected root once with `#[cdk_rsx::root]`.
The macro generates initialization, a pre-upgrade drain guard, post-upgrade and allocator integration.
Root V1 declares `actor_memory!(Memory)`; a successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Fresh installation constructs
the selected current root directly. An upgrade checks the saved predecessor
contract and runs the typed conversion to completion inside the generated
`canister_post_upgrade`. Shop has no public migration-maintenance phase.

```rust,ignore
// root/mod.rs
#[cdk_rsx::root(bindings = crate::scores::Scores,
    bind = |_, saved| Ok(crate::scores::Scores::bind(saved.players)))]
pub mod memory;
// Scores owns the Map handle and its operations; root only attaches and binds it.
```

The selected root version owns its constructor and converter. Application
methods declare typed IC endpoints and use synchronous root access:

```rust,ignore
#[cdk_rsx::update(guard = cdk_rsx::guards::controller)]
fn put(player: u64, score: u32) {
    root::with(|app| app.put(player, score));
}
```

All four application canisters use this authoring pattern. Their endpoints have
no manual transport encoding, raw Wasm exports, Store reopening or target `cfg`
wrappers. The SDK macros generate the IC-only compilation boundary. Native tests
exercise ordinary domain functions and validate macro declarations; actual wasm64
builds and PocketIC validate endpoint bodies and their transport behavior.

Applications with several modules select `bindings = Root, bind = Root::bind` in
the root marker. Root contains only service attachments and startup wiring, with
no handwritten business methods. Simple apps may bind a single domain service
directly, as Quickstart does with Scores.
`Bindings` generates dependency accessors with visibility matching their fields.
An explicit private `Memory<Mem::State>` field becomes direct scoped `self.memory`
access and opts into a generated `bind(memory, dependencies...)` constructor in
field order. Ordinary value dependencies use `#[binding(value)]`; shared services
use `Rc`. Without a typed memory field, roots keep explicit constructor wiring.
The initializer validates the installed root, constructs this graph once and
reconstructs it after upgrade. Domain code implements read methods under
`A: Access` and writes under `A: MutAccess`. No user-maintained global registry,
manual memory slots or per-method root reconstruction is required.

The shared controller guard runs before Wire decoding, inside the proper
execution context. Domain errors propagated through the SDK accessor trap the
message. World bounds result counts and cursor inputs. Compile-fail checks cover
incorrect binding signatures, private handles, query mutation and escaping views;
real canister tests check authorization, query write rejection and upgrades.

Shop demonstrates root V1 → V2, nested inventory conversion, changed stock Cells,
adopted descriptions/settings and a new stable pricing module. Quickstart,
workflow and world demonstrate same-contract executable replacement. Every
example has its own Cargo crate, Wire interface, root folder and tests.
Generated hooks hide persistence lifecycle code; typed Wire endpoints and
business authorization remain explicit. cdk-rsx supplies the outer async runtime.

Native/PocketIC tests own old-image construction, assertions, forced failures
and time-slicing probes. The qualification-only memory-demo also uses raw named
roots to test lower-level engine behavior; those are not ordinary actor roots.
These are representative storage applications, not finished Takt/Reactor/Rechain
ports. Macros provide codecs, collision checks, bounds, depth and root identities.
Generated selected-field decoding and constant-offset fixed-prefix access are
implemented. Further startup/compiler and variable-field access optimizations
remain possible without changing the application root model.

## 14. Measurements and their interpretation

### 14.1 Historical compiler SIMD qualification

The current profile enables SIMD128 after a matched PocketIC 16.0.0 experiment
with the pinned compiler. Four artifacts compare scalar/SIMD compilation and
retained/stable Map placement. Each runs the same 256 inserts and four
1,000-operation traces in three fresh canisters. Instruction counts repeat
exactly; independent value checks verify results. At that recorded revision,
enabled artifacts were identical to the corresponding default-profile memory
fixtures. These percentages are not measurements of the current Store format.

Relative to scalar compilation, SIMD reduces sampled instructions by 5.25–5.29%
for hot reads, 3.79–3.84% for varied reads, 0.83–0.90% for replacements and
0.76–0.81% for insertion. This measures the entire compiled module, including
standard-library vectorization. It is not an isolated vectorized search algorithm
or a latency/cycles guarantee. No hand-written SIMD collection implementation is
implied. See the [methodology](../benchmarks/simd.md) and
[frozen measurements](../benchmarks/results/ic-modern-simd.json).

### 14.2 Historical format-5 IC evidence

The format-5 source/artifact-pinned [IC report](../../research/artifacts/2026-10-16-store-implementation/ic-before.json)
recorded kernel opening at **241,416 instructions**, unchanged across sampled populations
and retirement backlogs. With 1,024 nested children, a complete nested lookup
costs **1,443,076 instructions** with zero, 1,024 or 8,192 pending retirements,
after a keep-memory upgrade and after reclamation. These fixed costs establish
that opening and lookup do not scan unrelated state; they do not establish that
metadata access is free. The fixture creates its controlled backlog through raw
owner transactions because ordinary module updates amortize cleanup.

The format-5 actor installation probe measured **4,107,351,867 instructions over three
rounds**, with a queued update waiting until V2 is active. A late failure restores
both arenas byte-for-byte and the old executable. This is migration correctness
and isolation evidence, not an application-throughput benchmark. See Section 15
and the [verification record](../docs/verification.md) for scope and reproduction.

Those IC [samples and proof flags](../../research/artifacts/2026-10-16-store-implementation/ic-before.json) use controlled
wasm64 binaries and record their artifact/source fingerprints. Matched placement
samples use the same hybrid kernel and vary only the scores map's arena; root
and common metadata remain retained. Nested-state samples separately measure
kernel opening, module binding and a complete lookup before/after backlog growth
and an actual binary upgrade. Counter intervals exclude reply/post-return work
and do not represent complete replicated-message cycle cost. Sparse high-address
markers qualify address width and persistence, not fully populated memory.

### 14.3 Historical native format-4 measurements

The native results below describe the earlier source-pinned format-4 snapshot.
Format 5 adds automatic rooted lifetimes and stronger catalog contracts, so
these older numerical costs do not measure the current implementation.

The preserved [scaling report](../benchmarks/results/scaling/README.md) measures the
format-4 kernel at independently varied live-resource count, retirement backlog,
child population and conversion cardinality. Each workload completes correctness
assertions before its results are published. Source/build/run manifests and an
executable hash identify the measured code. Native requested bytes include
metadata and undo-journal reads; they are not IC page faults, physical reads or
instruction counts. Single elapsed-time samples are diagnostic, not statistical
latency claims.

Store opening takes 12 backing reads requesting 240 bytes, unchanged from zero
through 70,000 live or retired resources, including a separate retirement queue
for each owner. Of this, one read requests the 144-byte stable anchor. Root
binding plus reading its scalar record is measured separately: 171 reads / 2,900
bytes at 64 through 70,000 filler resources. The root is deliberately created
last. This demonstrates direct access rather than a scan over intervening state;
it does not claim that root decoding or every complete lookup is free.

Attaching a typed stable child beneath a live parent's map requests 9,196 bytes
in this trace, unchanged with 0, 64, 1,024 or 8,192 descendants, and reads no stable
payload. Repeated scalar edits that retain that child's unchanged handle likewise
have constant costs. The unranked attachment fixture exercises shallow parent
ancestry; arbitrary broad unranked ancestry remains subject to the exact fallback
budget.

The fresh-view point-lookup trace reopens the kernel and root for every key, then
follows a Map value to an independently allocated Cell. At 70,000 Cells it
requests about 7,720 bytes and 268 backing reads per key. Reusing one immutable
view for the 256-key batch reduces these to about 4,308 bytes and 78 reads. These
figures expose remaining local metadata and decoding costs even after global
startup scans are removed. Cells alternate retained/stable placement. A separate
16-map interleaved trace verifies that retained-only lookups make no stable calls
after opening and verifies the stable reads against an independent value oracle.

A disposal request has the same 1,616 requested read bytes with zero through
8,192 descendants. Physical reclamation remains proportional to the graph: the
8,192-child fixture takes 3,074 turns at eight work units per turn. Its worst
measured whole turn requests 215,770 read bytes and writes 18,426 bytes. Work
units include bounded retention-index and allocator work; they are not IC
instruction allowances.

Dynamic conversion is measured with aliased child modules, further child modules
and opposite-tier nested maps. The 1,024-unique-child fixture takes 384 copying
turns and 6,144 charged items; no turn exceeds the configured 16-item allowance.
All aliases resolve to one replacement, every value and placement is checked,
and final live resources return to baseline. Metadata/allocator traffic is much
larger than charged encoded-item bytes. These are bounded-work and correctness
measurements, not proof that arbitrary application converters fit one IC message.

The focused [hybrid routing report](../benchmarks/results/hybrid/README.md)
separately measures four 4,096-operation Map traces through already recovered
handles. Retained lookup and replacement make zero stable backing calls after
open. Stable operations read their payload arena and shared retained metadata.
This report excludes per-operation root decoding and is not interchangeable with
the fresh-view scaling trace.

### 14.4 Earlier locality experiments

The earlier 32-workload native matrix, 20-case locality matrix and their
[combined report](../benchmarks/results/REPORT.md) are historical snapshots.
Their exact-byte assertions established the value of separating key/index
regions from payloads; locality changed with access pattern and small scalar
costs could regress. They are not measurements of formats 4 or 5 or their newer
conversion engine. No universal speedup over Motoko, stable structures or another memory
library is claimed. [Verification](../docs/verification.md) records the final
executed qualification, while [status](../docs/status.md) keeps the remaining
limits explicit.

## 15. Qualification and remaining work

The [combined computation simplification qualification](../../research/experiments/2026-10-19-page-locality/simplification-batch.md)
covers the current unified runtime allocator, complete native writers, direct
root loans and format-14 metadata. Native correctness, actual async/trap/KEEP
lifecycle and matched Heavy16 work checks pass. The Heavy16 instruction gain is
selected; ordinary populated heap/retained/stable application regressions are
explicit follow-up targets. This establishes workload-specific improvement,
not universal collection performance. Demand allocation from a shared Wasm-page
pool and public Wire conversion are subsequent work, not features of those
measured artifacts.

The current implementation supports wasm64 canisters only. The target experiment
was removed at the user's request; the runtime, builders and active qualification
harnesses have one RSX profile. Native tests/tools and the independent upstream
wasm32 benchmark control remain separate. Saved bootstrap ABI/geometry checks
and bounded retained windows are preserved. The
[removal record](../../research/2026-10-18-wasm64-only.md) records changes and
validation for this source.

The preceding [integration review](../../research/2026-10-18-housekeeping.md)
corrected control-cache diagnostics and propagated complete endpoint accounting.
Its dual-target qualification describes that historical source. Its full native
workspace passed 942 tests; the standard check passed 1,510 executions across
feature configurations. Those counts are not reruns of the wasm64-only revision.

The broad thirteen-family encoded API suite now uses the same generated-endpoint
observer as the focused comparisons, with body/inner counters kept separately.
One untimed no-op precedes each measured sequence. Per-step memory diagnostics
use a separate replay so they cannot interrupt the primary sequence. The native
retained Map/HashMap/Vec suite remains separate and component-only; its primary
consecutive-call mean includes all 32 calls. Historical reports retain their
original boundaries. No observer here counts later async callback executions.

The [selected retained experiment](../../research/experiments/2026-10-18-retained-upgrades/selected-qualification.md)
combines height-grouped Map pools, tiled HashMap/Vec iteration and the bounded
coherent control cache. Its exact SDK passes 791 native tests, ten fresh actual
IC upgrade/failure artifacts and a twelve-cohort public comparison with 600
isolated measurements and 4,608 consecutive updates. Separate component artifacts
also reject actual Map/Hash format transitions. The report retains stable
population/batch-write and HashMap-clear regressions, memory growth, and the
difference between body timers and complete-call cycle debit. The qualified implementation is integrated into main. Cache benefits
are measured for the populated working set, not cold open or arbitrary graph size.

Application performance comparisons now lead with the complete generated
endpoint's metered instructions. The [measurement guide](../../bench/measurement.md)
defines body/hot intervals, complete endpoint counters and cycle debits separately.
The [four-way audit](../../bench-2026-10-18-133650-whole-instructions.md) preserves
the original body and outcome measurements while also counting decoding, reply
and cleanup. IC memory-access charges paid before a body timer still consume
execution instructions; fixed cycle fees do not. These counters exclude
scheduler-only round accounting and include a small observer overhead. A
state-dependent no-op must not be subtracted as a universal base cost.

The [direct retained implementation](../../research/2026-10-18-direct-retained.md)
has fresh native/static tests and actual wasm64 qualification under the existing
Store/root model. Four freshly built artifacts exercise unchanged KEEP adoption,
native value conversion, incompatible ABI rejection, rollback, query discard,
aliases and final-detachment reclamation. Its dedicated comparison records
ordinary operation bodies separately from admitted loops and distinguishes
matching-algorithm heap controls from standard Rust collections. The
[dated report](../../bench/retained-native/benchmark-2026-10-18.md) carries the
measurements; they do not imply universal heap performance. That measured revision
used reference-free values. The subsequent owning-slot, Native Cell/payload,
queue and small-map extensions have native tests. A dedicated
[five-artifact PocketIC fixture](../../rrt/bench/native-safety/README.md) now
qualifies rich native slots, segmented payloads, shared opaque children, late
endpoint trap rollback, unchanged KEEP, atomic rejection of a same-size nested
ABI change and explicit root/child conversion preserving aliases. It also tests
inline/external BoundedNat replacement and numeric bound rejection, plus a native
field reorder on a type whose encoded contract and slot size remain unchanged.
Recursive native Cell/Slice graph identities are covered by separate SDK tests;
the IC fixture's mixed encoded/native record is nonrecursive. The source
and artifact receipts identify the tested implementation. The adopted RRT
increment has separate matched throughput and SDK regression evidence; later
representation experiments still require their own qualification. Changed
HashMap/Vec layouts still need an authored adapter.

The current [bulk-construction selection](../../research/2026-10-18-bulk-construction.md)
keeps allocation-history Map writers, ordered copies/Set merges, compact group
trimming, owned hash input batches and direct frozen HashMap source reads.
Hash targets retain ordinary insertion order. Neither rejected source-consuming
migration nor rejected hash regrouping is carried as an alternative runtime
path. Store remains collection-independent and persisted formats are unchanged.

Qualification separates exact-source correctness, matched ordinary-operation
preservation, current API coverage and dedicated migration/authoring gates.
Fresh rebuilt byte-identical artifacts may inherit prior execution evidence only
through an explicit source/artifact lineage receipt; source similarity alone is
insufficient. The tests cover both storage backends, opaque/nested references,
reopens, growth/split boundaries, early/late traps and actual IC rollback.
Small measured setup/codegen costs remain explicit in the dated reports; a
faster construction does not waive material later-operation regressions.
Instruction prefixes, complete charged installation, committed memory and
separately instrumented peaks retain their different measurement boundaries.

The [Store follow-up](../../research/2026-10-17-store-next.md) qualifies streamed
source traversal, amortized continuation publication, installation progress,
Principal object capabilities, descriptor initialization and raw lifecycle
boundaries. Final native/static checks and the complete matched collection suite
pass against the frozen integrated SDK. Fresh actual IC campaigns pass ordinary
and recursive applications, collection conversion/boundaries, raw lifetimes,
sparse high-address markers, large-payload migration and late-trap rollback.
Component measurements, rejected target builders and final lifecycle/migration
receipts retain separate source and artifact boundaries. The [verification record](../docs/verification.md)
identifies completed scenarios, exact commands and remaining limits; benchmark
figures stay in the dated research/performance reports.

Earlier [populated-app fixes](../../research/2026-10-17-trial-fixes.md),
[app retests](../../research/2026-10-17-trial-app-retests.md),
[playground remediation](../../research/2026-10-17-playground-remediation.md) and
optimization rounds retain their frozen receipts. They establish earlier
behavior, not automatic qualification of a later source revision. Current
checks cover native contracts, independent application builds, ordinary scoped
operations and actual canister lifecycle behavior; future collections and
application conversion graphs still need their own checks.

Compile-time graph evaluation still has a scaling limit: an artificial chain of
33 distinct authored types exceeded a 90-second native-check cap, while concrete
self/mutual recursive schemas compiled. This is separate from runtime instance
depth. Recursive attachment costs and client-cursor parsing remain outside the
ordinary collection performance gate.

The independent Store-only collection example passes scoped access, ownership
and resumable conversion tests. It uses the same author interface as standard
collections. Its Stack adapter also passes actual IC oversized-item conversion
in both placements through the Store progress probe. This does not qualify
arbitrary future unsafe collections or application upgrade graphs.
The [API expansion](../../research/2026-10-16-collection-api-expansion.md),
[crate extraction](../../research/2026-10-16-collection-crate-boundary.md) and
[preceding format-8 implementation](../../research/2026-10-16-shared-store-performance-pass.md)
retain their historical sources and evidence.

Independent reviews covered identity checks, module-name collision handling,
group ownership/coalescing/reclamation, Map slab lifetimes, runtime startup and
measurement attribution. Findings produced regression fixes for foreign group
aliasing, writable allocator controls, zero-byte leaf borrowing, and excessive
tiny-map reservations.

The current actor installation probe crossed IC execution rounds. A queued
update executed only against the finished V2 root; a late trap
restored both arenas byte-for-byte and the old executable. Four ordinary canisters
separately qualify generated lifecycle hooks. The finite installation budget and
unqualified checkpoint-restart/full-capacity cases remain explicit limits.

The cdk-rsx fixture additionally qualifies cross-subnet await/callback delivery,
Store access during suspension, 64 callback-trap recoveries with live future
allocations, dual-arena callback rollback, in-flight upgrade rejection, observed
stop/drain, keep-memory replacement and timer reconstruction. SDK-owned backing
growth also survives subsequent calls, query discard, traps, retry and binary
replacement under the cached host. Source review and
native regressions cover timer context release and cancellation restoration.
These focused cases do not qualify every cancellation or timer combination.

The separate [scoped native callback fixture](../../research/experiments/2026-10-20-minimal-runtime/ic-evidence/callback-safety/README.md)
passes 11 actual wasm64 gates against its frozen typed-module runtime. Real
Reactor acknowledgement, native mapper and handler callback traps roll back
retained mutations, run SDK cleanup in fresh actor frames and release physical
slots. Exact saved retry bytes, receiver deduplication, uncertain native identity,
early handler replies, explicit reconciliation and rejection of pending KEEP are
checked before drained KEEP and further real calls. IC logs prove the injected
awaited trap branches executed. This qualifies that runtime/artifact boundary;
full application, changed-layout conversion and other callback combinations have
separate evidence.

Tests cover nested references through splits/deletes, aborted identity reuse,
warmed-cache foreign handles, more than 255 instances/groups, bounded retirement,
named migration, schema mismatch, source-name/startup-order changes, and real IC
upgrades. See the [verification record](../docs/verification.md) for final counts
and commands.

The delivered boundary is deliberate:

- Compiled contracts, ranked acyclic references, direct descriptor locations and
  fixed-anchor opening remove global scans from ordinary calls. Recursive and opaque unranked
  graph rewiring retains a bounded exact ancestry fallback.
- Store's generic typed plans support statically supplied collection adapters,
  dynamically discovered children, tracked resources and persistent aliases.
  Standard Map/NodeStore/Cell helpers live in Collections; ModuleRef and object
  conversion stay in Store. Queue/History/RTree-specific conversion and changed
  keys need an authored adapter or low-level migration. Each root/item constructor remains bounded authored
  work; arbitrary Rust continuations are not persisted.
- Rooted resources automatically retire after their final persisted pin. Bounded
  reclamation handles descendants while preserving surviving aliases. There is no tracing GC, cyclic resource ownership or automatic ownership
  inference from a copied handle. Logical NodeId cycles live inside an explicitly
  owned store and require an application node-deletion policy.
- The IC provides whole-execution cross-arena rollback. Local returned errors across independent
  stores and automatic identity-preserving live relocation are not implemented.
- Generated fixed fields use explicit offsets and narrow writes, including
  fixed prefixes beside variable data. Fixed reference setters account for their
  own edge delta; variable-field getters/setters still decode/repack the object.
  Direct retained collections add a compiled native slot ABI with typed owning
  handles and explicit dynamic payload storage; arbitrary Rust heap persistence, native-file power-loss
  recovery and comprehensive corrupted-image validation are not claimed.
- The controlled wasm64 profile requires keep-memory upgrades and the generated
  cdk-rsx drain guard. Ordinary futures are transient; persistent application
  workflows must save their own state in Store. Full-capacity and exhaustive
  cancellation/runtime recovery remain separate qualification obligations.
- Measured byte traffic and instruction samples do not establish universal
  speedups or complete replicated-message cost.

The [17 October hypothesis review](../../research/2026-10-17-possible-bugs-verification.md)
records the pre-change findings, including installation progress, codec
capabilities and raw callback/anchor defects. The
[follow-up](../../research/experiments/2026-10-17-store-next/README.md) distinguishes
implemented fixes, rejected layouts and the remaining consuming-conversion
proposal. Earlier review evidence does not qualify the later implementation.

The compact allocation headers place live authority in bands shared
by 32 arenas. Compiled geometry replaces per-arena magic checks and location
caches. Map branches route directly through encoded separators; a statically
eligible fixed-value profile reuses payload slots without rewriting unchanged
values. Checked public admission permits private node and payload access through
the shared author interface; RTree uses the same boundary for its fixed node
extent, retaining separate admission for decoded continuation frames. The first
arena in a band reserves extra metadata capacity, and splits,
growth and generic value profiles can still repack. These are workload tradeoffs,
not a universal claim of fewer IC region charges.

Resource-private structural pools, ABI-2 mixed object prefixes and field-local
reference accounting remain shared machinery. Bounded read windows and
immutable access proofs reduce traversal work, and the complete sequence engine
uses pooled structural nodes with batched page reads and prefix removal. Root ownership,
opaque attachments, mixed backing and explicit composed upgrades remain the
application model. Public identities retain generation and owner checks; a
trusted collection may traverse its own private links after resource admission.
This changes where internal checks occur without giving application code an
unchecked object-access interface.

The reusable buddy allocator remains underneath private pools. It charges one
64-byte header per physical control/slab, while slots share bitmap authority.
Pools serve sequence structure and selected Hash, Radix and Bloom nodes/entries;
extending them to ordered Map requires separate representation and workload evidence. Mixed
records preserve narrow fixed-field access, but variable-field access still
decodes/rebuilds the object. Independent variable-field mutation and Map node
policy independent of buddy geometry remain opportunities. Future
changes must preserve useful key/value separation and measure first-access
locality as well as repeated-operation overhead.

The [experimental decision](../../research/2026-10-16-next-store-experiments.md)
and [mo:fast optimization reference](../../research/2026-10-16-mo-fast-optimization-reference.md)
explain why compiled representation and direct range access were chosen before
marginal publication or host-lifetime patches. A compiler plugin or general
collector is not required for this implementation. Performance results belong in
dated benchmark reports and research, separate from this paper. Qualification of
earlier formats remains historical evidence. The [format-7 qualification
record](../../research/artifacts/2026-10-16-typed-rooted-production/qualification.md)
and [format-8 API record](../../research/2026-10-16-collection-api-expansion.md)
identify their own artifacts and application/runtime checks. The
[round-2 record](../../research/2026-10-17-round2-optimization.md) and
[verification](../docs/verification.md) identify the current implementation and
its fresh qualification. Changed formats and sources are never qualified solely
by old results.

An isolated [retained tracing experiment](../research/experiments/tracing-arena/DURABLE.md)
tests a different ownership boundary: one root-attached Store resource owns an
arena whose internal objects use compiled trace plans instead of per-object
Store reference accounting. Its fixed 512-object mechanism has passed changed
binary KEEP during marking and sweep, trace-contract rejection and atomic IC
rollback. It is not adopted by the production Store. Growth, stable-memory
tracing, general safe publication and the current per-object last-alias lifetime
semantics are outside that proof; its lifecycle results establish no RRT speedup.

A subsequent dynamic typed-region experiment adds growing local storage,
chunked payloads and an explicit bridge for foreign Store references. Its
[actual IC lifecycle checks](../../rrt/research/typed-region-lifecycle-2026-10-19.md)
cover interrupted marking, sweep and foreign release across changed-binary KEEP,
trace-contract rejection, stale generations and rollback of reuse and content
mutations. Those checks qualify the recorded experimental layout, not subsequent
allocator changes or fresh growth inside the trapping entry. The separate
[full-workload evaluation](../../rrt/research/typed-region-heavy16-2026-10-19.md)
and [slab follow-up](../../rrt/research/typed-region-slabs-heavy16-2026-10-19.md)
do not justify adopting it. The latter replaces individual backing allocations
with region-owned reusable slots. A further
[packed-index experiment](../../rrt/research/typed-region-btree-heavy16-2026-10-19.md)
combines degree-eight pages, one admitted mutation scope and tracing of initialized
prefixes; it also remains unselected. Neither changed layout inherits the earlier
lifecycle qualification. It remains outside the selected Store and supported
application API; general safe publication, stable-memory tracing and generational
collection remain outside this experiment's scope.

The [Rust/Wasm modernization record](../../research/rust-wasm-modernization.md)
tracks the current compiler/edition baseline, typed final-Wasm validation,
interface generation, root attribute, immutable access and buffer/SIMD qualification.
Its implementation and measurement evidence distinguish adopted changes from
remaining experimental opportunities.

## Source and implementation notes

The earlier detailed investigations remain applicable as evidence, with their
recorded revisions and limits:

- [Motoko implementation findings](research/README.md) and the frozen
  [port requirements](needed.md).
- [IC execution and page behavior](research/ic-execution.md).
- [Motoko actor-body upgrades and EOP checks](../../research/motoko-actor-upgrades.md),
  [atomic IC upgrade execution](../../research/ic-atomic-upgrade-execution.md),
  and [root-as-actor-body direction](../../research/root-as-actor-body.md).
- [Hybrid-memory routing and lifecycle findings](../research/hybrid-memory.md).
- [Scalability and build-time contract findings](../research/scalability-and-build-contracts.md).
- [Wasm64 integration findings](../research/wasm64.md).
- [Current Rust, Wasm and IC modernization opportunities](../../research/rust-wasm-modernization.md).
- [Canister lifecycle and Candid host findings](../research/canister-lifecycle.md).
- [Automatic identity and upgrade findings](../research/automatic-identity-upgrades.md).
- [Structural schemas and memory revisions](../research/structural-schemas.md).
- [Versioned memory-convention findings](../research/versioned-memory-conventions.md).
- [Map locality findings](../research/map-locality.md).
- [Storage format](../docs/storage-format.md), [allocation groups](../docs/allocation-groups.md)
  and [backend contracts](../docs/backends.md).
- [Store implementation](../crates/cdk-rsx-store/src/storage.rs),
  [standard collections](../crates/cdk-rsx-collections/src/lib.rs),
  [Map implementation](../crates/cdk-rsx-collections/src/map.rs),
  [independent collection example](../examples/custom-collections/README.md),
  [module catalog and migrations](../crates/cdk-rsx-store/src/module.rs) and
  [typed upgrade engine](../crates/cdk-rsx-store/src/module/upgrade.rs).
