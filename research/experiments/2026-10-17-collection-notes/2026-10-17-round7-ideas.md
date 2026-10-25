# Round 7: eliminate entry work, then improve Hash occupancy

Research against `cf3cede` and the
[05:58 accepted suite](../../archive/benchmarks/reports/bench-2026-10-17-055802-comparison.md).
Inline fixed singleton payloads are the primary implementation. The initial
geometry trial uses **fixed leaf capacity 64 with branch fanout 16**. Its mixed
screen now motivates one additional **fixed capacity 32** trial; wider branches
remain analytical controls, not an unlimited experiment queue.
Root ownership, private module composition and public application access remain
unchanged. Prototype formats may change without legacy readers.

## Inline entries are necessary but leave substantial directory work

Every baseline Hash group stores a full eight-byte hash and a sixteen-byte entry
link. Even `u64/u64` owns a separate minimum-64-byte slot. A singleton encoding
of fixed, reference-free `K` and `V` totaling at most sixteen bytes can occupy
that existing link field, using an explicit inline bitmap. The current node
read already includes those bytes. This removes an allocation, a dependent
entry read and eventual entry reclamation without initially changing geometry.
True full-hash collisions retain equality-tested chains. The
[Round 6 obligations](2026-10-17-round6-ideas.md#future-priority-inline-singleton-hash-payloads-without-changing-node-geometry)
cover codec, references, presence, publication and schema details.

Inlining is not the complete large-table solution. The current 100k ordinal
fixture has 53,766 private nodes: about 21.08 MB of node slots versus 6.4 MB of
entry slots, before slab overhead. Its logical shape averages roughly five node
reads per hit before an external entry. Removing entries leaves most node bytes
and the routing path. CHAMP separates in-node data from child links; that is a
useful precedent for removing indirection, not a requirement to adopt immutable
path copying or its JVM performance claims.
[CHAMP, §§3–4](https://michael.steindorfer.name/publications/oopsla15.pdf).

## First geometry trial: keep sixteen branches, allow sixty-four groups

The [reproducible geometry model](../2026-10-17-round7/hash-geometry/README.md)
uses the current complete `u64` hash projection, checks ordinal and shuffled
insertions against an independent recursive shape calculation, and has separate
read-only review. Its footprint arithmetic assumes one fixed node extent and
the current private-slab formula; it is not an allocation snapshot or benchmark.

| Entries | Nodes, 16/16 → 16/64 | Mean branch depth | Modeled private-node slab bytes |
| ---: | --- | --- | --- |
| 100 | 17 → 17 | 1 → 1 | 8,192 → 32,768 |
| 10,000 | 4,010 → 273 | 3 → 2 | 1,642,496 → 557,056 |
| 100,000 | 53,767 → 4,369 | 3.971 → 3 | 22,024,192 → 8,945,664 |

The problem is the relationship between fanout and leaf threshold. Splitting
17 groups among sixteen children creates mostly empty leaves. Waiting until
65 groups reduces that expansion for these populations. The proposed fixed
1,552-byte node includes a larger inline bitmap and fits twice per current slab.
Every fitting insertion has spare capacity; there are no adaptive-size promotion
allocations. A split still partitions only the overflowing leaf's 65 full-hash
groups through a bounded directory, not the complete map.

This differs materially from the
[rejected adaptive 64-group experiment](2026-10-17-round3.md): that variant changed
capacity during growth, kept external entries and did not include the separately
accepted borrowed point path. Its insertion regressions remain mandatory
controls. Fixed 64-group leaves also copy more bytes, scan more hashes and make
splits larger; no measured win is presumed. Bagwell explicitly frames radix
choice as a traversal-versus-empty-arc tradeoff, rather than a rule to maximize
fanout. [Ideal Hash Trees, §§2–3](https://lampwww.epfl.ch/papers/idealhashtrees.pdf).

Increasing branch fanout to 64 can remove one more level at 100k, but produces
3,802 nodes at 10k versus 273 for 16/64, with the same mean depth. A uniform
256/64 profile balloons to 51,599 nodes and about 211 MB of modeled private-node
slabs at 100k. The model rejects blindly widening both dimensions. Keep 64/64 as
a possible later question only if the selected trial leaves a demonstrated
large-table routing bottleneck; no wider-branch trial is requested now.

## Follow-up compromise: fixed capacity 32

The [capacity-64 ordinary screen](../../archive/artifacts/2026-10-17-round7/hash-inline64/comparison/instructions.csv)
has important regressions alongside its large-table gains. Retained 100-entry
HashMap single miss rises 81.11%, while stable 100k single hit rises 2.28%.
Do not hide those behind the insertion and full-scan improvements. The screen
has one candidate trial against three baseline trials; the 80,130-instruction
small miss increase is not itself a proven charge-site attribution.

Capacity 32 uses an eight-byte header and 32-bit inline mask: 776 bytes per node,
five slots per slab. The existing reviewed model predicts 7,686 nodes at 100k,
mean branch depth 3.0817 and 6,295,552 modeled node-slab bytes. At 100 entries it
halves capacity 64's node slabs to 16 KiB. Its adverse point is 10k: 3,480 nodes
and 2,850,816 modeled slab bytes versus capacity 64's 273 and 557,056. Mean 100k
leaf occupancy is 13.93, not 24, because overfull 32-group buckets split. This is
a justified third fixed representation screen after inline16 and inline64,
without introducing adaptive allocation. The model and raw results are unchanged;
actual small-region placement and instruction savings remain to be measured.

## Keep index and pointer changes subordinate to measured remaining work

A larger leaf may make its full-hash scan noticeable after entry and routing
costs fall. Swiss tables show how a compact fingerprint index filters equality
candidates before visiting payloads. Borrow that principle only if profiling
shows a bucket-search bottleneck; the official implementation's SIMD timings and
global resize design do not establish IC gains.
[Abseil design note](https://abseil.io/about/design/swisstables).
Full hashes must remain available for local splitting without rehashing keys.
Do not replace one complete stable node read with separate overlapping index
and payload reads. Even a sorted full-hash array introduces insertion movement;
it is unnecessary scope for the first fixed-capacity trial.

Similarly, narrowing absolute links to 32 bits would constrain the address space.
Arena-relative links need a base, overflow policy and allocation proof, and an
extra indirection could erase their byte savings. Fixed inline payloads already
remove the per-key link entirely. No pointer-width or flat-directory rewrite is
recommended before the selected design's actual range evidence.

## Transfer the mechanisms without adding a Store framework

Read-only inspection found three opportunities using existing shared borrowing
and exact-range write operations:

| Collection | Current extra work | Narrow follow-up and caveat |
| --- | --- | --- |
| [NodeStore](../../../ver1/crates/cdk-rsx-collections/src/nodes.rs) | `edit` performs `get` then `put`. | Evaluate delegation to existing `Map::edit`, preserving namespace, missing-value and callback semantics. It avoids a descent but can lose the packed `put` path, so benchmark rather than assume. |
| [Radix](../../../ver1/crates/cdk-rsx-collections/src/radix.rs) | Mutation descent materializes prefix/child vectors; an existing terminal overwrite saves the entire node. | Reuse borrowed routing and write the existing sixteen-byte terminal field for same-shape changes. Keep external reference accounting, revisions and structural split/compression paths. Small values and changed parent links are already optimized. |
| [RTree](../../../ver1/crates/cdk-rsx-collections/src/spatial.rs) | `search_page` materializes visited node vectors; insertion republishes ancestors even when child bounds do not change. | Borrow fixed node views; omit unchanged ancestor publication or update its existing 32-byte rectangle. Keep traversal budget, split handling, cursor authority and ownership. Leaf scalar values are already inline. |

`StoreRead` borrowing and `StoreWrite::write_private_blocks` already express the
needed access. Algorithms and representation proofs belong in each collection;
Store need not know Hash, Radix or RTree. These observations are independently
source-reviewed opportunities, not implemented or measured changes in this note.

## IC acceptance boundary

Coordinate with the ongoing IC lane. Co-traversed objects within a 64 KiB
tracking region can help retained access; separate stable reads on one 4 KiB
source page can lose the first-read shortcut. Fewer nodes or bytes therefore do
not imply proportionally fewer charged regions. The matched Hash trace already
shows module/root payload overlap, which inlining does not necessarily remove.
Existing-key inline overwrite also dirties its leaf rather than an entry region.
See the [source/range interpretation](2026-10-17-round6-ic.md).

Measure the complete HashMap/HashSet catalogs at 100, 10k and 100k in both
placements, including cold single hits/misses, batch32, fitting and split inserts,
overwrite, collision/churn, scans and bounded clear. Preserve width/reference
fallbacks, equality-equivalent keys, decoder avoidance, reopen, retirement and
actual upgrade/trap rollback qualification. Compare each geometry against the
same inline implementation first; compare the final choice against `cf3cede`
separately. Do not attribute the shared scope/CDK floor to Hash layout.
