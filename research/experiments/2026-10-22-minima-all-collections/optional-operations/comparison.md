# Supplementary operations: old 9ede fixture vs A + optional Bloom/Cuckoo + fixed-node refinement

37 complete primary rows × 32 fresh committed calls per version. Every business result/work count matches. Preparation, verification and Drop are included for temporary rows. No subtraction. Both artifacts use the identical pinned host and public Wire interface.

Primary timing/page/work qualification: PASS. Six diagnostic profiles pass all strict completeness checks and have zero observer delta. Full profile attribution is PARTIAL; rejected traces remain preserved. This is not a full-profile suite PASS.

| Row | Before instructions | After instructions | Change | Heap fee change | Temporary blocks before → after |
| --- | ---: | ---: | ---: | ---: | ---: |
| slot-get-many-repeat-32 | 838277.375 | 756270.375 | -9.78% | 0 | — |
| slot-get-many-repeat-128 | 903988.375 | 793473.375 | -12.23% | 0 | — |
| slot-get-many-neighbor-32 | 841310.375 | 757623.46875 | -9.95% | 0 | — |
| slot-get-many-neighbor-128 | 908653.375 | 799066.84375 | -12.06% | 0 | — |
| slot-get-many-distant-32 | 758890.375 | 776378.71875 | +2.30% | 0 | — |
| slot-get-many-distant-128 | 826473.375 | 883902.53125 | +6.95% | 0 | — |
| prefix-many-ranges-repeat-32 | 907573.375 | 763628.75 | -15.86% | 0 | — |
| prefix-many-ranges-repeat-128 | 1032708.375 | 812220.75 | -21.35% | 0 | — |
| prefix-many-ranges-neighbor-32 | 908106.375 | 765760.71875 | -15.67% | 0 | — |
| prefix-many-ranges-neighbor-128 | 1034873.375 | 858112.625 | -17.08% | 0 | — |
| prefix-many-ranges-distant-32 | 1233065.40625 | 795418.375 | -35.49% | 0 | — |
| prefix-many-ranges-distant-128 | 1939484.84375 | 981522.65625 | -49.39% | 0 | — |
| vec-extend-build-verify-drop-32 | 1167803.375 | 1146038.375 | -1.86% | 0 | [1] → [1] |
| vec-extend-build-verify-drop-1024 | 2395809.375 | 1664215.375 | -30.54% | 0 | [1] → [1] |
| vec-build-set-slice-verify-drop-32 | 1183807.375 | 1166979.375 | -1.42% | 0 | [1] → [1] |
| vec-build-set-slice-verify-drop-1024 | 2907883.375 | 2342851.375 | -19.43% | 0 | [1] → [1] |
| bloom-split256-build-verify-drop-32 | 1194047.125 | 1183168.3125 | -0.91% | 0 | [1] → [1] |
| bloom-split256-build-verify-drop-4096 | 9970694.5 | 7371183.09375 | -26.07% | 160000 | [1] → [1] |
| bloom-split256-build-verify-drop-4097 | 9972802.5 | 7373227.09375 | -26.07% | 160000 | [1] → [1] |
| hll-p8-build-observe-merge-estimate-verify-drop-1 | 1415734.375 | 1392153.375 | -1.67% | 0 | [2] → [2] |
| hll-p8-build-observe-merge-estimate-verify-drop-32 | 1454576.53125 | 1425853.71875 | -1.97% | 0 | [2] → [2] |
| hll-p12-build-observe-merge-estimate-verify-drop-1 | 1803594.375 | 1768034.375 | -1.97% | 0 | [2] → [2] |
| hll-p12-build-observe-merge-estimate-verify-drop-32 | 1844111.28125 | 1807020.28125 | -2.01% | 0 | [2] → [2] |
| countmin-build-sparsemerge-verify-drop-32 | 2508320.875 | 2174306.875 | -13.32% | 0 | [2] → [2] |
| countmin-build-sparsemerge-verify-drop-512 | 5732394.875 | 4834380.875 | -15.67% | 0 | [2] → [2] |
| cuckoo-buckets128-build-insert-full-verify-drop-192 | 1868791.8125 | 1776331.375 | -4.95% | 0 | [1] → [1] |
| cuckoo-buckets128-build-insert-full-verify-drop-480 | 3805003.25 | 3116526.8125 | -18.09% | 0 | [1] → [1] |
| cuckoo-buckets128-build-insert-full-verify-drop-640 | 19955732.3125 | 9909583.65625 | -50.34% | 0 | [1] → [1] |
| frozen-map-build-verify-drop-128 | 2345682.78125 | 2326939.78125 | -0.80% | 0 | [1] → [1] |
| frozen-map-build-verify-drop-2048 | 13940518.6875 | 13647215.6875 | -2.10% | 0 | [1] → [1] |
| frozen-map-build-verify-drop-8192 | 52503816.25 | 51330089.25 | -2.24% | 0 | [3] → [3] |
| frozen-set-build-verify-drop-128 | 2366987.21875 | 2343879.21875 | -0.98% | 0 | [1] → [1] |
| frozen-set-build-verify-drop-2048 | 13749704.375 | 13406626.375 | -2.50% | 0 | [1] → [1] |
| frozen-set-build-verify-drop-8192 | 51412295 | 49889516 | -2.96% | -160000 | [2] → [2] |
| frozen-sorted-build-verify-drop-128 | 1839425.375 | 1826157.375 | -0.72% | 0 | [1] → [1] |
| frozen-sorted-build-verify-drop-2048 | 22838416.375 | 22619713.375 | -0.96% | 0 | [1] → [1] |
| frozen-sorted-build-verify-drop-8192 | 88989776.375 | 88267743.375 | -0.81% | 0 | [3] → [3] |

SlotArena grouping improves repeated/neighboring requests but regresses distant reads at both measured counts. Prefix grouping improves all measured patterns. Bloom construction across the 4096-key chunk boundary and Cuckoo high occupancy/Full improve when all preparation and verification are included. Frozen builders improve at every measured size. These are complete endpoint comparisons against the old 9ede source, not isolated estimates of optional patch contributions.

| Complete diagnostic | Stable calls before → after | Stable payload bytes before → after | Direct/native reads before → after | Heap charges before → after | Native stable charges before → after |
| --- | ---: | ---: | ---: | ---: | ---: |
| slot-get-many-neighbor-32 | 32 → 1 | 768 → 768 | 1/31 → 1/0 | 720000 → 720000 | 80000 → 0 |
| prefix-many-ranges-neighbor-32 | 64 → 2 | 512 → 512 | 2/62 → 2/0 | 720000 → 720000 | 160000 → 0 |
| vec-extend-build-verify-drop-32 | 80 → 49 | 66048 → 66048 | 0/32 → 0/32 | 880000 → 880000 | 160000 → 160000 |
| vec-build-set-slice-verify-drop-32 | 112 → 81 | 66304 → 66304 | 0/32 → 0/32 | 880000 → 880000 | 160000 → 160000 |
| bloom-split256-build-verify-drop-32 | 112 → 50 | 68608 → 74176 | 0/64 → 0/32 | 880000 → 880000 | 160000 → 160000 |
| hll-p8-build-observe-merge-estimate-verify-drop-32 | 101 → 99 | 151616 → 132151 | 0/36 → 0/34 | 880000 → 880000 | 320000 → 320000 |

Stable payload bytes use the exact pinned rule (20 + nonempty byte length); read/write payloads are combined. API replacement fees, direct/native path decisions, heap fees and native stable fees are kept separate in comparison.json. Do not extrapolate these six ledgers to unprofiled operations or larger counts.

Unqualified profile attribution:

- HLL P12 construction/merge/estimate count32 and count1: stack detail truncation in both sources
- Count-Min construction/sparsemerge count32: stack detail truncation in both sources
- FrozenMap build128: trace truncation in both sources
- FrozenSet/Sorted builders and Cuckoo640 full profile: not reached after preserved observer failures

The initial guard failure occurred before server creation. The subsequent 37-row runs stopped only after all primary windows completed, at strict HLL P12 stack attribution checks. Separate smaller diagnostics also preserved observer-limit failures. No failed trace was cleared or represented as complete. End-of-suite capacity inspection was not reached in these rejected runs; before-inspections, each temporary owner block count, restored live layout assertions and per-window heap regions remain available. Both owned servers shut down cleanly.
