# Kernel implementation audit — 2026-10-15

This is the preserved pre-change audit. Subsequent implementation and evidence
are tracked in [scalability and build-time contracts](scalability-and-build-contracts.md)
and the [current verification record](../docs/verification.md).

This review compared the then-current Draft 9 with the source, tests and saved IC
qualification artifacts at the time of the audit. The linked [whitepaper](../design/kernel.md)
now describes the successor implementation. Four independent reviewers examined
storage, upgrades, collections/codecs and the IC profile. No implementation was
changed. A temporary native probe lives under `tmp/kernel-audit/`.

The implemented V1 mostly matches the paper's explicitly qualified guarantees.
The review found no new storage-corruption or transaction-rollback defect.
That is a scoped review result, not a proof. The convenient nested-module
experience and application-scale performance still have material gaps. Several
are already disclosed in the paper; disclosure does not complete the original
port objective.

## Highest-priority gaps

### 1. Ordinary upgrades cannot easily introduce new resources

`UpgradeContext` exposes `rebuild_map`, `upgrade_module` and `discard`; its
mutable store is private. There is no creation declaration for a new Map, Cell,
Blob or child ModuleRef. Thus adding a new empty collection or a third child
module during V2 conversion requires the low-level Migration API. Both atomic
and resumable typed plans have this restriction. The Stage A acceptance plan
explicitly includes adding another child while preserving existing children.

The context also has no general read/conversion capability for changing an
ordinary Cell, Queue, HistoryRing, Blob or RTree representation. Runtime
collections are pluggable, but convenient upgrade declarations primarily cover
Map and ModuleRef. Shop adopts its existing Stock cells and Blob handles rather
than exercising those conversions.

Evidence: [UpgradeContext](../crates/cdk-rsx-store/src/module/upgrade.rs),
[tracked low-level constructor](../crates/cdk-rsx-store/src/module/migration.rs),
[Stage A](../design/needed.md#stage-a-roots-codecs-and-small-modules).

A useful next extension is replayable creation/conversion declarations: run a
constructor once, save its identity, track it for abort cleanup, validate target
reachability, and reuse it after reopening. This should preserve the context's
protection against accidentally mutating source state.

### 2. Map-contained module upgrades still require custom orchestration

Fixed children can compose through `upgrade_module`. A converter processing
`Map<Id, ModuleRef<ChildV1>>` cannot declare child conversions or allocate their
replacement graphs from its per-entry mapper. The helper has at most 128 static
declarations. Data-dependent children, aliases and changed keys require custom
low-level Migration work.

Static aliases can reuse the first returned replacement handle. Automatic
old-to-new identity mapping for dynamically discovered shared children is not
implemented. A bounded persistent work queue and mapping are candidate additions;
a general Rust continuation executor is unnecessary.

Evidence: [paper §11.3](../design/kernel.md#113-typed-declarations-replay-and-root-lifecycle)
and [UpgradeContext](../crates/cdk-rsx-store/src/module/upgrade.rs).

### 3. Every message repeats startup work that grows with metadata

The [host](../crates/cdk-rsx/src/wasm.rs) calls `Kernel::open` for each
state-accessing entrypoint. [Opening](../crates/cdk-rsx-store/src/storage.rs) validates
all allocated descriptor pages and walks the entire retirement queue to rebuild
transient indexes. `Module::open` additionally discovers its catalog by scanning
resource slots until a match. Catalog construction happens after its initializer,
so an initializer that creates many resources can leave that catalog late in the
directory.

A native CountingMemory probe creates and retires empty resources, commits in
64-resource batches, then measures only `Kernel::open`:

| Pending retired resources | Backing read calls | Requested read bytes |
| ---: | ---: | ---: |
| 0 | 13 | 112 |
| 1,024 | 2,237 | 206,944 |
| 8,192 | 17,805 | 1,654,768 |

These are single-backing VecMemory operation counts, not IC timing, page faults,
stable-memory calls or peak allocation. A hybrid open also checks its stable
anchor. The result establishes backlog-dependent work before a tiny lookup or
bounded reclaim turn begins. The fixed descriptor maximum supplies a global
bound; it does not make startup independent of application state.

Persisted directly indexed catalog/retirement heads, lazy validation, or a
carefully qualified host cache could remove repeated scans. The correct choice
needs measurement and an authority/invalidation argument.

### 4. Valid large nested graphs can be rejected on attachment

When the source parent already has an incoming reference, adding a previously
absent child edge traverses the child's reachable graph to reject cycles. The
scan fails with BudgetExceeded after 1,024 resources or 4,096 retention-trie
nodes. Consequently attaching an already populated module to a live parent map
can fail despite being acyclic. Fresh detached root publication avoids this
scan, and adding fresh leaves is cheap; the restriction is not a total graph-size
limit.

Evidence: `check_cycle` and `retain_resource` in
[storage.rs](../crates/cdk-rsx-store/src/storage.rs),
[documented bounds](../docs/storage-format.md).

Raising the constants alone does not establish predictable attachment cost.
Ownership/subtree proofs or a bounded prepared-attachment operation are possible
directions. This deserves a representative nested-module workload.

## Other important incompleteness

- **Lifetime ergonomics:** removing a stored handle releases its pin; retiring a
  parent does not automatically retire independently allocated descendants.
  Applications must enumerate and retire discarded resources. The primitive is
  tested, but generic module disposal or an equivalent owning-scope helper is
  missing. No general GC is required to improve this.
- **Actual application schema deployment:** shop creates its current V2 schema;
  `post_upgrade` reopens that schema and does not invoke its conversion APIs.
  Application PocketIC upgrades change the binary while retaining the same
  schema. The separate IC fixture proves schema conversion, but a real shop
  V1 installation followed by V2 conversion/continuation/cleanup is still missing.
  See [shop lifecycle](../canisters/shop/src/lib.rs) and
  [application evidence](../docs/verification.md#application-canister-evidence).
- **Resource scale:** the directory has 65,536 simultaneous descriptors, including
  retired objects. This limits independently allocated Cells, ModuleRefs, maps
  and blobs, not ordinary inline map entries. Large nested applications may hit
  this before reaching the physical memory limit.
- **Performance evidence:** current IC samples use a small u64 map and one
  execution per workload; they exclude reply/post-return charges. Large-state
  startup, migration, retirement, fragmentation and realistic nested records
  remain unqualified. Earlier native/locality matrices are historical snapshots.
- **Capacity evidence:** sparse retained markers above 4 GiB qualify address
  width, not a populated multi-GiB graph or stable payloads above 4 GiB. The
  transient allocator has a fixed 14 MiB region and linear free-list searches;
  combined journal/decoder/runtime pressure needs workload testing.
- **Explicit collection/schema bounds:** Map codecs allow at most 512 encoded
  key bytes and 4,096 encoded value bytes; larger payloads use handles. Directly
  recursive typed schemas need a custom nonrecursive node/handle layout. History
  random lookup walks chunks, and RTree deletion lacks full condensing.
- **Broader port machinery:** the buddy allocator is not yet the Rechain log/page
  abstraction with logical positions and partial-page prefix reclamation required
  by P10. There are also no supplied Principal, arbitrary-precision integer or
  bounded generic vector codecs. These can be additional collection/codec modules;
  they are not reasons to replace the kernel architecture. See the
  [port requirements](../design/needed.md).

## What the review found implemented well

One namespace over retained/stable placement, handles in either direction,
owner/incarnation validation, automatic allocation groups, shared rollback,
sticky mutation failure, explicit bounded reclamation, build-time structural
codecs, static composed module conversion, atomic/resumable cutover and abort
cleanup all have implementation and focused tests. Map search separates keys
from value payloads. The independent RTree demonstrates collection pluggability.

Normal migration activation does not walk the entire target graph: its detached
catalog takes the zero-inbound attachment fast path. Reclamation work units are
bounded internally; the separate startup scan is the larger integration issue.

## Verification and scope

- Reran workspace all-target tests: **245 passed**.
- Reran documentation tests: **10 passed**, one ignored derive fixture.
- Independent IC reviewer reran **11 transformer tests**, all passing, and checked
  all **11 recorded Wasm artifact hashes** against saved application/qualification
  reports. PocketIC itself was not rerun for this audit.
- Focused reviewer test reruns overlap the workspace totals and are not additional
  coverage counts.

Stable payloads depend on retained descriptors; the complete hybrid graph needs
keep-memory upgrades. This is the chosen design, not a newly discovered bug.
Async execution and physical callback draining remain host integration obligations,
as requested; this audit does not propose implementing another executor.

Minor documentation drift remains: the repository `kernel.md` link calls the
current paper Draft 3 although its target is Draft 9; `docs/storage-format.md`
still refers to a complete scope-forest protocol from an earlier draft.

## Follow-up implementation

The [resolution record](scalability-and-build-contracts.md#audit-resolution)
maps these findings to the implemented changes and remaining qualification
limits. This audit and its original measurements are preserved as the pre-change
evidence; they are not statements about the current startup or upgrade paths.
