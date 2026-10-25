# Matched Minima coverage

Generated from pinned offline results. Negative deltas mean fewer complete endpoint instructions. Body counters are separate. Each lane retains its own population and preparation; no cross-lane averaging or no-op subtraction.

| Collection | Matched rows | Endpoint lower/equal/higher | Endpoint change range | Heap fee lower/equal/higher | Lane |
| --- | ---: | --- | --- | --- | --- |
| FixedVec | 13 | 13/0/0 | -17.8620% to -15.1681% | 13/0/0 | core |
| SlotArena | 7 | 7/0/0 | -13.3798% to -8.8924% | 7/0/0 | core |
| BitmapSet | 12 | 12/0/0 | -9.8032% to -8.9158% | 12/0/0 | core |
| FrozenHashMap | 8 | 8/0/0 | -8.8783% to -5.4754% | 8/0/0 | core |
| FrozenSortedMap | 11 | 11/0/0 | -8.8047% to -5.7251% | 11/0/0 | core |
| FrozenHashSet | 14 | 14/0/0 | -16.3227% to -0.0183% | 8/6/0 | core, sketches |
| FrozenPrefixSums | 6 | 6/0/0 | -8.9276% to -6.0313% | 6/0/0 | core |
| BlockedBloomFilter | 72 | 72/0/0 | -8.9346% to -0.0193% | 24/48/0 | core, sketches |
| MinimaHll | 27 | 27/0/0 | -12.8745% to -2.8777% | 27/0/0 | core |
| CountMinSketch | 24 | 24/0/0 | -16.3527% to -0.0771% | 0/24/0 | sketches |
| BlockedCountingBloom | 32 | 32/0/0 | -1.4017% to -0.0185% | 0/32/0 | sketches |
| CuckooFilter | 16 | 16/0/0 | -2.9841% to -0.0343% | 0/16/0 | sketches |
| FrozenBinaryFuse | 24 | 24/0/0 | -2.1879% to -0.0377% | 0/24/0 | sketches |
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

Scope: Final Main versus matched-control. Existing309 core/sketch functions and13 collection families at population100000; exact selected schemas, counts, starts, data, preparation, assertions and saved business replies. Primary expanded-API matched control. Other13 families, new APIs and paper populations are separate lanes.

Full per-function metrics are in functions.csv; comparison.json retains exact rational deltas, full saved statistics, reply equality, raw trace paths, lifecycle/memory receipts, and artifact/source/protocol pins.
