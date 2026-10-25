# Remaining implementation work

Nyxus (persistent heap) and Hylix (stable memory) are implemented engines in
`ver1/crates/`, sharing Store composition, module privacy and explicit upgrades.
RRT primarily uses Nyxus; RRts exercises Hylix with the same orchestration
workload. Root/memory declarations, service views, catalogs and lifecycle hooks
are generated. See the [current whitepaper](kernel.md),
[status](../docs/status.md) and [qualification](../../../../experiments/2026-10-21-engine-naming/README.md).

Remaining work:

1. Improve Hylix's complete instruction costs and latency with compact metadata,
   efficient collection mutation/allocation, fewer copies/codec passes and
   selective coherent buffering. Test both full RRts and populated business maps,
   while protecting Nyxus performance, ownership and checked upgrades.
2. Improve engine authoring where real apps expose unnecessary boilerplate.
   Engine selection per complete Memory declaration is sufficient: a service
   may own several private parts using different engines, attached beneath any
   parent. Per-collection engine mixing in one record is not required work.
3. Add specialized Nyxus/Hylix structures or engines when justified by measured
   workloads, with complete representation and ownership contracts.
4. Port remaining Rechain archive/Reader/financial functionality as real modules
   with explicit tests, rather than stubs claiming support.
5. Design broader upgrades with unresolved logical/remote work. Full drain remains
   the default; the limited source-pinned local-work opt-in does not cover uncertain
   effects or live remote handlers. Preserve saved request/callback identities.
6. Test substantial business reducers and large ledgers. RRts is mainly workflow
   and transport machinery; it does not establish multi-GiB business-state speed.
7. Define safe transitions between compiler/standard-library source classes;
   current certificates deliberately reject a different compiler.
8. Evaluate locality, affinity or moving maintenance only when measured savings
   justify their implementation and lifetime costs. Tracing GC is not assumed.

Nyxus accesses typed native state; Hylix uses its stable records and collection
representations. Wire encodes communication. The IC supplies rollback, without
another local undo journal. Each module upgrades only its own memory and delegates
opaque child conversions.
