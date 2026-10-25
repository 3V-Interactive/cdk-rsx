# b20 to next candidate: provisional measured coverage

Saved complete endpoint means; negative change means fewer instructions. Each lane preserves its own population and preparation. Body counters are diagnostic. No no-op subtraction or cross-lane averaging.

| Family | Rows (different API) | Endpoint lower/equal/higher | All-row endpoint change min…max | Heap fees lower/equal/higher |
| --- | ---: | --- | --- | --- |
| FixedVec | 17 (0) | 17/0/0 | -15.0597%…-0.0101% | 0/17/0 |
| SlotArena | 13 (0) | 13/0/0 | -1.5369%…-0.0138% | 0/13/0 |
| BitmapSet | 12 (0) | 12/0/0 | -1.0470%…-0.0298% | 0/12/0 |
| FrozenHashMap | 11 (0) | 11/0/0 | -1.6734%…-0.0128% | 0/11/0 |
| FrozenSortedMap | 14 (3) | 14/0/0 | -85.7307%…-0.0444% | 0/12/2 |
| FrozenHashSet | 17 (0) | 17/0/0 | -0.7723%…-0.0054% | 0/17/0 |
| FrozenPrefixSums | 12 (0) | 12/0/0 | -1.7013%…-0.0397% | 0/12/0 |
| BlockedBloomFilter | 75 (0) | 75/0/0 | -5.9811%…-0.0127% | 0/75/0 |
| MinimaHll | 31 (0) | 31/0/0 | -14.9160%…-0.0168% | 0/31/0 |
| CountMinSketch | 26 (0) | 26/0/0 | -17.8895%…-0.0590% | 0/26/0 |
| BlockedCountingBloom | 32 (0) | 32/0/0 | -1.4992%…-0.0309% | 0/32/0 |
| CuckooFilter | 19 (0) | 19/0/0 | -33.7391%…-0.0154% | 0/19/0 |
| FrozenBinaryFuse | 24 (0) | 24/0/0 | -2.4286%…-0.0416% | 0/24/0 |
| FrozenRibbon | 3 (0) | 3/0/0 | -0.4086%…-0.0150% | 0/3/0 |
| RatelessIBLT | 2 (0) | 2/0/0 | -2.2967%…-0.1703% | 0/2/0 |
| MementoFilter | 3 (0) | 3/0/0 | -0.6835%…-0.0458% | 0/3/0 |
| SetSketch | 3 (1) | 3/0/0 | -18.6102%…-0.2310% | 0/3/0 |
| BreadcrumbFilter | 3 (0) | 3/0/0 | -0.9077%…-0.0331% | 0/3/0 |
| QSketch | 2 (1) | 2/0/0 | -13.8711%…-0.3383% | 0/2/0 |
| OmniSketch | 3 (0) | 3/0/0 | -1.2313%…-0.0999% | 0/3/0 |
| DDSketch | 2 (0) | 2/0/0 | -0.0324%…-0.0308% | 0/2/0 |
| ExaLogLog | 2 (0) | 2/0/0 | -7.9866%…-0.0512% | 0/2/0 |
| FrozenZor | 2 (0) | 2/0/0 | -0.4259%…-0.0172% | 0/2/0 |
| AerisFilter | 2 (0) | 2/0/0 | -0.5245%…-0.0448% | 0/2/0 |
| ExternalGraphSketch | 3 (2) | 3/0/0 | -80.0751%…-0.2360% | 0/3/0 |
| FrozenPhobic | 2 (0) | 2/0/0 | -0.3934%…-0.0142% | 0/2/0 |

All per-function rows and body/page fields are in functions.csv. Exact statistics, saved-reply digests, source/build/host/session pins and the separate32-row paper provider-I/O comparison are in comparison.json.

Seven reviewed rows use equivalent business work through different library APIs: three sorted build/verify/drop sizes, graph cutset8/32, SetSketch duplicate32 and QSketch duplicate32. Their preparation and sorting remain inside the measured endpoint. The graph count1 row stays scalar.

Instruction regressions: 0. Every positive per-row delta remains in the CSV/JSON; no family aggregate hides them.

Heap-page-fee regressions: 2. Their complete endpoint deltas remain separate.

This offline comparison checks saved results and dated source/protocol pins. Independent raw-trace/source audits and actual runner assertions retain their own scope; this report does not claim to rerun them.
