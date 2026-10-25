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

Versioned memory contracts and explicit schema-upgrade examples are part of what
we are building and testing. Keep versions that demonstrate a current, intentional
upgrade scenario; remove versions and migration machinery that exist only to
preserve an abandoned prototype design. Do not add migrations for our own
unreleased kernel format changes.

All project changes belong in this repository. Neighboring repositories are
read-only research material unless the user explicitly authorizes otherwise.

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
with directory names matching Cargo package names. The memory library is
`cdk-rsx-store`; its Rust import is `cdk_rsx_store`. Update generated code,
canister dependencies, build tools and examples together when names change.
Do not keep old package aliases. Fork-specific provenance checks apply only to
the six copied upstream packages, not to our Store, derives or native tools.

The canister SDK is cdk-rsx. wasm64 is the default and only supported Wasm target;
native targets exist for tests and tools. Keep Store as its only persistence
system. Do not restore upstream CDK storage helpers, wasm32 branches, legacy
executor adapters, the superseded standalone host or alternate runtime copies.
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
IC endpoint bodies must be validated with wasm64 builds and PocketIC.

# Current Rust and build tooling

Use the workspace-local compiler pinned in `ver1/rust-toolchain.toml` for native
checks and wasm64 builds. Source `ver1/tools/env.sh` or the Wasm build environment
rather than selecting a global compiler. Workspace crates use edition 2024 and
resolver 3; do not add compatibility branches for older compiler versions.

Mark the root's `pub mod memory;` with `#[cdk_rsx::root]` in `root/mod.rs`.
Complete root and child memory records derive `Persistent, MemoryContract` in
their `memory/vN.rs`; ordinary value records derive only `Persistent`.
`actor_memory!` declares the root's installation/conversion behavior separately.
Queries use the immutable `root::read` capability, updates use `root::with`.
Guards and codecs in endpoint attributes use Rust paths without quotes.
Generated native endpoint descriptors provide the Candid build input; keep
transport DTOs target-independent and build descriptors with the same features
as the Wasm revision. Do not add handwritten authoritative example interfaces.

Use the Rust `cdk-rsx-wasm` tool for final-artifact transformation and validation;
do not restore a separate handwritten Wasm parser. Compiler, startup or memory
profile changes must run the actual newly built artifacts through PocketIC,
including upgrades and rollback. SIMD choices require matched IC measurements.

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
