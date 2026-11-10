# Working on the SDK

This is an unreleased prototype. Do not preserve legacy APIs, old storage
formats, obsolete runtime copies or compatibility adapters.
Replace superseded code, examples and tests together. Do not add migrations
for our own abandoned prototype formats.

SDK implementation changes belong in this directory within the harness repository.
Follow the parent [instructions](../AGENTS.md). Neighboring repositories are read-only
unless the user explicitly authorizes edits. Preserve unrelated user changes.
Use at most five active subagents, including nested delegations.

Keep SDK build/client tools and crate-local tests here. Package documentation
belongs in each crate; shared SDK guidance and its entry point live in root `docs/`. SDK and
harness changes share one Git commit. Documentation links to SDK source and
guides must resolve within the unified checkout. Application-specific deployment
and workload tools belong to their application directories.

## Read the relevant guide

Start with [docs/README.md](../docs/README.md). Before authoring memory or changing
upgrades, read [conventions](ver1/crates/cdk-rsx-store/docs/authoring.md) and
[upgrades](ver1/crates/cdk-rsx-store/docs/upgrades.md). For runtime changes read the
[kernel](ver1/crates/cdk-rsx-store/docs/architecture.md), [engines](../docs/engines.md), and
[runtime memory](../docs/runtime-memory.md). Check [status](../docs/status.md) for
limitations. Current Rust source is authoritative when a guide conflicts with it.

For changes to method entry, protocol handling, Store access or their heap-page
footprint, read and update [the maintained call trace](../docs/initpath.md). Keep its
measured revision and source attribution explicit; refresh the trace when the
path changes instead of carrying forward old costs as new measurements.
That guide keeps one pinned working baseline; retain detailed run history
under root `research/`, separately from living API guidance.

Keep current package documentation beside its crate and shared guidance in
root `docs/`, with one owner per topic and links rather than repeated explanations. Update the kernel when the design changes. Keep run
numbers, hashes and historical qualification in dated evidence, not living guides.
Preserve experiment write-ups, including failures, and keep historical evidence
and its source identities unchanged.
Archived source snapshots are not implementation suggestions. Run the checks
in the documentation index after moves. Do not introduce redirect stubs for old
paths merely to preserve an earlier prototype organization.

## Architecture and application boundaries

- Store owns one actor-rooted module tree. Nyxus and Hylix are engines selected
  per Memory declaration and complete Data record. Modules may compose several
  private memories, with different engines, beneath any parent.
- Data and MemoryKey remain owner-private; parents hold opaque child slots or
  child maps and call public services. Transient service sharing is separate
  from persistent ownership. Bind once and reuse one scope for synchronous calls.
- Keep roots declarative: attachments, construction/conversion and startup wiring.
  Domain behavior and dynamic child management belong in owning modules.
- No view, memory loan or guard crosses await. Transient handles do not keep
  detached persistent memory alive. Keep create/move/attach in one write scope.
- Each converter reads only its own memory and delegates children to their owners.
  Never read ancestors, siblings or another service to decide a conversion.
- Migrations complete in one synchronous canister upgrade; DTS may span many
  rounds within that operation. Do not add application continuation messages,
  background migration jobs or migration-denial flags. Design and qualify the
  complete upgrade against its actual deployment budget, including startup,
  conversion, index construction, validation and retirement.
- The IC owns rollback. Do not add undo journals/savepoints/local transactions.
  Persistent mutation errors trap. Native rollback simulation belongs in tests;
  validate normal business rejection before mutation.
- Nyxus uses native retained containers. Do not restore encoded collections on
  retained memory. Hylix uses stable records/collections and retained kernel
  anchors; a heap-independent stable root is not required.
- Collections depend on engine interfaces; Store must not depend on Collections.
  Independent native structures use the explicit Nyxus allocator and complete
  physical/interpretation contracts. Avoid per-entry Store objects.
- Private composable memory, safe ownership and explicit upgrades are product
  requirements. Internal widths, layouts, allocation and cache policy are hypotheses.

## Lean implementation and safety

Prefer compact metadata and direct access. Move source-known validation to Rust
compile-time contracts, derives, const evaluation or generation. Verify that static
checks execute. Keep necessary checks for external input, installed versions,
bounds, live generations, ownership and changing borrow relationships.
Remove redundant runtime checks by proving the invariant. Never rescan unrelated
resources or rebuild metadata on normal calls.

For persistence-compatible SDK/compiler changes use the
[build-time qualification tool](../docs/compatibility.md). Do not hand-edit a root
digest waiver or alias application declarations/physical facts. A shared
identity asserts unchanged read/write invariants for every supported writer;
passing tests alone is not proof of semantic equivalence. Preserve exact tested
artifacts, reviewed scopes and qualification provenance.

Hylix buffering must earn its computation, copy and page costs. Stable bytes are
authoritative: only clean cache bytes survive committed frames. Owner retirement
and module publication precede final flush; wrappers forward frame hooks. Queries
discard without flushing; teardown drops transient backing before KEEP.

The SDK supports wasm64 (default), explicit wasm32 and native tests/tools.
Keep IC ABI/geometry at the platform
boundary. Root-generated lifecycle owns startup, admission, conversion, shutdown
and restore; ordinary apps should not expose allocator or hook plumbing.
Public/peer protocols use bounded Wire or explicit scoped Tripwire endpoints.
Read [Tripwire](ver1/crates/cdk-rsx-tripwire/docs/guide.md) before changing lazy request access; preserve
fixed-area-only admission and compile-time source lifetimes. Candid belongs only at fixed external IC
protocol boundaries requiring it. Preserve exact saved retry bytes and effect
identities; do not add a fallback decoder for old prototype queues.
Keep upstream licenses, provenance and package-specific removed-API checks.

## Behavior and performance

Preserve application behavior, recovery, ordering, timeouts and retries when
changing shared machinery. Do not drop work or relax limits to win. Keep exact
saved retry bytes and identities deterministic.

Use focused tests/probes to diagnose, then matched complete application
instructions, latency, work and memory to select changes. Instruction reductions
have priority; report latency, capacity and ordinary-map regressions explicitly. A microbenchmark
neither qualifies nor automatically rejects a real-workload gain. Protect Nyxus
when changing shared machinery. Qualification belongs to exact source/artifacts;
reuse unchanged controls by hash rather than rebuilding them for reports.

Optimize Minima across every collection family. Keep matched before/after
measurements per function, including instruction and page costs, rather than
using one collection or an aggregate as evidence for the others. Measure new
bulk APIs against equivalent logical work, including preparation and sorting;
record regressions and unmeasured paths explicitly.

Keep an IC source research reviewer involved during runtime/performance changes.
Distinguish measured PocketIC builds from current replica source, 64-KiB growth
pages, 4-KiB logical accounting and metered access regions. Record findings in
dated evidence. Follow [measurement](../docs/benchmarks.md) and [profiling](../docs/profiling.md).

## Build and experiment discipline

Use the pinned compiler/environment and canonical builder from
[building](../docs/building.md). Follow [testing](../docs/testing.md): locked offline
metadata with dependencies, checksum/content freshness, one build owner per
target, fresh target-independent Wire descriptors and exact source receipts.
Do not use mtime-only Cargo reuse across worktrees. Do not restore removed build
modes or handwritten Wasm parsers. Actual startup/representation changes need
actual matching-target install/upgrade/rollback checks; docs-only edits need link/fact checks.

Keep iteration fast. Reuse qualified controls and correctly leased warm caches;
don't repeat full gates after every small edit or repackage the same evidence.
Sparse experiment worktrees must include all workspace members/configuration
and builder helpers. Verify full metadata before freezing. Keep evidence outside
disposable worktrees. Before removing a worktree preserve unique notes, changes and commits;
never delete live instances, locks, caches or another agent's files.
