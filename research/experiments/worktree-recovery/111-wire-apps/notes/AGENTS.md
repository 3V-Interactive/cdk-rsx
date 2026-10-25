# Prototype development

Read [convention.md](convention.md) when authoring application memory contracts,
root setup or upgrades. It is the canonical memory-folder and lifecycle guide.

This repository is an unreleased prototype. We do not need backward compatibility
with earlier iterations of this memory kernel, its storage formats, APIs, or
examples.

When the design changes, update the implementation, examples, tests, and current
documentation together. Remove superseded code, adapters, compatibility branches,
obsolete fixtures, and unused dependencies. Do not keep a second implementation
or old API merely to support an earlier prototype.

The product priorities are concise application code, composable module-owned
memory attached to one actor root, and safe explicit root upgrades. Current
internal formats, handle widths, metadata, allocator policies and backend
abstractions are hypotheses, not compatibility requirements. Explore simpler
designs when they can materially improve performance without losing those
properties. Isolate measured experiments under `research/experiments/`, label
their omitted guarantees, and replace superseded production machinery rather
than maintaining alternative legacy paths.

RRT performance work must preserve the behavior of the Motoko implementation.
Freedom to redesign ownership, allocation or reclamation is implementation
freedom: do not improve a result by dropping work, weakening delivery or recovery
guarantees, changing workflow ordering or timeouts, or relaxing benchmark limits.
Use matched workloads and settings. Treat existing port differences as correctness
work and report them separately; matching successful counts alone does not prove
behavioral parity. Pooling and coarser bookkeeping must preserve memory safety,
root composition, supported lifetimes and safe upgrades.

The current RRT optimization target is the complete 16-canister heavy workload.
Use small native probes to diagnose costs and focused tests to establish
correctness, but judge performance changes on matched full-workload instructions,
throughput, latency, memory and completed work. A single collection operation
neither qualifies nor rejects a candidate for that workload. Reuse qualified
control artifacts, running them at the matching topology when needed; do not
substitute eight-canister results for sixteen-canister measurements.

The user explicitly selected `ic-wire` for RRT/HRRT internal messages, Reactor
transport and Rechain blocks. This intentionally changes their byte formats from
the Motoko baseline. Preserve application behavior, exact saved retry bytes,
deterministic block hashing and delivery/recovery guarantees. Bounded Wire also owns public application interfaces. Candid remains only at
fixed external protocols that require it, including IC management calls. Do not retain an internal Candid/CandidX fallback or legacy
reader. Shared Wire contracts own producer/consumer compatibility; coordinated
contract changes replace the previous prototype protocol.

Versioned memory contracts and explicit schema-upgrade examples are part of what
we are building and testing. Keep versions that demonstrate a current, intentional
upgrade scenario; remove versions and migration machinery that exist only to
preserve an abandoned prototype design. Do not add migrations for our own
unreleased kernel format changes.

All project changes belong in this repository. Neighboring repositories are
read-only research material unless the user explicitly authorizes otherwise.

Use at most five active subagents in total, including nested delegations. Count
the whole team before launching or reactivating an agent.

# Keep the whitepaper current

Update `ver1/design/kernel.md` in the same change whenever the kernel's design,
behavior, public authoring model or qualification changes. It is the canonical
whitepaper; keep the repository-level `kernel.md` entry point consistent with it.
Reconcile earlier sections instead of only appending a new section that contradicts
them. Distinguish implemented behavior, measured evidence, historical results and
remaining proposals. Documentation-only edits do not require rerunning unchanged
code tests; verify claims against the implementation and recorded evidence.
Keep `ver1/design/automatic-locality.md` aligned with identity and placement
changes. Keep `ver1/design/memory-layout-and-goals.md` aligned with application
organization and authoring decisions; it records the goals behind the conventions.

# Lean runtime and build-time validation

Prefer compact metadata and small, direct access paths. Do not add fields,
wrappers or checks without a concrete need, or revalidate properties already
guaranteed by the compiled layout, type system or a valid access capability.
The current metadata format and validation layers are replaceable design choices;
simplify them instead of treating their existing overhead as a requirement.

Keep checks, validation, layout computation and other verification at build time
as much as possible. Prefer Rust's type system, const evaluation, derives, code
generation and build tooling for invariants determined by source code, schemas,
codec bounds, collection profiles and declared versions. Invalid static contracts
should fail the build with useful diagnostics; verify that these checks actually
execute during compilation.

Modules, schemas and collection implementations are statically compiled into a
release. Pluggable collections means a common implementation interface, not
runtime plugin discovery. Compile the declared source/target contracts and upgrade
paths. For a declared V1-to-V2 upgrade, both schemas and the conversion are build
inputs; runtime does not discover or reconstruct either schema. At binding and
upgrade boundaries, check that the actual saved root/version and migration phase
match the compiled expectations. Replacing the executable does not itself convert
the persisted bytes.

Keep runtime work proportional to the operation being performed. Do not rebuild
indexes, scan unrelated resources or repeat already established checks on normal
canister calls. Maintain required metadata transactionally and reuse validated
facts within their valid lifetime.

Retain necessary runtime checks for external inputs and changing persisted state,
including installed formats and revisions, bounds, stale handles, ownership and
dynamic reference relationships. Build-time validation cannot establish these
facts. Remove redundant checks by proving the invariant, not by silently trusting
unchecked data or weakening rollback and memory safety.

# cdk-rsx platform contract

All library and tool packages under `ver1/crates/` use the `cdk-rsx` prefix,
with directory names matching Cargo package names. The memory engine is
`cdk-rsx-store`; its Rust import is `cdk_rsx_store`. Standard data structures live
in `cdk-rsx-collections`, imported as `cdk_rsx_collections`. Store must not depend
on Collections or know its concrete handles, views or conversion adapters.
Built-in and independent collections use the same public Store author interface;
keep algorithms, scoped collection views and collection-specific upgrade helpers
with their collection crate. The generic object, access, ownership and upgrade
engines remain in Store. Do not restore legacy collection reexports or privileged
built-in access. Update generated code,
canister dependencies, build tools and examples together when names change.
Do not keep obsolete package aliases. Copied upstream packages retain their own
licenses and provenance, including the Candid runtime/derive, management
types and controlled IC Wire decoder. The original six CDK forks also carry the
CDK-specific removed-API checks; do not apply those API rules to codecs, Store or native tools. Public DTOs derive Serialize, Deserialize and WireType; their declaration order
is their Wire contract. The core SDK has no Candid runtime dependency. The
management-only adapter owns its fixed external protocol codec.

The canister SDK is cdk-rsx and supports only wasm64 canisters. Native targets
exist for tests and tools. Do not restore wasm32 profiles, target-selection
options or compatibility branches. Keep the IC ABI and memory limits at the
platform/build boundary, and stable offsets 64-bit. Qualify platform/runtime
changes with matched performance and actual wasm64 lifecycle tests. Reject
incompatible saved contracts before interpreting retained memory. Keep Store as the only persistence system. Do not restore
upstream CDK storage helpers, legacy executor adapters, the superseded standalone
host or alternate runtime copies.
Retain upstream license/provenance for forked source. Root-generated lifecycle
hooks own initialization, quiescence checking, conversion and runtime restoration.

The IC owns execution rollback. Store write scopes provide access, ownership and
lifetime finalization; they do not maintain undo journals, savepoints or a local
transaction protocol. Persistent mutation failures trap immediately. Keep native
rollback simulation in test-host support, and validate ordinary business
rejections before persistent mutation. Do not restore the removed journal to
make native returned-error tests pass.

Application examples should show ordinary typed cdk-rsx endpoints and scoped
root access. Keep architecture cfgs, raw exports, transport plumbing and
allocator/lifecycle machinery inside the SDK. Native tests exercise domain code;
IC endpoint bodies must be validated with actual Wasm builds and PocketIC.

# Collection representation policy

"Retained collections" means the specialized native retained implementations,
with direct typed access. Encoded collections backed by retained memory are
deprecated and must not be selected for new application work or presented as
the native retained alternative in benchmarks.

The intended API has two choices: encoded collections in stable memory, and
native collections in retained memory. After existing consumers are converted,
remove the ability to construct encoded collections on retained backing,
including placement switches and compatibility paths. This is removal of the
capability, not a permanent optional legacy mode. Extend native collection
operations and tracked owning-value support when applications need them rather
than falling back to encoded retained collections. Preserve one root ownership
graph, opaque module boundaries and explicit checked upgrades. Shared Store
metadata and root/module contract machinery are separate from this collection
representation decision.

# Current Rust and build tooling

Use the workspace-local compiler pinned in `ver1/rust-toolchain.toml` for native
checks and Wasm builds. Source `ver1/tools/env.sh` or the Wasm build environment
rather than selecting a global compiler. Workspace crates use edition 2024 and
resolver 3; do not add compatibility branches for older compiler versions.

Keep the experiment loop fast. Start with focused tests and small matched probes;
run expensive full-workload and lifecycle gates on selected candidates. Reuse
qualified unchanged controls and warm build caches, with one active build owner
per target directory. Investigate repeated dependency compilation, const-evaluation
hotspots and cache-lock waits instead of accepting them as unavoidable. Record
build time separately from benchmark execution; speeding development must not
weaken final behavioral, upgrade or performance qualification.
Choose warm targets by compiler, architecture, profile and required dependencies,
not merely by directory age: a native-only cache can still require a cold Wasm
standard-library build. Share reproduced failures and test-only fixes across
lanes. Before rebuilding a baseline for a familiar failure, check the existing
exact-source evidence and whether another lane has already isolated it.

Keep early experiment evidence compact: exact source/build identity, commands,
raw measurements and the decision are enough for screening. Reuse unchanged
controls by hash. Preserve failures, but defer assembling a full qualification
packet until a candidate merits integration; do not spend the experiment loop
repackaging the same controls or recompiling unchanged artifacts for reports.
Overlap authorized builds with independent read-only review and evidence
formatting when they do not depend on each other; integration still waits for
the required results. Before freezing a sparse worktree, materialize every
affected Cargo workspace member and configuration, then resolve its locked
offline metadata. Recheck this after a rebase instead of discovering missing
paths inside the guarded canonical build.
Resolve dependencies without `--no-deps`: package discovery alone can succeed
with a stale lockfile. Check each standalone fixture's own workspace before
freezing it, including target-specific dependencies used by its Wasm build.
Keep run evidence and reusable binaries outside sparse worktree directories, in
the repository's shared gitignored experiment output directories. Changing a
sparse checkout can prune excluded ignored files; do not make reproducing a
completed experiment depend on those files surviving a later checkout change.
Create experiment worktrees with `git worktree add --no-checkout`, then select
the required sparse paths before populating them. Historical benchmark results
and artifact archives occupy several GiB in a full checkout; copying them into
every experiment wastes disk space and checkout time. Keep all required Cargo
workspace members and configurations, and verify locked offline metadata before
building. Share warm targets by lease rather than copying them into new trees.

For shared Store or SDK changes, run a small populated application regression
screen early when it can reject a candidate before an expensive RRT build. With
two idle warm targets, prefer the reviewed parallel canonical driver for promising
heavy candidates: overlapping fresh interface and Wasm compilation can avoid a
later serial interface rebuild. Keep provisional interface reuse for cases where
it actually shortens the experiment, and qualify selected artifacts canonically.

Do not share mtime-only Cargo artifacts across checkouts. Local path dependencies
can reuse stale code when another worktree has older source timestamps. Use
verified checksum freshness or isolated build state, including proc macros. A
before/after source hash receipt does not prove which cached dependency binary
was linked. Preserve dependency build provenance when qualifying artifacts.

Reusable host runners must select their checkout at runtime, not embed it with
`env!("CARGO_MANIFEST_DIR")`. The pinned content cache has reused such a path from
an identical-source checkout. Pass the artifact/source root explicitly and keep
the output-containment checks; a host-runner path failure does not require
rebuilding unchanged canister artifacts.

Mark the root's `pub mod memory;` with `#[cdk_rsx::root]` in `root/mod.rs`.
Complete root and child memory records derive `Persistent, MemoryContract` in
their `memory/vN.rs`; ordinary value records derive only `Persistent`.
`actor_memory!` declares the root's installation/conversion behavior separately.
Queries use the immutable `root::read` capability, updates use `root::with`.
Guards and codecs in endpoint attributes use Rust paths without quotes.
Generated native endpoint descriptors provide the Wire JSON build input; keep
transport DTOs target-independent and build descriptors with the same features
as the Wasm revision. Do not add handwritten authoritative example interfaces.

Use the Rust `cdk-rsx-wasm` tool for final-artifact transformation and validation;
do not restore a separate handwritten Wasm parser. Compiler, startup or memory
profile changes must run the actual newly built artifacts through PocketIC,
including upgrades and rollback. SIMD choices require matched IC measurements.

Keep an IC research subagent involved throughout memory, runtime and performance
work, including implementation and benchmark interpretation. Have it check the
IC specification and replica implementation, explain target-specific costs and
review proposed optimizations as evidence arrives. Distinguish the measured
PocketIC release from current source, and distinguish Wasm growth pages, OS pages
and metered tracking regions. Record relevant findings in `research/`; do not
treat an initial research report as the end of this role.

For retained/heap performance comparisons, populate collections in earlier
committed calls. Run an untimed no-op update after restoring a snapshot and
before each measured sequence, taking the cycle baseline afterwards; do not
insert warmups between consecutive measured calls. Prioritize metered instructions
for execution-budget comparisons. Report operation-body instructions, metered
generated-wrapper totals and observed whole-call cycles as separate metrics.
An end-of-wrapper observer includes decoding, reply and teardown; state its small
instrumentation overhead and exclusion of scheduler-only round accounting.
IC memory-tracking charges consume instructions; fixed cycle fees do not. Never
present cycle debits as instruction counts or subtract a state-dependent no-op
as though it were a fixed base. Argument handling and
runtime allocation can pay memory-access costs before a body timer, so a low
body count alone does not establish heap-speed or complete-call performance.
Keep diagnostic transport bypasses explicitly separate from normal app calls;
never improve a reported lookup by moving collection prewarming outside its
timer. Use all calls in a sequence for its primary mean and label any excluded
first-call comparison separately.

# Bound modules and opaque memory

Keep persistent ownership separate from transient service composition. Each child
exports an exact-version opaque memory handle; its record and mutable collections
stay private to that module. Parents compose constructors/upgrades and call child
public methods. Build service instances and inject shared dependencies once in
the root marker's `bind` function after installation/conversion. Use `Bindings`
views and `Access`/`MutAccess`; do not add root forwarding closures or Store
arguments to ordinary business methods.
Stateful services declare a private `memory: Memory<Mem::State>` field, importing
`Memory` from `cdk_rsx_store::binding`. The derive uses the memory module's
companion `Mem::MemoryHandle` for the constructor argument. Let `Bindings` generate their `bind`
constructor and use generated field access such as `self.memory.entries()?` in
view methods. Use generated `set_field(value)` for a whole-field assignment;
fixed reference-free fields use narrow writes. Use full-record `get`/`edit` when
the operation needs a record snapshot or a coordinated multi-field edit; do not
restore closure selectors. Do not handwrite an unwrap
constructor or expose the raw bound field publicly. Root wiring remains explicit.

Keep create/move/attach sequences inside one `root::with` scope. All service calls
in it share one write frame. Transient handles/Rc values never pin persistent
state. Query methods use `root::read`; no view or guard may cross await. Raw Store
and constructor APIs are trusted collection/lifecycle infrastructure, not ordinary
cross-module business access. Keep app and bench canisters on this pattern;
explicitly label native raw-Store benchmarks as kernel microbenchmarks.

# Keep actor roots declarative

Application `root/` contains only persistent attachments, their construction and
upgrade composition, and startup dependency wiring. Do not put business methods,
RootView forwarding helpers, dynamic child management, sample records or lifecycle
probes in the root. Stateful modules own their data structures and operations;
endpoints call those modules directly. Put construction-before-attachment and
move/retirement probes in the owning module's tests. Ordinary constructors create
empty domain state unless actual application configuration requires otherwise.
Apply the same separation to example and benchmark canisters.
