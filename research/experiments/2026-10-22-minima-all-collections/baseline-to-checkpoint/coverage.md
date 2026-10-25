# Matched Minima coverage

Generated from pinned offline results. Negative deltas mean fewer complete endpoint instructions. Body counters are separate. Each lane retains its own population and preparation; no cross-lane averaging or no-op subtraction.

| Collection | Matched rows | Endpoint lower/equal/higher | Endpoint change range | Heap fee lower/equal/higher | Lane |
| --- | ---: | --- | --- | --- | --- |
| FixedVec | 13 | 13/0/0 | -8.9332% to -7.5860% | 13/0/0 | core-original9ede-to-dd |
| SlotArena | 7 | 7/0/0 | -8.9240% to -7.5861% | 7/0/0 | core-original9ede-to-dd |
| BitmapSet | 12 | 12/0/0 | -9.8043% to -8.8597% | 12/0/0 | core-original9ede-to-dd |
| FrozenHashMap | 8 | 8/0/0 | -8.8799% to -5.5485% | 8/0/0 | core-original9ede-to-dd |
| FrozenSortedMap | 11 | 11/0/0 | -8.8032% to -5.5476% | 11/0/0 | core-original9ede-to-dd |
| FrozenHashSet | 14 | 14/0/0 | -8.1613% to -0.0067% | 8/6/0 | core-original9ede-to-dd, sketches-original9ede-to-dd |
| FrozenPrefixSums | 6 | 6/0/0 | -8.9276% to -5.9574% | 6/0/0 | core-original9ede-to-dd |
| BlockedBloomFilter | 72 | 72/0/0 | -8.9244% to -0.0066% | 24/48/0 | core-original9ede-to-dd, sketches-original9ede-to-dd |
| MinimaHll | 27 | 27/0/0 | -9.8074% to -2.8623% | 27/0/0 | core-original9ede-to-dd |
| CountMinSketch | 24 | 24/0/0 | -7.4050% to -0.0263% | 0/24/0 | sketches-original9ede-to-dd |
| BlockedCountingBloom | 32 | 32/0/0 | -0.4737% to -0.0066% | 0/32/0 | sketches-original9ede-to-dd |
| CuckooFilter | 16 | 16/0/0 | -0.7710% to -0.0070% | 0/16/0 | sketches-original9ede-to-dd |
| FrozenBinaryFuse | 24 | 24/0/0 | -1.1522% to -0.0195% | 0/24/0 | sketches-original9ede-to-dd |
| FrozenRibbon | 3 | 3/0/0 | -0.6542% to -0.5495% | 0/3/0 | paper-matched2048-baseline-to-minima-only |
| RatelessIBLT | 2 | 2/0/0 | -1.8739% to -0.5663% | 0/2/0 | paper-matched2048-baseline-to-minima-only |
| MementoFilter | 3 | 3/0/0 | -69.0763% to -13.3629% | 0/3/0 | paper-matched2048-baseline-to-minima-only |
| SetSketch | 3 | 3/0/0 | -82.1788% to -0.4339% | 0/3/0 | paper-matched2048-baseline-to-minima-only |
| BreadcrumbFilter | 3 | 3/0/0 | -9.1388% to -0.9101% | 0/3/0 | paper-matched2048-baseline-to-minima-only |
| QSketch | 2 | 2/0/0 | -79.6764% to -49.1597% | 0/2/0 | paper-matched2048-baseline-to-minima-only |
| OmniSketch | 3 | 3/0/0 | -0.6307% to -0.4510% | 0/3/0 | paper-matched2048-baseline-to-minima-only |
| DDSketch | 2 | 2/0/0 | -0.5615% to -0.4136% | 0/2/0 | paper-matched2048-baseline-to-minima-only |
| ExaLogLog | 2 | 2/0/0 | -23.2492% to -0.6616% | 0/2/0 | paper-matched2048-baseline-to-minima-only |
| FrozenZor | 2 | 2/0/0 | -0.6346% to -0.5731% | 0/2/0 | paper-matched2048-baseline-to-minima-only |
| AerisFilter | 2 | 2/0/0 | -97.7476% to -81.8641% | 2/0/0 | paper-matched2048-baseline-to-minima-only |
| ExternalGraphSketch | 3 | 3/0/0 | -1.2807% to -0.7173% | 0/3/0 | paper-matched2048-baseline-to-minima-only |
| FrozenPhobic | 2 | 2/0/0 | -0.6659% to -0.5739% | 0/2/0 | paper-matched2048-baseline-to-minima-only |

Rows absent from either side remain explicitly unmatched. A future different API requires a separately named equivalent-work lane and an explicit workload proof; this tool never substitutes it for a missing same function.

The paper lane is the frozen 2,048-item matched trial, not the separate full-paper qualification. Core and sketches use the fresh original9ede baseline with the exact two-field host reply recorder.

Full per-function metrics are in functions.csv; comparison.json retains exact rational deltas, full saved statistics, reply equality, raw trace paths, lifecycle/memory receipts, and artifact/source/protocol pins.
