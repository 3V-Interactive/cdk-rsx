# Supplementary operations: old 9ede fixture vs final Main

37 complete primary rows × 32 fresh committed calls per version. Every business result/work count matches. Preparation, verification and Drop are included for temporary rows. No subtraction. Both versions use identical primary row recipes, oracles, count/start series and public Wire interface; final Main uses the corrected production descriptor guard and six bounded diagnostics.

Primary timing/page/work qualification: PASS. Six matched diagnostic profiles pass all strict completeness checks and have zero observer delta. Final Main production runner PASS includes all 37 primary rows and those six diagnostics. Other operations have no default stack/API attribution; historical rejected probes remain preserved.

| Row | Before instructions | After instructions | Change | Heap fee change | Temporary blocks before → after |
| --- | ---: | ---: | ---: | ---: | ---: |
| slot-get-many-repeat-32 | 838277.375 | 756253.375 | -9.78% | 0 | — |
| slot-get-many-repeat-128 | 903988.375 | 793456.375 | -12.23% | 0 | — |
| slot-get-many-neighbor-32 | 841310.375 | 757604.28125 | -9.95% | 0 | — |
| slot-get-many-neighbor-128 | 908653.375 | 799038.28125 | -12.06% | 0 | — |
| slot-get-many-distant-32 | 758890.375 | 775920.15625 | +2.24% | 0 | — |
| slot-get-many-distant-128 | 826473.375 | 882063.03125 | +6.73% | 0 | — |
| prefix-many-ranges-repeat-32 | 907573.375 | 763587.375 | -15.86% | 0 | — |
| prefix-many-ranges-repeat-128 | 1032708.375 | 812179.375 | -21.35% | 0 | — |
| prefix-many-ranges-neighbor-32 | 908106.375 | 765715.59375 | -15.68% | 0 | — |
| prefix-many-ranges-neighbor-128 | 1034873.375 | 858060 | -17.09% | 0 | — |
| prefix-many-ranges-distant-32 | 1233065.40625 | 794330.125 | -35.58% | 0 | — |
| prefix-many-ranges-distant-128 | 1939484.84375 | 978342.53125 | -49.56% | 0 | — |
| vec-extend-build-verify-drop-32 | 1167803.375 | 984579.375 | -15.69% | -160000 | [1] → [1] |
| vec-extend-build-verify-drop-1024 | 2395809.375 | 1482896.375 | -38.10% | -160000 | [1] → [1] |
| vec-build-set-slice-verify-drop-32 | 1183807.375 | 1004942.375 | -15.11% | -160000 | [1] → [1] |
| vec-build-set-slice-verify-drop-1024 | 2907883.375 | 2143098.375 | -26.30% | -160000 | [1] → [1] |
| bloom-split256-build-verify-drop-32 | 1194047.125 | 1023536.3125 | -14.28% | -160000 | [1] → [1] |
| bloom-split256-build-verify-drop-4096 | 9970694.5 | 7130271.09375 | -28.49% | 0 | [1] → [1] |
| bloom-split256-build-verify-drop-4097 | 9972802.5 | 7132251.09375 | -28.48% | 0 | [1] → [1] |
| hll-p8-build-observe-merge-estimate-verify-drop-1 | 1415734.375 | 1232638.375 | -12.93% | -160000 | [2] → [2] |
| hll-p8-build-observe-merge-estimate-verify-drop-32 | 1454576.53125 | 1265061.09375 | -13.03% | -160000 | [2] → [2] |
| hll-p12-build-observe-merge-estimate-verify-drop-1 | 1803594.375 | 1608507.375 | -10.82% | -160000 | [2] → [2] |
| hll-p12-build-observe-merge-estimate-verify-drop-32 | 1844111.28125 | 1646191.90625 | -10.73% | -160000 | [2] → [2] |
| countmin-build-sparsemerge-verify-drop-32 | 2508320.875 | 2006573.875 | -20.00% | -160000 | [2] → [2] |
| countmin-build-sparsemerge-verify-drop-512 | 5732394.875 | 4551447.875 | -20.60% | -160000 | [2] → [2] |
| cuckoo-buckets128-build-insert-full-verify-drop-192 | 1868791.8125 | 1604665.875 | -14.13% | -160000 | [1] → [1] |
| cuckoo-buckets128-build-insert-full-verify-drop-480 | 3805003.25 | 2921020.6875 | -23.23% | -160000 | [1] → [1] |
| cuckoo-buckets128-build-insert-full-verify-drop-640 | 19955732.3125 | 9540563.78125 | -52.19% | -160000 | [1] → [1] |
| frozen-map-build-verify-drop-128 | 2345682.78125 | 2166677.78125 | -7.63% | -160000 | [1] → [1] |
| frozen-map-build-verify-drop-2048 | 13940518.6875 | 13488873.6875 | -3.24% | -160000 | [1] → [1] |
| frozen-map-build-verify-drop-8192 | 52503816.25 | 51176739.25 | -2.53% | -160000 | [3] → [3] |
| frozen-set-build-verify-drop-128 | 2366987.21875 | 2174919.21875 | -8.11% | -160000 | [1] → [1] |
| frozen-set-build-verify-drop-2048 | 13749704.375 | 13109026.375 | -4.66% | -160000 | [1] → [1] |
| frozen-set-build-verify-drop-8192 | 51412295 | 49179692 | -4.34% | -320000 | [2] → [2] |
| frozen-sorted-build-verify-drop-128 | 1839425.375 | 1662286.375 | -9.63% | -160000 | [1] → [1] |
| frozen-sorted-build-verify-drop-2048 | 22838416.375 | 22281850.375 | -2.44% | -160000 | [1] → [1] |
| frozen-sorted-build-verify-drop-8192 | 88989776.375 | 87250438.375 | -1.95% | -160000 | [3] → [3] |

SlotArena grouping improves repeated/neighboring requests but regresses distant reads at both measured counts. Prefix grouping improves all measured patterns. Bloom construction across the 4096-key chunk boundary and Cuckoo high occupancy/Full improve when all preparation and verification are included. Frozen builders improve at every measured size. These complete endpoint comparisons include the final Main allocator/collection changes and are not isolated estimates of optional patch contributions. The earlier A optional-source comparison is retained separately for selection evidence.

| Complete diagnostic | Stable calls before → after | Stable payload bytes before → after | Direct/native reads before → after | Heap charges before → after | Native stable charges before → after |
| --- | ---: | ---: | ---: | ---: | ---: |
| slot-get-many-neighbor-32 | 32 → 1 | 768 → 768 | 1/31 → 1/0 | 720000 → 720000 | 80000 → 0 |
| prefix-many-ranges-neighbor-32 | 64 → 2 | 512 → 512 | 2/62 → 2/0 | 720000 → 720000 | 160000 → 0 |
| vec-extend-build-verify-drop-32 | 80 → 49 | 66048 → 66048 | 0/32 → 0/32 | 880000 → 720000 | 160000 → 160000 |
| vec-build-set-slice-verify-drop-32 | 112 → 81 | 66304 → 66304 | 0/32 → 0/32 | 880000 → 720000 | 160000 → 160000 |
| bloom-split256-build-verify-drop-32 | 112 → 50 | 68608 → 74176 | 0/64 → 0/32 | 880000 → 720000 | 160000 → 160000 |
| hll-p8-build-observe-merge-estimate-verify-drop-32 | 101 → 99 | 151616 → 132151 | 0/36 → 0/34 | 880000 → 720000 | 320000 → 320000 |

Stable payload bytes use the exact pinned rule (20 + nonempty byte length); read/write payloads are combined. API replacement fees, direct/native path decisions, heap fees and native stable fees are kept separate in comparison.json. Do not extrapolate these six ledgers to unprofiled operations or larger counts.

Unqualified profile attribution:

- P12 HLL, Count-Min, frozen builders and full Cuckoo have no default final-Main profile attribution
- Historical old/A probes preserved P12 and CMS stack-detail limits and FrozenMap trace truncation

Old primary windows are reused by exact hashes. The initial old/A 37-row runs stopped only after primary timing completion at strict profile limits; none of those failed traces was cleared or represented as complete. Final Main completes its production runner with the six bounded profiles and before/after capacity inspections. Old end-of-suite capacity inspection is unavailable from the rejected historical run. Per-call temporary block counts, restored live-layout checks and complete per-window heap regions are retained. Both timing servers shut down cleanly.
