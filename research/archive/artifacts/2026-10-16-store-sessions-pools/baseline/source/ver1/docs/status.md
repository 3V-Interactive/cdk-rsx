# Implemented scope and qualification limits

`ver1` is an executable prototype. The [whitepaper](../design/kernel.md) describes
its current architecture; [verification](verification.md) records the executed
checks and distinguishes historical measurements from the current revision.
The application SDK is cdk-rsx, a local wasm64-only CDK fork using Store exclusively;
the old standalone host and CDK storage helpers are removed. All four ordinary
canisters use typed SDK endpoints and synchronous root access; the SDK owns
architecture gating. Optional root startup service graphs wrap the already validated Module,
with the exact memory type checked at build time.

The pinned compiler is `nightly-2026-10-15`; all crates use edition 2024 and
resolver 3. Applications mark `root::memory` with `#[cdk_rsx::root]`, use immutable
`root::read` for queries and `root::with` for updates. Typed native descriptors
generate Candid for each binary revision. The Rust `cdk-rsx-wasm` build tool validates
the complete final module, IC signatures, startup layout and interface exports.
SIMD128 is enabled in the controlled compiler profile; scalar builds exist only
as a benchmark control. The Store suspension lint supplements the runtime lease
guard; neither changes the persistence of ordinary Rust futures.

## Ordinary access and allocation

One logical kernel combines retained and stable arenas in the IC host. Resources
have persisted placement, one namespace and one owner-scoped reference graph.
Resource handles carry a 128-bit kernel identity, reusable slot and nonreused
serial; allocation handles also have an incarnation. Cross-arena handles work in
both directions. Foreign kernel/owner handles remain invalid.

The format-7 resource slot directly locates an immutable descriptor page and its
record; descriptor lookup does not traverse an index. Sparse exact-u64 Patricia
indexes locate owner/kind metadata in at most 64 branch decisions plus a leaf.
Owner metadata indexes catalog kinds and stores the retirement head. `Store::open` checks fixed anchors/geometry; it scans no
resources, descriptor pages or retirement backlog. Later operations check only
the metadata paths they access. No authoritative cache must survive between
messages. This is not a comprehensive corrupted-image validator.

The old 65,536-descriptor table is gone. Physical memory, checked counters and
arithmetic constrain capacity. Descriptor pages and owner/kind index metadata
remain at their high-water mark; freeing application resources reuses those slots
and allocator blocks. Practical qualification is smaller than the addressable
limit and is reported explicitly.

Buddy arenas and automatic allocation groups serve independently implemented
collection layouts. Maps keep key indexes separate from value slabs: misses,
membership and key-only traversal request no value payload; hits request the
selected encoded value. Small maps delay group allocation; mutations can repack
bounded affected slabs. A live-allocation-start bitmap validates block identities
without walking buddy ancestors on ordinary access. Scope-local descriptor and
block caches keep their first entry inline, and checked byte callbacks borrow
retained payloads or reuse scratch for copied backings. Explicit payload batches
publish their changed metadata and revision together; a complex collection
mutation can still require several such batches. Compiled object access admits
fixed Cell/module records once per valid scope and reads exact field ranges.
The cache holds offsets and authority, never native pointers or payload snapshots.
Trusted sequence internals use compact private links after resource admission;
public handles keep their full identity, generation and ownership checks. The
physical ABI remains explicit bytes, not persistence of native Rust structs.

## Compile-time contracts and graph lifetimes

All application modules, schemas, collection code and converters are compiled
into the canister. There is no hot plugin loader or runtime schema discovery.
Derives/const evaluation establish field identities, collision checks, canonical
order, encoded bounds, collection profiles, boundary revisions and plan identity.
`Codec::VALIDATE` and actual-build compile-fail fixtures verify static contracts.
A release may compile exactly V1 → V2; saved root version/phase checks confirm
that expected deployment or resumed job. Current module/collection accesses still
compare saved kind/schema/version headers with compiled constants. Actual input
length, stale handles and allocation bounds retain their local runtime checks.

`MemoryContract` generates typed field getters and `set_<field>` methods for
scoped service views. `self.memory.entries()?` projects that collection; scalar
fields return owned values. Fully fixed records have build-computed offsets:
retained reads lend only the requested field and stable reads copy only that
range. A fixed reference-free setter writes the field slot and resource revision;
reference-bearing replacement still performs full-record retention accounting.
Small bounded strings/bytes with bounds at most 256 reserve their capacity in the
object. Any variable field makes its containing record use canonical framing,
so those getters scan framing and stable reads copy the complete record. There
is no fixed-prefix/variable-tail representation yet. Full-record `get`/`edit`
remain available; custom collections participate through `MemoryField`.

`Codec::CONTRACT` is a 32-byte, domain-separated SHA-256 identity of the canonical
value encoding. `OBJECT_CONTRACT` separately incorporates explicit object width,
alignment, offsets and recursive representation contracts. Both are computed
during compilation; `ModuleRef` also includes the child revision. The 104-byte
root catalog stores `OBJECT_CONTRACT` beside compact `SCHEMA` and explicit
revision. Binding compares saved bytes with compiled constants, without runtime
schema hashing or graph traversal. A changed object ABI is rejected even when
canonical bytes happen to be unchanged. These digests do not prove custom codecs
truthful or mathematically collision-free. Custom composites must identify the
child representations they store. Canonical framing and migration aliases retain
compact `u64 SCHEMA`; Cell's value schema also incorporates its object identity.

`Codec::REFERENCE_DEPTH` supplies a finite static depth for typed contracts.
Ranked resources may point only to known strictly lower-depth resources; actual
handle publication checks that local descriptor relation without traversing the
graph. Unknown-to-known links are also safe without traversal. Opaque/custom
unknown-to-unknown links use the exact reverse-ancestry fallback when needed,
with limits of 1,024 ancestors and 4,096 edges. Exhaustion rejects publication;
it is not an unlimited arbitrary-graph rewiring API.

Creating a module establishes its protected owner-root anchor before running
the initializer. Subsequent resources under that owner participate in automatic
graph lifetime accounting. Persisting a handle pins its target. Removing its
last persisted reference, or leaving a new resource unattached at commit, makes
it eligible for retirement. Moving a handle between containers in one command
preserves it; a Rust copy of a handle alone is not a durable pin. Shared children
survive until the last pin disappears. Commit examines only touched candidates.
`Module::update` performs up to eight reclamation work units before the user
operation; installation drains its root's retirement queue before returning.
Physical cleanup follows counted edges in bounded steps, without decoding
application values or tracing the Rust heap. Idle canisters may retain queued
physical garbage until another update or optional reclaim operation; it is not
an additional application root. Raw unrooted owners retain explicit lifetime
APIs. Actor mode rejects other owners and independent named roots.

`NodeStore<T>` supplies typed recursive logical data with nonretaining `NodeId<T>`
links. Logical cycles are allowed inside its explicitly owned node set. NodeIds
are store-qualified; committed removed identities are not reused. A trapped
execution restores counters with the image, so its unpublished IDs must not
escape the host boundary. NodeIds do not keep nodes alive.
Explicit node removal, store retirement or disposal through the containing module
determines their lifetime. Directly
recursive owned resource schemas and cyclic resource retention remain unsupported.

## Collections and values

Implemented collections include Map/Set, Cell, Blob/BlobBuilder, indexed
Deque/Queue and HistoryRing, AppendLog, NodeStore and RTree. Sequences use a lazy
radix-32 chunk index; cursors seek once and follow links. AppendLog supplies
absolute positions, bounded pages and prefix pruning with allocator reuse.
The common sequence engine now uses eight-byte private links, a 64-byte header,
256-byte radix nodes and 16-byte chunk links. Fixed object values up to 64 bytes
need no per-slot length; a 32-entry `u64` chunk payload is 272 bytes. Variable and
larger external values remain supported through canonical encodings. Public
resource/cursor checks and reference accounting remain. Private blocks still use
the existing buddy allocator with its 96-byte headers; no slab pool has been
implemented in this slice.
RTree deletion condenses underfilled paths and charges search/reinsertion/root
collapse against a node-load budget. It is still a quadratic-split R-tree, not
an R*-tree or a guarantee of logarithmic queries for arbitrary spatial data.

BoundedVec, finite BoundedNat/BoundedInt and an optional codec for the Candid
Principal type supplement existing scalars, bounded strings/bytes and typed
handles. Large values require handles/chunks. There is no blanket persistent
String/Vec/native-pointer codec or unbounded Motoko Nat implementation. AppendLog
is not the complete Rechain byte-addressed block/archive/certification stack.

## Modules and upgrades

One actor root contains inline child records, ModuleRefs and collection handles.
The `#[cdk_rsx::root]` marker generates the one root attachment. Type/file/field names do not locate data;
children need no catalog registration or memory slot. Frozen `memory/vN.rs`
contracts pin exact child versions, and `memory/mod.rs` selects the compiled
current version. Structural codecs and explicit memory revisions remain separate.

`UpgradePlan` composes child conversions and supplies atomic `apply` or persistent
`begin/open/step`. Typed helpers rebuild maps, dynamically upgrade ModuleRefs and
Cells inside map values, add tracked new resources and rebuild NodeStores while
preserving namespaces. A durable source-to-target mapping preserves aliases
across entries/reopen. The first conversion defines a shared replacement;
subsequent aliases must request compatible contracts and semantics.

Persistent map frames resume only active ancestor entries. Completed entry
contexts are freed and not replayed. There is no global 128-declaration cap.
Root and individual entry converters/constructors must still be deterministic,
bounded and fit one invocation; work budgets charge entries, not arbitrary Rust
instructions. Keys are limited to 512 encoded bytes at compile time. Saved
progress/target bytes are checked during replay, independently of compiled schema
contracts. Custom Queue/History/RTree traversal, changed-key conversion and
semantic validation use the low-level Migration API.

`create/create_in` supply a birth-only write capability, save its returned value
once and reject unreachable births. `cx.read()` is read-only; typed constructors
cannot mutate source resources or resources born in earlier invocations. Abort
cleans target births while preserving source authority. Cleanup requests disposal
of obsolete roots/resources, preserves adopted pins and does not wait for shared
aliases to disappear. Explicit discard handles detached sources. Newly created
owner/kind metadata can raise an immutable high-water mark on the first attempted
conversion, even after all application births are reclaimed.

The whole source root is frozen for ordinary writes until activation; sibling
modules are not independently writable during this composed conversion. The advanced staged API allows new-root
operations during cleanup; actor installation finishes cleanup before returning. Raw same-owner maintenance capabilities remain
trusted and can bypass startup service graph gates if misused. There is no inferred semantic
migration, arbitrary persistent Rust continuation or automatic live relocation.

## Actual canisters and platform boundary

Quickstart, shop, workflow and world are self-contained Candid canister crates.
Shop places inventory retained, settings stable and new V2 pricing stable;
workflow has a stable child. Quickstart/world use retained defaults. Controller
checks and finite admission bounds belong to these example apps.

The actor declares its selected root once with `#[cdk_rsx::root]`.
The macro generates initialization, a pre-upgrade drain guard, post-upgrade and allocator integration.
Root V1 declares `actor_memory!(Memory)`; a successor declares
`actor_memory!(Memory, from v1::Memory => upgrade)`. Fresh installation constructs
the selected current root directly. An upgrade checks the saved predecessor
contract and runs the typed conversion to completion inside the generated
`canister_post_upgrade`. Shop has no public migration-maintenance phase.

The driver loops the bounded migration engine inside one synchronous
installation: eight copy items and 64 KiB of logical encoding work per internal
step, followed by physical reclamation in sixteen-unit write scopes. Each scope
releases its transient caches before the next begins. The generated
hook returns only after conversion, activation, job cleanup and reclamation
complete. Any error traps installation; the IC rolls back earlier successful
internal write scopes together with executable replacement. Native callers that
merely return `Err` do not have this enclosing rollback guarantee.

IC deterministic time slicing can suspend this synchronous work across rounds.
Other replicated calls wait until installation succeeds or fails; nonreplicated
queries may observe the older certified snapshot. No partial conversion is
published. Internal write scopes do not replenish the finite whole-install
instruction budget. Source-plus-target storage, per-item work and the 14-MiB
transient allocator remain limits. Exceeding installation limits fails the upgrade.
There is no automatic public staged fallback. Store has no undo journal; root
conversion remains synchronous and independent of the async executor.

The controlled wasm64 profile has a 6 GiB total address limit, reserving the first
16 MiB for statics/stack and transient memory. The 14 MiB transient allocator uses
segregated size bins and a two-level bitmap, boundary-tag coalescing and in-place
reallocation where space permits. The free end extent stays outside bins so
common allocation/free can move its frontier directly. Allocations survive message boundaries until
released. Stable backing capacity is cached under the host's exclusive lease and
updated after successful growth, avoiding a size query on each read or write.
Sustained fragmentation and large concurrent workloads still need further
qualification. The pinned compiler/linker/startup transform is one specific
supported profile, not arbitrary Rust binary compatibility.

Both arena images are required. Stable payloads depend on retained metadata,
so the whole hybrid graph requires keep-memory upgrades. Namespace pairing does
not prove that independently restored images came from the same commit; paired
snapshots must be restored together. Addressability and sparse high-address probes
do not prove fully populated multi-GiB capacity.

cdk-rsx supplies the wasm64 async runtime and enforces a drained callback/task
boundary in the generated pre-upgrade hook. Future allocations survive ordinary
message boundaries; they are not upgrade-persistent. Root runtime restoration
re-registers transient timers after installation. Synchronous Store closures and
call-boundary lease checks keep mutable Store access out of IC suspension.
The host bounds Candid envelopes/decoding; app result bounds still control peak encoding
allocation. Persistent mutation failures trap; the IC owns execution rollback.
Store does not undo ordinary domain errors. There is no native process-crash durability or
returned-error transaction spanning independently formatted stores.

## Performance interpretation

Current scaling workloads vary resource count, retirement backlog, typed/raw
attachment, interleaved placement, dynamic child upgrades and disposal. Counted
bytes reveal algorithmic work. IC samples measure their stated entrypoint bodies,
not complete replicated-message cycle cost or post-return work. Historical native
matrices retain their source/artifact provenance and do not measure the current
format. No universal speedup over Motoko or another Rust memory library is claimed.

Format 7 implements compiled object layouts, narrow fixed-field access and
compact private sequence links. Native checks, independent code review and the
newly built application/low-level IC suites have passed; the
[current qualification record](../../research/artifacts/2026-10-16-typed-rooted-production/qualification.md)
identifies their exact artifacts. Matched performance results are reported
separately; earlier format results do not establish this revision's performance. Remaining opportunities include fixed-prefix/variable-tail
records, private allocation pools, extending admitted object access to more
collections, fewer metadata publications, locality policy and identity-preserving
relocation. None is claimed as implemented here. Full production capacity,
exhaustive async cancellation/recovery, long-run fragmentation and actual
Takt/Reactor/Rechain ports remain separate work.
