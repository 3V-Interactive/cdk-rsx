# Qualified previous write round versus R2 existing cases

All426 saved complete endpoint cases, with unchanged requests and business outputs. No no-op subtraction or cross-lane throughput averaging. Host and guest manifest roots are explicit and separate.

| Family | Cases | Lower/equal/higher | Instruction change min…max | Heap fee lower/equal/higher |
| --- | ---: | --- | ---: | --- |
| FixedVec | 17 | 0/17/0 | 0.0000%…0.0000% | 0/17/0 |
| SlotArena | 13 | 0/13/0 | 0.0000%…0.0000% | 0/13/0 |
| BitmapSet | 12 | 0/12/0 | 0.0000%…0.0000% | 0/12/0 |
| FrozenHashMap | 27 | 3/24/0 | -3.7462%…0.0000% | 0/27/0 |
| FrozenSortedMap | 30 | 3/27/0 | -1.1372%…0.0000% | 0/30/0 |
| FrozenHashSet | 33 | 3/30/0 | -7.5589%…0.0000% | 0/33/0 |
| FrozenPrefixSums | 12 | 0/12/0 | 0.0000%…0.0000% | 0/12/0 |
| BlockedBloomFilter | 75 | 2/72/1 | -33.6571%…0.0004% | 2/73/0 |
| MinimaHll | 31 | 0/31/0 | 0.0000%…0.0000% | 0/31/0 |
| CountMinSketch | 26 | 0/26/0 | 0.0000%…0.0000% | 0/26/0 |
| BlockedCountingBloom | 32 | 0/16/16 | 0.0000%…0.0020% | 0/32/0 |
| CuckooFilter | 19 | 0/19/0 | 0.0000%…0.0000% | 0/19/0 |
| FrozenBinaryFuse | 24 | 0/24/0 | 0.0000%…0.0000% | 0/24/0 |
| FrozenRibbon | 3 | 0/3/0 | 0.0000%…0.0000% | 0/3/0 |
| RatelessIBLT | 2 | 0/2/0 | 0.0000%…0.0000% | 0/2/0 |
| MementoFilter | 3 | 0/3/0 | 0.0000%…0.0000% | 0/3/0 |
| SetSketch | 3 | 0/2/1 | 0.0000%…0.1866% | 0/3/0 |
| BreadcrumbFilter | 3 | 0/3/0 | 0.0000%…0.0000% | 0/3/0 |
| QSketch | 2 | 1/1/0 | -3.8138%…0.0000% | 0/2/0 |
| OmniSketch | 3 | 0/3/0 | 0.0000%…0.0000% | 0/3/0 |
| DDSketch | 2 | 0/2/0 | 0.0000%…0.0000% | 0/2/0 |
| ExaLogLog | 2 | 0/2/0 | 0.0000%…0.0000% | 0/2/0 |
| FrozenZor | 2 | 0/2/0 | 0.0000%…0.0000% | 0/2/0 |
| AerisFilter | 2 | 0/2/0 | 0.0000%…0.0000% | 0/2/0 |
| ExternalGraphSketch | 3 | 0/3/0 | 0.0000%…0.0000% | 0/3/0 |
| FrozenPhobic | 2 | 0/2/0 | 0.0000%…0.0000% | 0/2/0 |

| Ordinary collection/control | Cases | Instructions lower/equal/higher | Heap fee lower/equal/higher |
| --- | ---: | --- | --- |
| control:HylixMap | 12 | 0/12/0 | 0/12/0 |
| control:HylixSet | 8 | 0/8/0 | 0/8/0 |
| control:HylixVec | 10 | 0/10/0 | 0/10/0 |
| control:NyxusMap | 12 | 0/12/0 | 0/12/0 |
| control:noop | 1 | 0/1/0 | 0/1/0 |

Instruction regressions: 18; heap-page-fee regressions: 0.

Every case and positive delta is retained in functions.csv/comparison.json. Body counters are diagnostic. Source/artifact/session/host identities and32 paper provider-I/O diagnostics are pinned. Primary statistics are recomputed from compressed traces unless explicitly skipped. Bounded profile stack/model and full archived-source qualification remain separate.
