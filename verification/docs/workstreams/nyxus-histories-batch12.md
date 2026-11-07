# Nyxus resource histories, batch 12

Baseline factory `42653b2b4e98e3f829b4f657b4fdf6cf7b487635`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. No product changes.
The target is an inductive supplied-page free/live/span partition, cardinality
and exactly-once populated-bin relation, followed by a capability-derived
sole-owner premise for [final return](allocator-return-batch11.md). Numeric
`live_spans == 1` alone does not supply page ownership.

The first feasibility component uses exact isolated production counter
statements, a generic ghost finite map of noncopy guarded byte permissions,
and an issued-capability ledger. Issue removes an actual permission from the
free map and creates a noncopy ticket; return consumes that ticket and moves
the permission back. Count changes are erased against the original selected
statements. A real supplied byte image constructs two 256-byte capabilities
and rejoins their ultimate loan after nonmonotone return. No permission or
allocator-result contract is trusted by this component. Standard finite-map,
permission, slice and compiler models remain TCB.

This preparation does not yet prove a full acquire/release call, the bitmap
forest, populated bins, PageSource construction, original page-pointer recovery
or final return. Its typed header and byte image are independent supplied
inputs; the owning witness does not establish their physical page embedding.
General supplied-page/forest/resource composition is still the task. Existing
logical partitions and source components are prerequisites, not assumed whole
allocator histories. Initializer/provider and native raw-layout bridges remain
explicit future cuts.

The [runner](../../tools/nyxus_histories.py) currently performs an unqualified
strict-erasure/component probe with private caches, complete canonical staged
inputs and fixed configuration/environment. It retains actual source identities,
authentication, process exits and fresh complete goal inventories. It admits
no final history result or sealed cohort yet. Why3 stays at five seconds,
depth six and one job; no verifier installation or budget increase is used.
