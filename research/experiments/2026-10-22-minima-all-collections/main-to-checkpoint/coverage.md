# Matched Minima coverage

Generated from pinned offline results. Negative deltas mean fewer complete endpoint instructions. Body counters are separate. Each lane retains its own population and preparation; no cross-lane averaging or no-op subtraction.

| Collection | Matched rows | Endpoint lower/equal/higher | Endpoint change range | Heap fee lower/equal/higher | Lane |
| --- | ---: | --- | --- | --- | --- |
| FixedVec | 13 | 13/0/0 | -9.8047% to -8.2045% | 13/0/0 | core |
| SlotArena | 7 | 7/0/0 | -4.8924% to -0.0199% | 6/1/0 | core |
| BitmapSet | 12 | 5/0/7 | -0.0692% to 0.0180% | 0/12/0 | core |
| FrozenHashMap | 8 | 3/0/5 | -0.0381% to 0.0774% | 0/8/0 | core |
| FrozenSortedMap | 11 | 9/0/2 | -0.0952% to 0.0608% | 0/11/0 | core |
| FrozenHashSet | 14 | 14/0/0 | -8.8867% to -0.0052% | 8/6/0 | core, sketches |
| FrozenPrefixSums | 6 | 3/0/3 | -0.1050% to 0.0001% | 0/6/0 | core |
| BlockedBloomFilter | 72 | 66/0/6 | -0.9508% to 0.0973% | 0/72/0 | core, sketches |
| MinimaHll | 27 | 26/0/1 | -5.8791% to 0.9540% | 0/27/0 | core |
| CountMinSketch | 24 | 24/0/0 | -12.9656% to -0.0322% | 0/24/0 | sketches |
| BlockedCountingBloom | 32 | 30/0/2 | -0.9330% to 0.0103% | 0/32/0 | sketches |
| CuckooFilter | 16 | 16/0/0 | -2.6434% to -0.0255% | 0/16/0 | sketches |
| FrozenBinaryFuse | 24 | 24/0/0 | -1.0487% to -0.0177% | 0/24/0 | sketches |
| FrozenRibbon | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| RatelessIBLT | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| MementoFilter | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| SetSketch | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| BreadcrumbFilter | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| QSketch | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| OmniSketch | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| DDSketch | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| ExaLogLog | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| FrozenZor | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| AerisFilter | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| ExternalGraphSketch | 0 | 0/0/0 | unmeasured | 0/0/0 |  |
| FrozenPhobic | 0 | 0/0/0 | unmeasured | 0/0/0 |  |

Rows absent from either side remain explicitly unmatched. A future different API requires a separately named equivalent-work lane and an explicit workload proof; this tool never substitutes it for a missing same function.

Scope: Final Main versus checkpoint-dd. Existing309 core/sketch functions and13 collection families at population100000; exact selected schemas, counts, starts, data, preparation, assertions and saved business replies. Historical/experimental lane; fixture deltas explicit, no whole-fixture identity or library-only attribution claim. Other13 families, new APIs and paper populations are separate lanes.

Full per-function metrics are in functions.csv; comparison.json retains exact rational deltas, full saved statistics, reply equality, raw trace paths, lifecycle/memory receipts, and artifact/source/protocol pins.
