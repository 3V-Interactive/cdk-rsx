# Private Map access: independent source review

Source review **passes** for the private-access candidate. This review covers
the actual Store helper/alignment contract, Map core/slots/navigation, Sequence
helper delegation, migration forwarding and scoped cursor access. Subsequent
[final qualification](../../archive/artifacts/2026-10-16-compact-private-access/qualification/qualification.md)
passed native, build-time and actual PocketIC checks; its
[provenance receipt](../../archive/artifacts/2026-10-16-compact-private-access/qualification/execution-provenance.json)
binds the executed artifacts to the frozen source. The completed
[benchmark matrix](../../archive/benchmarks/reports/bench-2026-10-16-234007.md) and
[comparison](../../archive/benchmarks/reports/bench-2026-10-16-234007-comparison.md) record performance gains,
regressions and memory tradeoffs separately from this source-safety proof. The
test counts below describe the earlier source-review discovery run.

The implementation reuses the existing collection-author boundary. Map admits
its resource's store identity, serial, owner, kind and schema before traversal.
The descriptor root remains an ordinary allocation identity. Private links remain
16 bytes, using two aligned offset bits for compact leaf, full leaf or branch
extent. Store's allocation alignment is explicit and its geometry is checked
by const assertions. There is no additional capability table or legacy decoder.

The following invariants were checked against every relevant call site:

- Allocator calls, payload-address calculation and published root metadata strip
  node tags. Tags survive only in private structural links. A root split gives
  the old root the same shape as its split sibling before publishing it as a
  child; collapse publishes the child's untagged allocation identity.
- Each tag selects the exact initialized allocation length computed by the
  codec profile. Compact roots do not receive branch-sized reads. Stored
  descendant links reject the otherwise transient, untagged root representation.
- Slab capacity occupies previously unused header bytes 28–31 and records the
  requested initialized length, never unused buddy space. Generic and fixed-slot
  writers preserve it. Payload windows and reference-ledger reads originate in
  current leaf records and remain inside their source slabs.
- Promotion, splitting and rebalancing gather or copy source payloads before
  rewriting or freeing them. Allocation/free and resource revision publication
  retain their Store boundaries. Reference retention/release remains unchanged;
  deferred disposal cannot retire a source halfway through a copy operation.
- Forward and reverse cursor entry points check current resource authority and
  revision before using saved links or cached bytes. Reused admission occurs
  only during an uninterrupted operation or through the captured immutable
  query capability. No backing borrow survives mutation or allocation.
- Migration adapters forward the private APIs; `BirthWrite` still rejects writes
  to pre-existing resources. IC rollback remains the mutation failure boundary.

The [Store test log](../../archive/artifacts/2026-10-16-compact-private-access/store-tests.log)
contains **159 passing tests**, and the
[Collections log](../../archive/artifacts/2026-10-16-compact-private-access/collections-tests.log)
contains **304**, with no failures or ignored tests. The new tracing test checks
actual allocation extents and the absence of descendant/slab allocation-header
accesses for compact roots, full leaves and a multi-level tree. The new lifetime
test exercises root collapse, re-expansion, reuse, reopen and stale forward/reverse
cursors in both storage placements. Existing variable-size, reference-bearing,
owner/store/schema, cursor-window and mutation-model tests also pass.

The separately repeated
[seven helper tests](../../archive/artifacts/2026-10-16-compact-private-access/store-private-access.log)
are included in those Store tests. They cover nested direct/copying lends,
decoder-error recovery and fresh bytes after writes. The
[doctest log](../../archive/artifacts/2026-10-16-compact-private-access/store-doc.log) records one
ordinary test and seventeen compile-fail tests, including rejection of a borrowed
slice escaping `read_private_block_with`.

This proof assumes the documented Store and codec author contracts. The shipped
backends still check physical address bounds: native memory uses checked slices,
and retained Wasm checks its range before constructing a slice. Private access
does not create an unchecked host-pointer path. A broader, pre-existing API
question is whether custom `StoreRead`/`StoreWrite` implementations should declare
their semantic obligations through unsafe traits; Sequence already depends on
those obligations. That is a separate author-interface review, not a reason to
restore per-node allocator checks in this candidate.
