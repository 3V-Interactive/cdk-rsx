# Independent collection crates

Research and implementation record, 16 October 2026.

The Store and its standard collections now have a one-way crate dependency.
`cdk-rsx-collections` depends on `cdk-rsx-store`; the memory engine and SDK do not
depend on standard collection implementations. This extraction keeps one
implementation of each mechanism and removes the former Store collection paths
instead of preserving compatibility reexports.

## Responsibilities

| Component | Owns |
| --- | --- |
| `cdk-rsx-store` | Retained/stable routing, allocation, identities, reference accounting, codecs, typed object storage, root/module lifecycles, scoped capabilities and generic upgrade progress |
| `cdk-rsx-collections` | Standard handles, layouts, algorithms, scoped views, cursors and collection-specific upgrade helpers |
| Independent collection crate | Its chosen representation, schema and reference visitors, typed operations/views, and optional conversion adapter |
| Application module | Private versioned state, public domain operations and conversion semantics |
| SDK | IC endpoint/runtime integration and generated root installation hooks |

Store's `object::Object<T>` is the shared record primitive used by module roots.
Collections' `Cell<T>` is a transparent facade over that engine. It does not
create a second allocator or object format. Keeping the record primitive in Store
avoids a circular dependency and leaves compiled field access available when an
application uses no standard collections.

Generic upgrade state uses a private compressed binary radix index keyed by the
full resource identity, with strictly increasing branch positions. It belongs to
the upgrade engine resource and stores nonretaining bookkeeping targets. Its purpose is
source-to-target identity lookup during conversion, not an application Map API.
Collection traversal is supplied through the public `CollectionConversion`
adapter. Standard helpers are extension methods from
`cdk_rsx_collections::UpgradeCollections`; the engine retains bounded work,
continuations, creation/abort, placement, alias preservation and root activation.

## Scoped extension interface

A persistent handle describes its bounded representation and references through
`Codec`. `MemoryField` selects its scoped projection. That private view contains
`CollectionAccess<Handle, A>` and exposes meaningful operations such as `get` or
`push`. The same capability is available to standard and independent structures:

- `read` and `write` lend the current reader/writer for one operation.
- `bind` projects another handle within the same scope.
- `immutable_scope` supplies an unforgeable query-only admission proof.

The sealed access type carries query/update authority and the scope lifetime.
Borrowed readers and writers cannot escape their operation. Typed views and
cursors can span multiple operations within the enclosing root scope, but cannot
escape that scope or cross `await`.
Application modules continue to use generated field access, for example
`self.memory.entries()?.put(key, value)`, without root forwarding or Store
arguments in ordinary methods.

These interfaces are for trusted code compiled into the canister. Rust module
privacy is useful application encapsulation, not isolation from code deliberately
implementing raw storage infrastructure. Authors must maintain correct schemas,
resource ownership and reference multiplicities, bounded allocations/decoding,
mutation revision rules and cleanup. Unsafe private-link operations additionally
require valid live allocations and no stale address reuse. Exposing a scoped
capability does not waive those obligations or make arbitrary user bytes safe.
There is no runtime plugin registry, dynamic schema discovery or module hot swap.

The [independent example](../../../ver1/examples/custom-collections/README.md) depends
only on Store. It supplies a linked Stack, typed scoped view and conversion
adapter to exercise the author interface outside the standard collection crate.
Its simple algorithm is an extension example, not a claim that linked stacks are
the best representation for every workload.

## Performance reasoning and required evidence

The dependency boundary introduces no persistent forwarding object, per-operation
registry lookup, numeric collection slot or extra transaction. Generic access
and collection operations remain available for monomorphization; thin capability
and Cell wrappers can be inlined. The allocator, pool geometry, query proofs,
read windows and selected-field machinery remain shared by all structures.

The private upgrade alias index is a changed implementation, unlike the moved
collection algorithms. Each distinct source identity needs a 96-byte leaf and,
after the first, one 96-byte branch. With the current checked allocator each node
occupies a 256-byte allocation, so index-node storage approaches 512 bytes per
converted identity, excluding engine headers and continuation frames. This is a
layout-derived estimate, not a measured peak for a real upgrade. Its allocations
retire with the engine; they still contribute to temporary source-plus-target
capacity during conversion. Ordinary collection benchmarks do not establish
upgrade peak-memory or instruction parity with the former Map-based index.

These source properties do not establish zero instruction cost. Moving code
between crates can change inlining, code layout, generated Wasm and IC region
access. Upgrade adapters may also change engine work even if ordinary collection
algorithms remain equal. Qualification therefore compares actual final artifacts,
not only native execution or source similarity. Construction, populated-map point
lookup/insertion, scan/seek, sequence operations and other current structures
must retain useful correctness and performance coverage. Counters and source
provenance distinguish repeated body work from complete IC message cost.

## Qualification status

Implementation and consumer migration are complete. Fresh execution passed:

| Check | Result |
| --- | --- |
| Native configurations | 856 overlapping test executions: 565 workspace, four Shop V1, 131 Store without default features, 156 Collections without default features |
| Static authoring contracts | 81 invalid programs rejected; five valid controls passed |
| Wasm64 authoring contracts | Three invalid programs rejected; one valid control passed |
| Independent collection | Store-only Stack, scoped views, ownership/reference handling and nested resumable conversion passed |
| Actual IC artifacts | All 13 freshly built application, async and low-level Wasms passed PocketIC |
| Upgrade/runtime cases | Root conversion across three IC execution rounds, queued calls, late failure, both-arena image rollback, mixed objects/pools, backlog and sparse addresses above 4 GiB passed |

The [qualification record](../../archive/artifacts/2026-10-16-collection-crate-split/qualification/qualification.md)
records 274 frozen qualification inputs, 263 before/after build guards and 51
artifact hashes. [Independent source and execution review](2026-10-16-collection-crate-split-review.md)
passed. [Matched measurements](../../archive/benchmarks/reports/bench-2026-10-16-201108.md) executed all 22 newly
built candidate Wasms and found no instruction increase in the measured RSX
comparison groups; recorded memory snapshots match. The 1,518 fresh measured
calls include unchanged comparison controls and fresh gate baselines, not only
new RSX calls. Other baselines are reused with exact source/artifact identity.
Six additional lifecycle checks passed. The report preserves cohort boundaries,
full tables and the existing mo:fast and small-queue performance gaps.

This qualifies preservation of the measured ordinary workloads across the crate
boundary. It does not establish upgrade alias-index cost parity or guarantee the
performance of a new collection algorithm, value profile or compiler setup.

The [previous report](../../archive/benchmarks/reports/bench-2026-10-16-193017.md) and its
[qualification record](../../archive/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/qualification.md)
remain evidence for their exact monolithic source snapshot. The new qualification
and benchmark records separately identify the extracted implementation.
