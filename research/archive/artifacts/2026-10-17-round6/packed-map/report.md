# Fixed-key packed Map leaves: standalone exploratory screen

This candidate improves **394 cases**, leaves **588 unchanged** and regresses **116**, in both body and inner instructions, against the accepted `045958` control. At 100,000 entries, Map single get improves **2.23% retained / 4.70% stable body**, new-key put **2.84% / 3.15%**, and overwrite **5.03% / 5.55%**. Set gains are larger on several workloads, but NodeStore single insertion and bounded retain controls have costs. Root selection remains pending; these results do not establish a universal improvement.

The [approved candidate patch](candidate.patch) searches fixed-width encoded leaf keys directly and updates fitting, fixed-width, reference-free key/value slots without reconstructing the ordinary decoded leaf model. Empty fixed values qualify, covering Set. Splits, insufficient payload capacity and unsupported value/key layouts use the ordinary path. The measured scalar workloads do not establish performance for variable-width or reference-bearing values; persisted formats and committed memory metrics are unchanged.

Coverage is the complete Map, Set and NodeStore catalogs at **100 / 10,000 / 100,000**, both placements: **18 cohorts / 1,098 cases / one candidate trial**, compared with the median of three control trials. Candidate repeatability remains unestablished/null. This is an affected-family screen, not the final 13-family qualification. Runner, timed fixtures, protocol, catalogs and PocketIC inputs are matched.

| Family | Body improved / unchanged / regressed | Inner improved / unchanged / regressed |
|---|---:|---:|
| Map | 168 / 306 / 78 | 168 / 306 / 78 |
| Set | 150 / 180 / 30 | 150 / 180 / 30 |
| NodeStore | 76 / 102 / 8 | 76 / 102 / 8 |

Absolute instructions follow. `put_new_single` inserts one absent key; `put_existing_single` overwrites one existing value. Batch32 workloads process 32 keys within one update. The bounded union processes 200,000 keys across **196 separate updates**; full retain visits 100,000 entries across **98 updates**. These totals are not single time-sliced updates. Negative changes are improvements.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| map | retained | 100 | `get_hit_single` | 1 | 101,051 → 100,735 (-0.3127%) | 15,777 → 15,461 (-2.0029%) |
| map | stable | 100 | `get_hit_single` | 1 | 190,866 → 190,550 (-0.1656%) | 105,253 → 104,937 (-0.3002%) |
| map | retained | 100 | `put_new_single` | 1 | 210,450 → 189,036 (-10.1753%) | 124,676 → 103,262 (-17.1757%) |
| map | stable | 100 | `put_new_single` | 1 | 380,131 → 358,717 (-5.6333%) | 294,018 → 272,604 (-7.2832%) |
| map | retained | 100 | `put_existing_single` | 1 | 206,910 → 187,230 (-9.5114%) | 121,136 → 101,456 (-16.2462%) |
| map | stable | 100 | `put_existing_single` | 1 | 376,591 → 356,911 (-5.2258%) | 290,478 → 270,798 (-6.7750%) |
| map | retained | 10,000 | `get_hit_single` | 1 | 425,676 → 421,828 (-0.9040%) | 340,402 → 336,554 (-1.1304%) |
| map | stable | 10,000 | `get_hit_single` | 1 | 198,975 → 195,127 (-1.9339%) | 113,362 → 109,514 (-3.3944%) |
| map | retained | 10,000 | `put_new_single` | 1 | 697,199 → 672,463 (-3.5479%) | 611,425 → 586,689 (-4.0456%) |
| map | stable | 10,000 | `put_new_single` | 1 | 630,349 → 605,613 (-3.9242%) | 544,236 → 519,500 (-4.5451%) |
| map | retained | 10,000 | `put_existing_single` | 1 | 690,360 → 669,959 (-2.9551%) | 604,586 → 584,185 (-3.3744%) |
| map | stable | 10,000 | `put_existing_single` | 1 | 623,510 → 603,109 (-3.2720%) | 537,397 → 516,996 (-3.7963%) |
| map | retained | 100,000 | `get_hit_single` | 1 | 431,719 → 422,088 (-2.2308%) | 346,445 → 336,814 (-2.7800%) |
| map | stable | 100,000 | `get_hit_single` | 1 | 205,018 → 195,387 (-4.6976%) | 119,405 → 109,774 (-8.0658%) |
| map | retained | 100,000 | `put_new_single` | 1 | 691,762 → 672,098 (-2.8426%) | 605,988 → 586,324 (-3.2449%) |
| map | stable | 100,000 | `put_new_single` | 1 | 624,912 → 605,248 (-3.1467%) | 538,799 → 519,135 (-3.6496%) |
| map | retained | 100,000 | `put_existing_single` | 1 | 706,208 → 670,717 (-5.0256%) | 620,434 → 584,943 (-5.7204%) |
| map | stable | 100,000 | `put_existing_single` | 1 | 639,358 → 603,867 (-5.5510%) | 553,245 → 517,754 (-6.4151%) |
| set | retained | 100,000 | `get-hit-32` | 1 | 537,645 → 405,785 (-24.5255%) | 452,516 → 320,656 (-29.1393%) |
| set | stable | 100,000 | `get-hit-32` | 1 | 1,038,527 → 906,667 (-12.6968%) | 953,048 → 821,188 (-13.8356%) |
| set | retained | 100,000 | `try-extend-existing-32` | 1 | 2,132,795 → 988,820 (-53.6374%) | 2,047,021 → 903,046 (-55.8849%) |
| set | stable | 100,000 | `try-extend-existing-32` | 1 | 2,630,102 → 1,486,127 (-43.4955%) | 2,543,989 → 1,400,014 (-44.9678%) |
| set | retained | 100,000 | `union-half-overlap-bounded` | 196 | 9,811,663,420 → 4,160,041,256 (-57.6011%) | 9,794,851,716 → 4,143,229,552 (-57.6999%) |
| set | stable | 100,000 | `union-half-overlap-bounded` | 196 | 11,711,792,041 → 6,060,169,877 (-48.2558%) | 11,694,913,893 → 6,043,291,729 (-48.3255%) |
| node-store | retained | 10,000 | `insert-single` | 1 | 864,054 → 865,304 (+0.1447%) | 777,601 → 778,851 (+0.1608%) |
| node-store | stable | 10,000 | `insert-single` | 1 | 952,797 → 954,047 (+0.1312%) | 866,138 → 867,388 (+0.1443%) |
| node-store | retained | 100,000 | `insert-single` | 1 | 854,492 → 855,742 (+0.1463%) | 768,059 → 769,309 (+0.1627%) |
| node-store | stable | 100,000 | `insert-single` | 1 | 947,919 → 949,169 (+0.1319%) | 861,126 → 862,376 (+0.1452%) |
| node-store | retained | 100,000 | `get-single` | 1 | 422,620 → 422,687 (+0.0159%) | 337,133 → 337,200 (+0.0199%) |
| node-store | stable | 100,000 | `get-single` | 1 | 196,097 → 196,164 (+0.0342%) | 110,253 → 110,320 (+0.0608%) |
| node-store | retained | 100,000 | `insert-batch` | 1 | 2,535,885 → 1,591,316 (-37.2481%) | 2,449,804 → 1,505,235 (-38.5569%) |
| node-store | stable | 100,000 | `insert-batch` | 1 | 2,947,181 → 2,070,884 (-29.7334%) | 2,860,868 → 1,984,571 (-30.6305%) |
| map | retained | 100,000 | `retain_all_bounded1024` | 98 | 5,881,143,705 → 5,882,993,705 (+0.0315%) | 5,872,737,853 → 5,874,587,853 (+0.0315%) |
| map | stable | 100,000 | `retain_all_bounded1024` | 98 | 6,659,175,360 → 6,661,025,360 (+0.0278%) | 6,650,736,286 → 6,652,586,286 (+0.0278%) |

The strongest relative gain is retained 100-entry Set `try-extend-existing-32`: **−877,111 instructions / −63.7243% body / −67.9516% inner**. The largest absolute saving is retained 100,000-entry bounded Set union: **−5,651,622,164 instructions** in each interval. These are distinct operations, not single-insert gains. All six Map full-iteration controls are unchanged; population improves at every tested size/placement, while other operations have mixed results.

All eight NodeStore residuals are explicit: single insertion at **10,000 and 100,000 adds 1,250 instructions**, and single get/contains at **100,000 adds 67**, in both placements and intervals. The largest relative residual is retained 100,000-entry NodeStore insertion, **+0.14629% body / +0.16275% inner**. NodeStore insert32 improves at those sizes despite its single-insert cost. The largest absolute residual is 100,000-entry Map and Set full retain, **+1,850,000 instructions** per placement in each interval across 98 calls. [All 116 body-or-inner residuals](comparison/regressions.csv) and [all 1,098 instruction rows](comparison/instructions.csv) retain exact cases, sizes, placements and absolute counts.

All **65,880 operation-memory rows** and **360 population-memory rows** are unchanged, with no unavailable, added or removed metrics. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters. Overlapping allocation views must not be summed; committed before/after and maximum-observed message-boundary snapshots do not measure temporary decoding allocations, intramessage peak memory or dirty pages.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads run inside updates with immutable Store access, not actual queries. Standalone gains cannot be added to other candidates' gains, and differing collection fixtures are not a direct algorithm ranking.

This report uses the already-published comparison without rerunning it or the benchmarks. The strict receipt binds **417 archived source inputs**, six actual Wasms, compiler closure, 18 shard receipts and cleanup; the source guard closed after execution. [Native validation](native.log) records **64 passing executions**, including three packed-leaf tests, plus existing navigation, slot, bulk, branch and NodeStore coverage. Final combined three-trial and IC qualification remain separate.

Evidence: [candidate identity](candidate.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-054332/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-045958/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round6-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `7058daefe3730893e638d62afee9e21b19a3f0ae3604f5a4f8a33cd7e33a4fa9` |
| [api.json.gz](../../../../bench/results/2026-10-17-045958/merged/api.json.gz) | `36c5737601b58cb4a3c3b773723c9018d09c69ef7205d0a5d95581f77ee4568e` |
| [api.json.gz](../../../../bench/results/2026-10-17-054332/merged/api.json.gz) | `444750db4da9b25a5d99b69297a79f07b5dadcc3678752f2409cf061a15c91d6` |
| [candidate.json](candidate.json) | `61bffcc3e64dd13c72108d79ce7c3cd912c979369cea4957b6836cb2173b4d34` |
| [completed.json](completed.json) | `2f82cd03a8b92e90debcab8c74e5965f970d849b2f61568426fd96273648d6a3` |
| [candidate.patch](candidate.patch) | `56ae3c3a3736a637c05ef98e2df8a032c5873490f1a34c613d219263681d3f1d` |
| [summary.json](comparison/summary.json) | `a7c12ccaf7dd8d85b3b14007254920923b3b6dd1d9b3e816fd01512761d63702` |
| [instructions.csv](comparison/instructions.csv) | `0b7831ff1bc959407036a8c2f0fddc8c14fb7562e9033c506e29481b3714d881` |
| [regressions.csv](comparison/regressions.csv) | `235486be4eef77ffb57579509ba72b1a712dd847ffff31060670da24f5654745` |
| [population-memory.csv](comparison/population-memory.csv) | `8c26c0dc6509b33119fbfc5d5d90e6ba693fc689afb894f99c0f425bb0390fe7` |
| [operation-memory.csv](comparison/operation-memory.csv) | `0b3498e2d227a2a5ba89a566ae997e36bc5e5d56c75bd0daaab00795db79e7f7` |
| [native.log](native.log) | `196aa078d75d85a94781ae0af41306ee3dff750bd2ec1b47af2698bd92f04aa5` |
