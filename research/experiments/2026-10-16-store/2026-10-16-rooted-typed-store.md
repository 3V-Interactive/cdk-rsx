# Rooted typed Store: production implementation

16 October 2026. This replaces the corresponding production paths with format 7;
it does not add an alternative Store or retain format-6 readers. The earlier
[experiments](2026-10-16-next-store-experiments.md) motivated this work, but their
lower-bound ratios are not results for this integrated implementation.

## Decision

Move deterministic representation and field selection into generated layouts,
and stop re-entering the exported allocation protocol for every private sequence
node. Preserve the useful application contract: one root, opaque independently
owned module memories, injected transient services, short scoped access and
explicit composed upgrades. Keep one graph/lifetime engine and IC rollback.

This slice deliberately includes the complete indexed sequence engine, mixed
backings and existing ownership machinery. The endpoint-only experimental queue
was not substituted for the complete Deque. The existing reusable allocator
remains; private slabs are a possible next step, not a delivered feature.

## Implemented changes

| Layer | Change | Boundary retained |
| --- | --- | --- |
| Derive and codecs | Explicit object size/alignment, offsets, tagged unions and recursive representation identity | Deterministic bytes, build-time checks, no native Rust ABI |
| Cell/module records | Fixed objects stored through their object codec | Variable growth, opaque identity, exact reference multiplicity |
| Generated memory view | Selected-range getters and `set_field` methods | Owner visibility, immutable query capability, short exclusive writes |
| Store access | Scope-local admission of object identity and current extent | Invalidation on relocation, retirement and reuse; no cached pointers |
| Collection infrastructure | Unsafe private byte-range operations after resource admission | Trusted collection proofs, backing bounds, checked exported handles |
| Sequence engine | Compact private links and fixed slots without length framing | Radix indexing, cursors, general values, Ring/Log semantics and reuse |
| Root/migration contract | Compare actual object ABI recursively | Exact compiled source/target upgrade, no runtime plugin discovery |

The wire codec remains an active representation for Map values and variable
records. It is not a compatibility reader. `OBJECT_CONTRACT` distinguishes
physical object layouts; collection handles include the child representation
they actually store.

A derived record is fixed only if all fields have fixed object layouts. Bounded
text/bytes with capacity at most 256 bytes reserve inline payload; larger values
remain variable. An oversized variable member therefore keeps the whole record
on its canonical encoding. Fixed prefixes with dynamic tails are not implemented.
A reference-free fixed setter writes its exact field and the resource revision;
reference-bearing setters use whole-record edge accounting. Callers can still
choose whole-record `get`/`edit` when needed.

Sequences use a 64-byte header, 256-byte radix nodes and eight-byte internal links.
Their 32-value chunk has 16 bytes of links plus its slots. A `u64` chunk's payload
is 272 bytes instead of 544. Fixed object values of at most 64 bytes use exact
slots; other values retain bounded inline/external encoding. Current allocations
still pay the common buddy block header and size-class rounding.

## Developer experience

The memory-folder convention and root wiring are unchanged. An owner can now use:

```rust,ignore
impl<A: Access> SettingsView<'_, A> {
    pub fn name(&self) -> Result<BoundedString<64>> {
        self.memory.name()
    }
}
impl<A: MutAccess> SettingsView<'_, A> {
    pub fn rename(&self, name: BoundedString<64>) -> Result<()> {
        self.memory.set_name(name)
    }
}
```

There are no storage slots, transaction calls, raw offsets or parent forwarding
closures in these methods. The root still only attaches memories and wires
services. The [module-field benchmark](../../archive/docs/bench/module-fields/README.md) exercises
two injected services sharing the same opaque module memory through this normal
application path, including current collection-handle lookup on each operation.

## Qualification and evidence

The [artifact directory](../../archive/artifacts/2026-10-16-typed-rooted-production/README.md)
contains the frozen before inputs, implementation source/artifact manifests,
actual PocketIC results and the [qualification record](../../archive/artifacts/2026-10-16-typed-rooted-production/qualification.md).
The [independent design review](2026-10-16-typed-slice-design-review.md) covers
private-link safety, admission invalidation and representation contracts.
The [consolidated results](../../archive/benchmarks/reports/bench-2026-10-16-173800.md) report complete rooted
measurements, the fresh mo:fast comparison and all material regressions. Native,
compile-time, final application and low-level IC qualification passed, including
generated field rollback and composed root conversion. The independently checked
artifact manifests identify the exact source and binaries.

Native field tests instrument retained and copying backends with an unrelated
8-KiB neighboring array. Both selected scalar reads and writes require less than
2 KiB of backing traffic, including authority, rather than touching the complete
record. They also cover shared aliases, grow/shrink behavior, duplicate child
references and final retirement. Such byte counts are structural evidence, not
replica page-fault or whole-message performance measurements.

## Remaining optimization opportunities

1. Private reusable pools can remove per-node headers and buddy allocation work
   while preserving resource-level reclamation. The
   [pruning diagnostic](../../archive/artifacts/2026-10-16-typed-rooted-production/prune-diagnostic/README.md)
   identifies a remote allocator free-list write after the new compact chunk is
   freed. This is a concrete placement cost to address in shared allocation,
   rather than by complicating the sequence algorithm.
2. Dynamic object descriptors can let fixed fields remain directly addressable
   in records containing large variable values.
3. Reference-field replacement can update selected edge multiplicities without
   decoding the whole parent, provided duplicate aliases stay correct.
4. Map allocation sizing can stop depending on buddy/header geometry before its
   private representation is changed.
5. Stable fetch policy needs workload-specific evidence. The earlier eager cache
   regressed some workloads, so it was not made a universal policy.

Decide among these using complete rooted benchmarks. Eliminating an API call or
copy does not guarantee fewer IC mapping regions, and isolated scalar speedups
must not be presented as uniform application speedups.
