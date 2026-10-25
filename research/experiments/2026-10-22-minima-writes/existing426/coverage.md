# Qualified round four versus write-round existing cases

All426 saved complete endpoint cases, with unchanged requests and business outputs. No no-op subtraction or cross-lane throughput averaging. Host and guest manifest roots are explicit and separate.

| Family | Cases | Lower/equal/higher | Instruction change min…max | Heap fee lower/equal/higher |
| --- | ---: | --- | ---: | --- |
| FixedVec | 17 | 4/13/0 | -4.7798%…0.0000% | 0/17/0 |
| SlotArena | 13 | 0/13/0 | 0.0000%…0.0000% | 0/13/0 |
| BitmapSet | 12 | 0/12/0 | 0.0000%…0.0000% | 0/12/0 |
| FrozenHashMap | 27 | 3/24/0 | -0.0095%…0.0000% | 0/27/0 |
| FrozenSortedMap | 30 | 3/27/0 | -0.0148%…0.0000% | 0/30/0 |
| FrozenHashSet | 33 | 3/30/0 | -0.0094%…0.0000% | 0/33/0 |
| FrozenPrefixSums | 12 | 0/12/0 | 0.0000%…0.0000% | 0/12/0 |
| BlockedBloomFilter | 75 | 3/72/0 | -0.0167%…0.0000% | 0/75/0 |
| MinimaHll | 31 | 10/15/6 | -24.7534%…0.2175% | 0/31/0 |
| CountMinSketch | 26 | 2/24/0 | -0.0177%…0.0000% | 0/26/0 |
| BlockedCountingBloom | 32 | 2/16/14 | -2.2161%…0.0026% | 0/32/0 |
| CuckooFilter | 19 | 3/14/2 | -7.5952%…0.0276% | 0/19/0 |
| FrozenBinaryFuse | 24 | 0/24/0 | 0.0000%…0.0000% | 0/24/0 |
| FrozenRibbon | 3 | 0/3/0 | 0.0000%…0.0000% | 0/3/0 |
| RatelessIBLT | 2 | 1/1/0 | -0.0022%…0.0000% | 0/2/0 |
| MementoFilter | 3 | 0/3/0 | 0.0000%…0.0000% | 0/3/0 |
| SetSketch | 3 | 1/2/0 | -0.0004%…0.0000% | 0/3/0 |
| BreadcrumbFilter | 3 | 0/3/0 | 0.0000%…0.0000% | 0/3/0 |
| QSketch | 2 | 1/1/0 | -0.0004%…0.0000% | 0/2/0 |
| OmniSketch | 3 | 0/3/0 | 0.0000%…0.0000% | 0/3/0 |
| DDSketch | 2 | 0/2/0 | 0.0000%…0.0000% | 0/2/0 |
| ExaLogLog | 2 | 1/1/0 | -0.0017%…0.0000% | 0/2/0 |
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

Instruction regressions: 22; heap-page-fee regressions: 0.

Every case and positive delta is retained in functions.csv/comparison.json. Body counters are diagnostic. Source/artifact/session/host identities and32 paper provider-I/O diagnostics are pinned. Primary statistics are recomputed from compressed traces unless explicitly skipped. Bounded profile stack/model and full archived-source qualification remain separate.
