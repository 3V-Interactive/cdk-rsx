# Round four: ea1bf9f5 to actual Main53f7b15f

Saved complete endpoint means; negative change means fewer instructions. Each lane preserves its own population and preparation. Body counters are diagnostic. No no-op subtraction or cross-lane averaging.

| Family | Rows (different API) | Endpoint lower/equal/higher | All-row endpoint change min…max | Heap fees lower/equal/higher |
| --- | ---: | --- | --- | --- |
| FixedVec | 17 (0) | 17/0/0 | -8.1083%…-0.0080% | 0/17/0 |
| SlotArena | 13 (0) | 13/0/0 | -1.0446%…-0.0091% | 0/13/0 |
| BitmapSet | 12 (0) | 12/0/0 | -0.2602%…-0.0095% | 0/12/0 |
| FrozenHashMap | 11 (3) | 3/0/8 | -64.0583%…0.0207% | 0/11/0 |
| FrozenSortedMap | 14 (0) | 3/3/8 | -0.0079%…0.0161% | 0/14/0 |
| FrozenHashSet | 17 (3) | 17/0/0 | -67.5219%…-0.0046% | 0/17/0 |
| FrozenPrefixSums | 12 (0) | 12/0/0 | -1.1898%…-0.0176% | 0/12/0 |
| BlockedBloomFilter | 75 (0) | 67/8/0 | -4.4033%…0.0000% | 0/75/0 |
| MinimaHll | 31 (0) | 31/0/0 | -19.3396%…-0.0055% | 0/31/0 |
| CountMinSketch | 26 (0) | 26/0/0 | -16.1719%…-0.0391% | 0/26/0 |
| BlockedCountingBloom | 32 (0) | 32/0/0 | -0.6961%…-0.0091% | 0/32/0 |
| CuckooFilter | 19 (0) | 19/0/0 | -4.6222%…-0.0095% | 0/19/0 |
| FrozenBinaryFuse | 24 (0) | 24/0/0 | -1.7691%…-0.0287% | 0/24/0 |
| FrozenRibbon | 3 (0) | 3/0/0 | -0.2840%…-0.0104% | 0/3/0 |
| RatelessIBLT | 2 (0) | 2/0/0 | -1.7169%…-0.1144% | 0/2/0 |
| MementoFilter | 3 (0) | 3/0/0 | -27.4419%…-1.2939% | 0/3/0 |
| SetSketch | 3 (0) | 3/0/0 | -0.0101%…-0.0023% | 0/3/0 |
| BreadcrumbFilter | 3 (0) | 3/0/0 | -0.2714%…-0.0098% | 0/3/0 |
| QSketch | 2 (0) | 2/0/0 | -6.7039%…-0.0075% | 0/2/0 |
| OmniSketch | 3 (0) | 3/0/0 | -0.7058%…-0.0566% | 0/3/0 |
| DDSketch | 2 (0) | 2/0/0 | -0.0096%…-0.0091% | 0/2/0 |
| ExaLogLog | 2 (0) | 2/0/0 | -0.0096%…-0.0072% | 0/2/0 |
| FrozenZor | 2 (0) | 2/0/0 | -0.2961%…-0.0119% | 0/2/0 |
| AerisFilter | 2 (0) | 2/0/0 | -25.0311%…-2.1898% | 0/2/0 |
| ExternalGraphSketch | 3 (0) | 3/0/0 | -0.2123%…-0.1386% | 0/3/0 |
| FrozenPhobic | 2 (0) | 2/0/0 | -0.2734%…-0.0098% | 0/2/0 |

All per-function rows and body/page fields are in functions.csv. Exact statistics, saved-reply digests, source/build/host/session pins and the separate32-row paper provider-I/O comparison are in comparison.json.

Six reviewed frozen-hash build/verify/drop rows use equivalent business work through different library APIs: map and set at128,2048 and8192 entries. Every original key/value or membership assertion and owner Drop remains inside the measured endpoint, including output allocation, grouping and sorting.

Instruction regressions: 32. Every positive per-row delta remains in the CSV/JSON; no family aggregate hides them.

Heap-page-fee regressions: 0. Their complete endpoint deltas remain separate.

This offline comparison checks saved results and dated source/protocol pins. Independent raw-trace/source audits and actual runner assertions retain their own scope; this report does not claim to rerun them.
