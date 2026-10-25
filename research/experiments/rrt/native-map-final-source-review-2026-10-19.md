# Selected NativeMap and Takt source integration review

**No source blocker found.** This independent read-only review compares committed
main `1fa47d8d` with selected `87e836c4`, then verifies the working integration
above main `f776794d`. Main's committed runtime is unchanged between those main
references. The ten integration files match `87e836c4` exactly except the stated
comment edit, “This candidate” to “This collection.” No runtime edit, build or
test was performed by this review.

## Exact selected surface

The primitive is `b0cf7ebd` plus frozen adapter `e757e488`. Takt adoption is
`729c20e7` plus terminal-only trim `87e836c4`. Main already contains the separate
result-retention correction (`a7502038`) and unsafe Memory authority contract
(`7df56831`); neither should be reimported from the older candidate branch.

Six Collections files, four production and two tests:

```text
ver1/crates/cdk-rsx-collections/src/retained/map.rs
ver1/crates/cdk-rsx-collections/src/retained/map/indirect.rs
ver1/crates/cdk-rsx-collections/src/retained/mod.rs
ver1/crates/cdk-rsx-collections/src/retained/native_map.rs
ver1/crates/cdk-rsx-collections/tests/native_map.rs
ver1/crates/cdk-rsx-collections/tests/retained_indirect.rs
```

Four Takt files, three production and one test:

```text
rrt/crates/cdk-rsx-takt/src/engine.rs
rrt/crates/cdk-rsx-takt/src/memory/v1.rs
rrt/crates/cdk-rsx-takt/src/migration.rs
rrt/crates/cdk-rsx-takt/tests/engine.rs
```

The minimal net patch is `git diff 1fa47d8d 87e836c4 --` restricted to those ten
paths. Its unmodified Git output is 91,196 bytes, SHA-256
`7f3527fb54199bebc6b73aa834988e09719d9f104d92de4dbb8722b6145fd20e`.
This excludes experimental docs, fixtures, benchmarks, Store/platform changes,
descriptor caches, singleton replacement and the later terminal-status design.
Source restore limited to this list is also equivalent at the reviewed baseline;
do not restore the whole candidate SDK or Takt tree. Main's retention regression
test and Store/platform authority files were independently checked byte-identical
to `1fa47d8d`. Fixture/workspace additions are separate from this runtime patch.

## Lifetime, schema and recovery findings

- **Private values remain owned by the collection.** The index stores compact
  scalar addresses, but its resource is created/admitted using the complete
  indirect-map kind, schema and reference depth. The actual K/V slot graphs and
  private-slot geometry participate in the contract. Keys must be reference-free;
  values must have a nonzero slot within the compiled private bound. No address
  escapes as a public identity. New slots initialize padding; reads use the
  Retained unaligned-I/O contract. Main's exclusive unsafe Memory capability
  strengthens, rather than bypasses, the backing authority these loans require.
- **Publication retains exact aliases.** Assignment uses the common
  ReferenceChanges cancellation and positive-before-negative order. Removal
  unlinks the current index entry, releases that value's exact multiplicities and
  frees its private slot. Mutation errors use the host abort/IC rollback boundary;
  there is no local journal. A removed value can be lifted/moved within the same
  write scope. Native lowering occurs before lookup, so a custom lowerer cannot
  invalidate a cached private address.
- **A stale completion cannot insert a missing head.** New admissions use put;
  in-progress writes use current-entry replace. Node locations include the
  original map handle plus ID. Execution and dynamic node IDs are monotonic, so
  Takt does not reuse a removed logical key for a different head. Generic replace
  is not an incarnation fence for arbitrary application remove/reinsert of the
  same key. The added active-bound test reaches node ID 140 with only three live
  nodes, then checks bounded reclamation.
- **Recovery keeps the existing ownership boundary.** Running and
  DefinitionChanged both retain the same per-execution node-map attachment.
  Migration still preflights effects, bounds, typed payloads and branch topology
  before destination publication. It reads/lifts current domain heads instead
  of Cell handles, then constructs ordinary owning maps. Forget/expiry detach
  the independent execution owner and leave physical leases to their exact
  CallIdentity ledger. The trim only replaces an empty node pool at terminal
  completion; it does not cancel callbacks, discard uncertain work or scan a
  global node table. The separate
  [terminal ownership audit](takt-terminal-node-ownership-2026-10-19.md) explains
  why ordinary structured completion has no remaining local nodes, and records
  the pre-existing defensive terminal-migration validation difference.
- **Contracts change intentionally.** Map-to-Cell and NativeMap have different
  complete retained contracts even where their handle widths coincide. Public
  Candid equality does not imply saved-memory compatibility. A phase4 image must
  not be interpreted as the new representation through unchecked KEEP. The
  prototype adopts a fresh layout; no old-format compatibility path is added.
  Data/Error ValueSlot fallbacks, request Cells, branch-result Cells and full
  admitted payload bounds remain supported.

Existing native, primitive lifecycle, populated SDK and Takt IC qualification
remain separately scoped to their recorded source/artifact receipts. This source
review does not relabel those executions as a newly linked main artifact. The
SDK report retains its tiny six/ten-instruction increases; the ownership review
does not claim universal lookup or throughput improvement.

## Concise adopted-design documentation changes

Update the current prose in place once the runtime is adopted, without adding
another benchmark narrative:

1. In `ver1/design/kernel.md`, “Direct retained collection representations,” add
   NativeMap's domain-value adapter beside direct-slot Map. Explain compact
   key/address search, one resource owning index plus private wide slots, complete
   value-graph accounting, scoped lower/lift and checked current-entry replace.
   Mention the reference-free-key/private-slot bounds and ordinary fallback for
   large immutable fields.
2. Rewrite the current sentence saying Node and Execution identities remain
   Cells. Takt now stores those private heads in NativeMap while retaining Data/
   Error ValueSlots and separate request/branch-result Cells. Logical workflow
   IDs, graph ordering, recovery and physical handler leases are unchanged.
3. Replace “compact indexes ... remain an unimplemented follow-up” with the
   implemented private-slot design. Keep any rejected direct-wide-B-tree history
   as a short research link, not a competing production layout or fresh results
   table. Explain terminal-only empty-pool retirement and bounded owner cleanup.
4. In `ver1/design/automatic-locality.md`, “Native retained locality,” describe
   wide native value slots independently of compact search nodes; the resource
   graph aggregates their real owning references. Private slots have no separate
   exported generation/identity; the current index and capability prove liveness.
   Active pools reuse warm backing; terminal Takt completion retires an empty
   pool through normal ownership. This changes placement/accounting, not public
   workflow semantics, and implies no guaranteed IC region/throughput saving.

Link existing qualification records briefly from the qualification section.
Keep detailed ratios, residuals, rejected alternatives and future status-owned
node-map experiments in research. The new bounded experiment is not part of
this selected implementation.
