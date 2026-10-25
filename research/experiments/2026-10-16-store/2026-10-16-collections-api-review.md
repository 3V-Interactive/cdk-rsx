# Expanded collection API review

Status: collection source and correctness qualification reviews passed;
benchmark execution and numeric review in progress. Baseline: `9b9f8b0`.

This independent review covers the expanded public collection interface,
application-facing scoped access, ownership semantics, and the benchmark inventory.
It does not treat source inspection as execution or performance evidence.

## Review criteria

- Collection algorithms and views remain outside Store; independent collection
  crates retain the same public authoring interface.
- Fast `put`/`remove` operations do not decode discarded old values. Operations
  advertised as fused obtain their old value during the mutation descent.
- Ordered bounds and reverse traversal preserve ordering, including comparator-
  equivalent keys, empty ranges, leaf boundaries and exhausted iterators.
- Fallible Rust iterators stop after their first error or exhaustion. Their
  `size_hint` does not promise successful elements that an error can prevent.
- Query iterators preserve immutable admission; update iterators reject mutations
  of their collection. User read callbacks run outside short Store borrows.
  Mutation callbacks have explicit non-reentrancy restrictions.
- Clear preserves collection identity and aliases; disposal remains a distinct
  lifetime operation. Copied collections independently own their edges while
  copied child handles retain their shared identities.
- Bounded retain/clear work reports progress and can resume without rescanning
  the entire prefix. Construction and whole-collection helpers describe their
  synchronous work and temporary-memory costs.
- Every application-facing public operation appears in the benchmark inventory
  or has a specific, justified non-workload category. Unsupported operations and
  missing results must fail the run, not disappear from reports.
- Benchmarks use independent result checks, equivalent populated snapshots,
  multiple sizes, both placements, and explicit instruction/memory units.
  Snapshot memory is not described as peak allocation or allocation traffic.

## Storage-layer findings

No Store-layer defect has been observed during the initial review. Any later
finding will identify the violated invariant and distinguish a reproduced fault
from a source-level suspicion; collection workarounds must not hide a Store bug.

## Review findings resolved during implementation

- An initial scoped iterator implementation routed unbounded entry iteration
  through the exact-read bounded path, disabling the existing 4 KiB payload
  window. The scoped dispatch now selects the admitted/checked ordinary cursor
  for an unbounded end and the exact bounded cursor only for a finite end.
  This was a collection-layer regression caught in source review.
- Initial scoped bulk extension advanced caller-supplied iterators while holding
  the exclusive Store borrow. Scoped extension now advances input outside the
  borrow and performs short individual insert operations, allowing adapters to
  read another collection. Trusted raw bulk extension retains its uninterrupted
  writer contract with an explicit non-reentrancy warning.
- New scoped copy/transform builders initially inherited ambient allocation
  placement. Scoped builders now explicitly select source placement; raw builders
  continue to document current allocation placement. This is an API policy fix,
  not a Store allocator defect.
- The new raw `take_entry` operation was initially absent from the scoped view;
  the wrapper is now present so applications can obtain the stored key as well
  as the value.

## Final source review

No remaining collection implementation blocker was found. The read-only cursor
subreview independently checked forward/reverse bounds, leaf navigation,
key-only reads, query admission, update invalidation, iterator fusion and scoped
borrow release. Mutation review checked the no-op observer used by cheap
put/remove, single-descent old-value capture in swap/take, endpoint deletion,
located-leaf edit/replace and exact reference multiplicities. An absent-key
upsert deliberately uses a lookup followed by insertion; the API documents that
limitation rather than advertising a universally fused operation.

Bounded copy/transform advances by the final examined source key even when every
item is filtered out or transformed keys differ. Source and target aliases are
rejected before writes; Set bounded algebra also rejects using its other source
as target. Each page seeks once, streams source entries, and keeps one source
continuation key. It does not restart at the beginning. Retain stages its pure
decisions before deletion, so predicate rejection leaves the collection
unchanged. Clear descends directly to the first entry and neither decodes values
nor materializes a key page.

New binary scoped methods were checked against a concern about mixing two native
Stores. The compile-negative nested two-Actor Set union probe was rejected in
the actual static-contract run. The invariant execution lifetimes carried by
`Update` and the higher-ranked Actor callback prevent mixing these capabilities;
no speculative Store runtime check was added. Trusted raw-handle rebinding
remains the existing infrastructure boundary.

Whole Set union/intersection keep the left source's stored representative when
keys compare equal. Bounded union is two explicit copy passes; the later pass
wins, as for ordinary insertion. The guide now explains the ordering needed to
match whole-union representative semantics. This distinction can matter when
encoded key fields or retained handles do not participate in key ordering.

The frozen qualification evidence confirms passing mutation, navigation, bulk
and scoped suites, including both placements, reopening, comparator-equivalent
keys, reference-bearing keys/values, rejected edits, 4 KiB values, aliases and
continuations.

## Benchmark coverage gate

The review also authored the narrow [API inventory](../../../bench/api-coverage.json)
and [coverage checker](../../../bench/tools/check-api-coverage.py). Those tools receive
a separate independent review, so their authorship is not presented as an
independent tool audit.

The gate derives scoped public functions and explicit Iterator overrides from
source, including macro-generated forward/reverse cursor methods. Unknown
public declarations or new traits require inventory review. Every selected
cohort must cover its methods and its separately frozen workload catalog; a
coherently omitted hit/miss or iterator variant cannot pass merely by retaining
the method in another case. The default suite requires all nine structures,
both placements, three sizes and three trials. Partial/custom configurations
require an explicit label. Constructors, lifecycle authoring, value helpers and
standard adapter coverage have precise classifications rather than an
unqualified claim to time every public symbol.

Synthetic gate checks accepted a complete selected Map catalog and rejected a
coherently removed workload, missing/duplicate trials, an invented method label,
a missing requested cohort, empty measured steps, an inconsistent instruction
sum, an implicitly partial run and an unclassified new public trait. These are
tool test fixtures, not performance measurements. Independent review also
checked qualified/modifier-bearing Rust methods, recursive source discovery and
the explicit constructor witnesses.

## Evidence and disposition

Independent read-only audit of the [correctness qualification](../../archive/artifacts/2026-10-16-collection-api-expansion/qualification/qualification.md)
found no mismatch: all 292 source inputs match the live files and archive; both
281-input build guards match; all 51 artifact records, covering 13 fresh Wasms,
hash correctly. Native logs show 924 overlapping executions with zero failures,
86 invalid/five valid static controls and three invalid/one valid Wasm controls.
The actual PocketIC reports match the executed artifacts and confirm all 13
passed. Exact runner/server, evidence and artifact hashes match final provenance.
The dependency metadata preserves the Store/SDK/independent-collection boundary.

This does not count the still-running API benchmark canisters as qualified or
claim performance improvement. Their separately frozen execution and numeric
report review remain pending; the note will be reconciled before completion.
