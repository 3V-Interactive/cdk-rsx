# Next Store architecture experiments

16 October 2026. The previous shared-layer optimization improved many workloads,
but its magnitude does not meet our goal. This round tests whether the remaining
cost is architectural. The current implementation stays frozen while isolated
prototypes compare alternative access and allocation models on the IC.

## Keep the product; reconsider the machinery

The requirements that matter are a concise application API, opaque module-owned
memory, transient services composed independently of the ownership tree, one
persistent actor root, and explicit typed upgrades composed from that root.
Collections must remain extensible and memory must be reclaimable. IC rollback
remains the atomicity mechanism. A fast result that merely leaks memory or drops
module lifetimes is an experimental lower bound, not a completed replacement.

The present format, handle sizes, resource descriptors, generic byte-access
interface, per-primitive revision publication, allocator organization and equal
physical treatment of retained and stable memory are replaceable. A common app
API does not require identical physical implementations. Generated persistent
layouts are an option; raw Rust object layouts, vtables and transient pointers
must not silently become an upgrade ABI.

The earlier comparisons with archived mo:fast results are directional. They mix
PocketIC versions, construction batching, access temperatures and sometimes
counter boundaries. We will first establish a matched baseline. That correction
does not remove the observed overhead inside RSX; it establishes its size.

## Parallel experiments

| Experiment | Hypothesis | Evidence needed |
|---|---|---|
| Matched mo:fast | Some of the reported gap comes from unlike IC and workload conditions. | Same PocketIC 16 binary, seeded keys, persistent state, setup separated from measured calls, cold operations and warm batches. |
| Direct collection heap | Dense authority plus owner-scoped payload pools can replace repeated byte-store bookkeeping. | Unchanged Map and sequence algorithms over both backends, allocation/reuse, IC instructions and footprint; explicit list of omitted graph/upgrade work. |
| Typed object access | Generated fixed fields and scoped private links can also remove the remaining codec and byte-operation overhead. | Cell and chunked sequence operations over an explicit ABI, stale public-handle rejection, reuse, cold and warm IC measurements; distinguish representation changes from backend-only changes. |
| Stable fetch | Separate header/payload reads cause avoidable source mapping; bounded combined reads can help. | Identical tree/layout, separate versus coalesced reads, retained control, stable query/update, scratch costs and verified results. |
| Resource operation scope | Repeated descriptor lookup and primitive revision publication cost more than the collection operation requires. | Same algorithms, one validated resource/publication per operation, live bounds and lifetime protection, cold and batched measurements. |
| Host lifetime | Keeping a Store open can avoid repeated fixed startup work and preserve useful metadata. | Endpoint and loop counters separately, rollback/query/upgrade/lease semantics, bounded cache memory. |
| Independent architecture review | A compiled retained object heap may be the right abstraction, with a distinct stable representation. | Concrete layout, ownership/reclamation, private collection access, contract/upgrade boundary and review of experimental shortcuts. |

Each implementation agent owns its directory beneath
[`research/experiments/next/`](../next). Production crates and the current
benchmark workloads are not changed by these experiments. Experimental variants
are evidence, not supported runtime options or backward-compatibility branches.

## Measurement and decision rules

Use the pinned Rust environment and the exact PocketIC binary from the current
benchmarks. Preserve source, build settings, Wasm hashes, raw observations and
verification results. State whether counters include host opening, scope setup,
allocation, reclamation and reply construction. Separate first-touch costs from
repeated operations within a message. Native request counts help explain a
mechanism but cannot substitute for IC measurements.

Prefer unchanged collection algorithms when comparing Store designs. Measure
more than Map where possible. Include mutation and reuse, not just read-only
or bump-allocation demonstrations. Record every omitted guarantee explicitly;
do not present a scalar lower bound as a finished composable Store.

The decision should identify an architectural direction capable of materially
larger improvements, explain the costs that remain, and give an ordered plan to
restore all required semantics. An experiment can disprove a proposed shortcut.
Do not ship several overlapping runtimes just because each wins one benchmark.

## Baseline

The current frozen source is identified by
[`final-manifest.json`](../../archive/artifacts/2026-10-16-store-implementation/final-manifest.json)
and [`final-source.tar.gz`](../../archive/artifacts/2026-10-16-store-implementation/final-source.tar.gz).
The [last complete report](../../archive/benchmarks/reports/bench-2026-10-16-164814.md) describes that baseline.
The [IC region probe](../../archive/artifacts/2026-10-16-store-implementation/region-probe/README.md)
is the starting evidence for access experiments; its measured tariffs must not
be generalized to every read or described as physical disk faults.

## Proposed replacement and implementation order

The leading direction is **typed persistent objects with private collection
allocation domains**. The application continues to use `Store`, opaque module
handles, generated memory fields and one root scope. Retained memory gets direct
field access; stable memory gets bounded fetches and scoped reuse. These physical
paths share contracts and ownership semantics without repeating the same byte
protocol on every field access. The
[independent architecture review](../next/architecture-review.md)
specifies the layout, validity and upgrade obligations.

1. **Define the compiled object ABI and access boundary.** Derive explicit field
   offsets, widths, enum representation and referenced layouts from frozen memory
   contracts. Include backend and private collection layouts in the saved
   contract. Public generational identities enter through checked object slots;
   private node/chunk links stay inside a trusted collection's allocation domain.
   A service facade carries a handle, not a long-lived mutable borrow of the
   whole Store. Independent services must keep working inside one shared scope.

2. **Implement the substrate with Cell and sequences first.** Use fixed control
   slots, reusable size-class slabs and exact size/alignment requests. Ordinary
   reads should not inspect allocator topology. The collection interface must
   not hardcode the current 96-byte header or buddy rounding. Start with scalar,
   inline and referenced payloads; then Queue/Deque, Ring and Log exercise the
   common field, chunk, growth and reuse operations. Keep indexed access and
   reclamation requirements when moving beyond lower-bound experiments.

3. **Provide a distinct stable access policy.** A bounded fetch should include
   needed framing and payload when they share the source page. Reuse validated
   bytes inside the operation where profitable. Measure cache size, copied
   surplus bytes, destination dirtying and repeated reads; neither a page cache
   nor a node cache wins universally. Mutations require precise cache coherence
   and cannot reuse stale authority after free or relocation.

4. **Reconnect the full rooted graph and generated module records.** Preserve
   automatic attachment, aliases, move-before-scope-end, detachment and bounded
   reclamation. Keep existing graph semantics initially; scalar costs do not
   justify adding a general collector. Generate fixed-field module access and
   composed V1-to-V2 conversions. Frozen contracts must also freeze the collection
   representation they describe, rather than importing a changing live ABI.

5. **Port trees while preserving measured locality.** Bring Map/Set, NodeStore,
   Blob and RTree onto the shared object/slab primitives. First keep algorithms
   stable to attribute changes. Preserve separation of searchable keys and large
   values. Measure tiny maps, many interleaved maps and large cold maps; a smaller
   warm loop is not a reason to regress their region footprint.

6. **Qualify the replacement and remove the old implementation.** Run actual
   PocketIC applications, nested modules, reference-bearing values, variable
   growth, retirement/reuse, wrong/stale handles, read-only access, alias reentry,
   retained/stable root conversion, late-trap rollback and multi-round upgrades.
   Re-run matched cold and warm workloads with clearly defined method, loop and
   runtime boundaries. Replace the prototype format outright; keep experimental
   source only as labeled evidence, not a compatibility path.

Host lifetime can be simplified during this work by keeping one actor Store and
lending it through the existing scope boundary. It needs one central lease used
by storage, async boundaries and lifecycle hooks. This is a supporting lifecycle
change, not the main performance plan. Revision publication is a validity rule;
batching its tiny writes is not a demonstrated large optimization.

## Experimental decision

The [dated benchmark report](../../archive/benchmarks/reports/bench-2026-10-16-171312.md) consolidates the
measured alternatives and links their complete evidence. The
[independent measurement review](../next/benchmark-review.md) audits
counts, provenance, counter boundaries and omitted semantics.

The evidence supports the typed-object direction, rather than another round of
small changes within the same byte protocol:

- A fresh matched mo:fast cohort changes the comparison: larger Map point
  workloads can already favor RSX in the measured method interval. Construction,
  small objects and sequence operations remain targets. These intervals exclude
  runtime work outside the method; they are not whole-call costs.
- Replacing the backend under unchanged Map/Deque algorithms improves construction
  and repeated reads, but barely changes the Map's backing-region footprint. The
  inherited allocator geometry also prevents the expected space benefit.
- Explicit typed scalar fields remove much more repeated access work, even when
  admitting the object on every operation. Single first accesses improve little.
  The prototype's root ownership, upgrade and service-composition integration is
  still missing; those semantics are the next implementation gate.
- Stable bounded fetches and scoped reuse need their own physical strategy.
  Copying entire pages can lose; avoiding a second header/payload fetch can help.
  [Full Store trials](../next/stable-fetch/store/README.md) confirm useful
  gains alongside regressions; raw fixture ratios cannot stand in for those
  integrated measurements. The experimental patch is not ready to adopt unchanged.
- Publication batching and active-resource proof caching inside the current
  representation are effectively neutral or slightly worse. Do not ship those
  experimental patches. Keeping the host Store open is a useful supporting
  lifecycle simplification, with much smaller normal-call effects.

The first delivery should therefore be the **complete rooted typed Cell/module
field and reusable sequence slice**, qualified before converting every structure.
This is an implementation plan supported by measured prototypes, not a claim
that the replacement already exists. Production remains the frozen qualified
format 6; experimental copies are labeled research only. Benchmark numbers stay
outside the whitepaper.
