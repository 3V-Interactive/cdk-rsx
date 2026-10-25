# Minima optimization — 22 October 2026

Matched actual-canister results now cover **all 26 collection families**. This report uses the final Main artifacts, the matched old control, and a separate checkpoint comparison. It does not turn mixed populations or scenario counts into application throughput. Every named scenario retains complete endpoint instructions, separate body/page metrics and exact work/results.

[Exact generated data](optimization-2026-10-22.json), [core/sketch functions](../../experiments/2026-10-22-minima-all-collections/main-to-matched-control/functions.csv), [checkpoint comparison](../../experiments/2026-10-22-minima-all-collections/main-to-checkpoint/functions.csv), [all labelled paper controls](../../experiments/2026-10-22-minima-all-collections/main-papers/functions.csv), and [supplementary operations](../../experiments/2026-10-22-minima-all-collections/main-operations/functions.csv) preserve every row. The [experiment](../../experiments/2026-10-22-minima-all-collections/README.md) retains selection and rejected cohorts. The final source combines the first pass with this pass; comparison with the original is not a measurement of this pass alone.

## Per-family coverage and representative complete costs

Core/sketch populations are 100,000; the paper population is 2,048. Each row uses 32 fresh calls after warmup. The representative rule uses distant scalar batches for fixed indexes, 100-key 50%-miss filter-only checks, or the named estimate/query/progress case. Bloom’s representative includes exact-set followups at 99% misses. Rateless count is a progress budget. Lower/equal/higher counts cover all measured family scenarios across the linked lanes, including supplementary cases; they are not an API inventory.

| Family | Second-pass change layer | Representative row | Old mean | Main mean | Change | Measured lower/equal/higher |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| FixedVec | Slice/grouped access + shared engine | fixed-vec-distant-32-scalar | 913,230.375 | 751,329.375 | -17.7284% | 17/0/0 |
| SlotArena | Grouped access + shared engine | slot-arena-distant-32-scalar | 918,888.375 | 837,176.812 | -8.8924% | 11/0/2 |
| BitmapSet | Access/write paths + shared engine | bitmap-distant-32-scalar | 920,044.375 | 838,015.375 | -8.9158% | 12/0/0 |
| FrozenHashMap | Builder/access paths + shared engine/hash | frozen-hash-distant-32-scalar | 1,141,148.406 | 1,059,220.781 | -7.1794% | 11/0/0 |
| FrozenSortedMap | Builder spans + shared engine | frozen-sorted-distant-32-scalar | 1,449,676.375 | 1,362,290.25 | -6.0280% | 14/0/0 |
| FrozenHashSet | Builder/access paths + shared engine/hash | frozen-hash-set-distant-32-scalar | 1,306,580.219 | 1,142,279.219 | -12.5749% | 17/0/0 |
| FrozenPrefixSums | New grouped API + shared engine | prefix-sums-distant-32-scalar | 1,393,063.406 | 1,309,043.281 | -6.0313% | 12/0/0 |
| BlockedBloomFilter | Grouped construction + shared engine/hash | bloom-99miss-100-scalar | 1,154,502.312 | 1,060,267.844 | -8.1623% | 75/0/0 |
| MinimaHll | Fresh/partial spans + shared engine/hash | hll-p12-estimate | 950,269 | 870,184 | -8.4276% | 31/0/0 |
| CountMinSketch | Early-zero/sparse paths + shared engine/hash | count-min-100-50miss-scalar-only | 1,061,738.188 | 1,005,036.188 | -5.3405% | 26/0/0 |
| BlockedCountingBloom | Packed staging + shared engine/hash | counting-100-50miss-scalar-only | 1,506,684.219 | 1,493,175.344 | -0.8966% | 32/0/0 |
| CuckooFilter | Bounded search implementation + shared engine/hash | cuckoo-100-50miss-scalar-only | 1,210,975.656 | 1,182,233.781 | -2.3734% | 19/0/0 |
| FrozenBinaryFuse | Construction prefix + shared engine/hash | binary-fuse-100-50miss-scalar-only | 1,268,218.125 | 1,240,516.125 | -2.1843% | 24/0/0 |
| FrozenRibbon | Prepared multi-seed hash + shared engine | ribbon-query-32 | 908,575.312 | 897,286.312 | -1.2425% | 3/0/0 |
| RatelessIBLT | Sibling access/append + shared engine/hash | rateless-progress-32 | 1,131,791.75 | 1,063,901.688 | -5.9985% | 2/0/0 |
| MementoFilter | Shared engine/hash; first-pass range paths | memento-point-32 | 5,264,311.781 | 1,626,574.469 | -69.1019% | 3/0/0 |
| SetSketch | Shared engine/hash; first-pass estimator paths | set-sketch-estimate | 975,134.562 | 970,872.562 | -0.4371% | 3/0/0 |
| BreadcrumbFilter | Shared engine/hash; source unchanged | breadcrumb-point-32 | 947,360.844 | 857,841.5 | -9.4493% | 3/0/0 |
| QSketch | Shared engine/hash; first-pass estimator paths | qsketch-estimate | 1,900,092.562 | 965,984.562 | -49.1612% | 2/0/0 |
| OmniSketch | Prepared hashes/access + shared engine | omni-sketch-conjunction-32 | 3,561,350.438 | 1,982,999.219 | -44.3189% | 3/0/0 |
| DDSketch | Shared quantile scan + shared engine | ddsketch-query-32 | 1,376,093.125 | 787,827.156 | -42.7490% | 2/0/0 |
| ExaLogLog | Grouped observations/spans + shared engine/hash | exaloglog-estimate | 1,416,443.562 | 1,082,461.562 | -23.5789% | 2/0/0 |
| FrozenZor | Shared engine/hash | zor-query-32 | 952,137.406 | 943,146.906 | -0.9442% | 2/0/0 |
| AerisFilter | Shared engine/hash; first-pass range paths | aeris-range-32 | 94,047,039.875 | 2,116,954.125 | -97.7490% | 2/0/0 |
| ExternalGraphSketch | Paired XOR/access + prepared hash/engine | graph-cutset-cut-32 | 6,098,130.062 | 5,362,414.312 | -12.0646% | 3/0/0 |
| FrozenPhobic | Prepared multi-seed hash + shared engine | phobic-query-32 | 859,634.469 | 845,910.469 | -1.5965% | 2/0/0 |

The change layer describes implementation work in this pass, not a causal decomposition of the representative row. Shared engine/hash labels do not imply a bespoke algorithm rewrite; original-to-Main also includes the first accepted pass. Displayed means round to 0.001 instruction; the JSON/CSVs retain exact rational statistics.

The same representatives against checkpoint `dd497158` follow. Their lower/equal/higher counts cover existing functions only; the 37 supplementary cases use the separate old scalar/equivalent-work control.

| Family | Checkpoint mean | Main mean | Change vs checkpoint | Existing lower/equal/higher |
| --- | ---: | ---: | ---: | ---: |
| FixedVec | 831,685.375 | 751,329.375 | -9.6618% | 13/0/0 |
| SlotArena | 837,343.375 | 837,176.812 | -0.0199% | 7/0/0 |
| BitmapSet | 838,531.375 | 838,015.375 | -0.0615% | 5/0/7 |
| FrozenHashMap | 1,059,603.406 | 1,059,220.781 | -0.0361% | 3/0/5 |
| FrozenSortedMap | 1,363,203.375 | 1,362,290.25 | -0.0670% | 9/0/2 |
| FrozenHashSet | 1,225,035.219 | 1,142,279.219 | -6.7554% | 14/0/0 |
| FrozenPrefixSums | 1,310,072.906 | 1,309,043.281 | -0.0786% | 3/0/3 |
| BlockedBloomFilter | 1,069,559.312 | 1,060,267.844 | -0.8687% | 66/0/6 |
| MinimaHll | 861,961 | 870,184 | +0.9540% | 26/0/1 |
| CountMinSketch | 1,042,536.188 | 1,005,036.188 | -3.5970% | 24/0/0 |
| BlockedCountingBloom | 1,501,982.219 | 1,493,175.344 | -0.5864% | 30/0/2 |
| CuckooFilter | 1,203,463.156 | 1,182,233.781 | -1.7640% | 16/0/0 |
| FrozenBinaryFuse | 1,253,616.125 | 1,240,516.125 | -1.0450% | 24/0/0 |
| FrozenRibbon | 902,631.312 | 897,286.312 | -0.5922% | 3/0/0 |
| RatelessIBLT | 1,110,583.219 | 1,063,901.688 | -4.2033% | 2/0/0 |
| MementoFilter | 1,627,920.969 | 1,626,574.469 | -0.0827% | 3/0/0 |
| SetSketch | 970,903.562 | 970,872.562 | -0.0032% | 3/0/0 |
| BreadcrumbFilter | 860,783.5 | 857,841.5 | -0.3418% | 3/0/0 |
| QSketch | 966,013.562 | 965,984.562 | -0.0030% | 2/0/0 |
| OmniSketch | 3,538,888.438 | 1,982,999.219 | -43.9655% | 3/0/0 |
| DDSketch | 1,370,401.125 | 787,827.156 | -42.5112% | 1/0/1 |
| ExaLogLog | 1,087,131.562 | 1,082,461.562 | -0.4296% | 2/0/0 |
| FrozenZor | 946,095.406 | 943,146.906 | -0.3116% | 2/0/0 |
| AerisFilter | 2,118,298.125 | 2,116,954.125 | -0.0634% | 2/0/0 |
| ExternalGraphSketch | 6,020,032.938 | 5,362,414.312 | -10.9238% | 3/0/0 |
| FrozenPhobic | 853,910.469 | 845,910.469 | -0.9369% | 2/0/0 |

The fixed 32-scenario paper-matrix instruction sum is **6,028,095,398 → 1,436,280,997 (-76.1736%)**; checkpoint is **1,559,264,311 → 1,436,280,997 (-7.8873%)**. Each sum weights the recorded case series equally and is dominated by particular cases such as Aeris range. It is a matrix sum, not a workload frequency model, a combined 26-family aggregate or application throughput.

Frozen Map/Set/Sorted construction is timed separately below. Other static builders, prefix construction, bitmap mutation and APIs not listed in each family’s JSON coverage remain setup/native correctness work. The 26-family table does not claim every API, key width, tree height, precision or error regime is timed.

## Supplementary APIs, construction and slow paths

The same bounded guest API/data/count/result oracle is used on both sides. Missing old slice/grouped APIs use explicit scalar loops only in the old benchmark fixture. Caller preparation, sorting, allocation, verification and Drop are charged inside the temporary exercise endpoint. Every temporary owner retires before return; the live layout is checked after every row. Frozen builders use the same unique rotated unsorted runs. Cuckoo attempts every key, checks unchanged length on Full, and verifies positive membership for every admitted key. Native/fault tests separately check payload immutability on rejected insertion.

| Complete operation | Old mean | Main mean | Change | Heap fee change | Temporary blocks old → Main |
| --- | ---: | ---: | ---: | ---: | ---: |
| slot-get-many-repeat-32 | 838,277.375 | 756,253.375 | -9.78% | 0 | — |
| slot-get-many-repeat-128 | 903,988.375 | 793,456.375 | -12.23% | 0 | — |
| slot-get-many-neighbor-32 | 841,310.375 | 757,604.281 | -9.95% | 0 | — |
| slot-get-many-neighbor-128 | 908,653.375 | 799,038.281 | -12.06% | 0 | — |
| slot-get-many-distant-32 | 758,890.375 | 775,920.156 | +2.24% | 0 | — |
| slot-get-many-distant-128 | 826,473.375 | 882,063.031 | +6.73% | 0 | — |
| prefix-many-ranges-repeat-32 | 907,573.375 | 763,587.375 | -15.86% | 0 | — |
| prefix-many-ranges-repeat-128 | 1,032,708.375 | 812,179.375 | -21.35% | 0 | — |
| prefix-many-ranges-neighbor-32 | 908,106.375 | 765,715.594 | -15.68% | 0 | — |
| prefix-many-ranges-neighbor-128 | 1,034,873.375 | 858,060 | -17.09% | 0 | — |
| prefix-many-ranges-distant-32 | 1,233,065.406 | 794,330.125 | -35.58% | 0 | — |
| prefix-many-ranges-distant-128 | 1,939,484.844 | 978,342.531 | -49.56% | 0 | — |
| vec-extend-build-verify-drop-32 | 1,167,803.375 | 984,579.375 | -15.69% | -160,000 | [1] → [1] |
| vec-extend-build-verify-drop-1024 | 2,395,809.375 | 1,482,896.375 | -38.10% | -160,000 | [1] → [1] |
| vec-build-set-slice-verify-drop-32 | 1,183,807.375 | 1,004,942.375 | -15.11% | -160,000 | [1] → [1] |
| vec-build-set-slice-verify-drop-1024 | 2,907,883.375 | 2,143,098.375 | -26.30% | -160,000 | [1] → [1] |
| bloom-split256-build-verify-drop-32 | 1,194,047.125 | 1,023,536.312 | -14.28% | -160,000 | [1] → [1] |
| bloom-split256-build-verify-drop-4096 | 9,970,694.5 | 7,130,271.094 | -28.49% | 0 | [1] → [1] |
| bloom-split256-build-verify-drop-4097 | 9,972,802.5 | 7,132,251.094 | -28.48% | 0 | [1] → [1] |
| hll-p8-build-observe-merge-estimate-verify-drop-1 | 1,415,734.375 | 1,232,638.375 | -12.93% | -160,000 | [2] → [2] |
| hll-p8-build-observe-merge-estimate-verify-drop-32 | 1,454,576.531 | 1,265,061.094 | -13.03% | -160,000 | [2] → [2] |
| hll-p12-build-observe-merge-estimate-verify-drop-1 | 1,803,594.375 | 1,608,507.375 | -10.82% | -160,000 | [2] → [2] |
| hll-p12-build-observe-merge-estimate-verify-drop-32 | 1,844,111.281 | 1,646,191.906 | -10.73% | -160,000 | [2] → [2] |
| countmin-build-sparsemerge-verify-drop-32 | 2,508,320.875 | 2,006,573.875 | -20.00% | -160,000 | [2] → [2] |
| countmin-build-sparsemerge-verify-drop-512 | 5,732,394.875 | 4,551,447.875 | -20.60% | -160,000 | [2] → [2] |
| cuckoo-buckets128-build-insert-full-verify-drop-192 | 1,868,791.812 | 1,604,665.875 | -14.13% | -160,000 | [1] → [1] |
| cuckoo-buckets128-build-insert-full-verify-drop-480 | 3,805,003.25 | 2,921,020.688 | -23.23% | -160,000 | [1] → [1] |
| cuckoo-buckets128-build-insert-full-verify-drop-640 | 19,955,732.312 | 9,540,563.781 | -52.19% | -160,000 | [1] → [1] |
| frozen-map-build-verify-drop-128 | 2,345,682.781 | 2,166,677.781 | -7.63% | -160,000 | [1] → [1] |
| frozen-map-build-verify-drop-2048 | 13,940,518.688 | 13,488,873.688 | -3.24% | -160,000 | [1] → [1] |
| frozen-map-build-verify-drop-8192 | 52,503,816.25 | 51,176,739.25 | -2.53% | -160,000 | [3] → [3] |
| frozen-set-build-verify-drop-128 | 2,366,987.219 | 2,174,919.219 | -8.11% | -160,000 | [1] → [1] |
| frozen-set-build-verify-drop-2048 | 13,749,704.375 | 13,109,026.375 | -4.66% | -160,000 | [1] → [1] |
| frozen-set-build-verify-drop-8192 | 51,412,295 | 49,179,692 | -4.34% | -320,000 | [2] → [2] |
| frozen-sorted-build-verify-drop-128 | 1,839,425.375 | 1,662,286.375 | -9.63% | -160,000 | [1] → [1] |
| frozen-sorted-build-verify-drop-2048 | 22,838,416.375 | 22,281,850.375 | -2.44% | -160,000 | [1] → [1] |
| frozen-sorted-build-verify-drop-8192 | 88,989,776.375 | 87,250,438.375 | -1.95% | -160,000 | [3] → [3] |

Bloom construction and bounded Cuckoo search are retained. Their earlier A-source evidence includes preparation and an extra 160,000 heap charge for large Bloom input, yet improves complete calls; final Main includes the selected allocator refinements too. These are combined-source comparisons, not isolated causal estimates of individual patches.

SlotArena grouping is opt-in: repeated/nearby requests benefit, while distant32/128 regress by about 2.24%/6.73% with unchanged heap fees. Sorting and grouping require enough source-page reuse to repay their work. Scalar access remains the appropriate separate API when that reuse is absent. Prefix grouping improves the recorded patterns.

## Regressions and separate checkpoint denominator

| Denominator | Lane | Row | Complete delta/call | Change |
| --- | --- | --- | ---: | ---: |
| Original matched control | operations | slot-get-many-distant-128 | 55,589.656 | +6.726128% |
| Original matched control | operations | slot-get-many-distant-32 | 17,029.781 | +2.244037% |
| Original matched control | core | hylix-map-repeat-32-scalar | 275 | +0.020138% |
| Original matched control | core | hylix-map-neighbor-32-scalar | 275 | +0.020016% |
| Original matched control | core | hylix-map-distant-32-scalar | 275 | +0.009474% |
| Original matched control | core | hylix-vec-repeat-32-scalar | 275 | +0.022199% |
| Original matched control | core | hylix-vec-neighbor-32-scalar | 275 | +0.022169% |
| Original matched control | core | hylix-vec-distant-32-scalar | 275 | +0.014482% |
| Original matched control | core | hylix-set-repeat-32-scalar | 275 | +0.020211% |
| Original matched control | core | hylix-set-neighbor-32-scalar | 275 | +0.020156% |
| Original matched control | core | hylix-set-distant-32-scalar | 275 | +0.009849% |
| Original matched control | core | hylix-map-repeat-1-scalar | 27 | +0.002240% |
| Checkpoint dd497158 | core | hll-p12-estimate | 8,223 | +0.953987% |
| Checkpoint dd497158 | core | bloom-99miss-100-baseline | 3,273.312 | +0.097286% |
| Checkpoint dd497158 | core | bloom-90miss-100-baseline | 2,790.938 | +0.086538% |
| Checkpoint dd497158 | core | frozen-hash-missing-32-scalar | 1,094.5 | +0.077390% |
| Checkpoint dd497158 | core | frozen-sorted-missing-32-scalar | 828.438 | +0.060834% |
| Checkpoint dd497158 | core | bloom-50miss-100-baseline | 632.125 | +0.022881% |
| Checkpoint dd497158 | core | hylix-map-repeat-32-scalar | 348 | +0.025486% |
| Checkpoint dd497158 | core | hylix-map-neighbor-32-scalar | 348 | +0.025330% |
| Checkpoint dd497158 | core | hylix-map-distant-32-scalar | 348 | +0.011989% |
| Checkpoint dd497158 | core | hylix-vec-repeat-32-scalar | 348 | +0.028093% |
| Checkpoint dd497158 | core | hylix-vec-neighbor-32-scalar | 348 | +0.028055% |
| Checkpoint dd497158 | core | hylix-vec-distant-32-scalar | 348 | +0.018327% |

Every existing Minima core/sketch row improves against the original; its 22 regressions are Hylix control lookups (+19/+27/+275 instructions, at most 0.0222%) in Minima’s virtual-provider context. The two supplementary regressions are the opt-in distant Slot batches. The table shows the twelve largest positive instruction deltas per denominator. Every positive delta remains in the JSON/CSVs; none is hidden by an average. DDS scalar is +8 instructions/call versus checkpoint (+0.001067%), while its original-denominator comparison improves. Original and checkpoint controls are not blended. The paper CSV also labels A/B/E and the historical matched-micro control separately; the canonical and micro original cohorts use the same normal Wasm but differ by four total instructions across the fixed paper matrix.

## APIs, page charges and capacity

The [core/sketch comparison](../../experiments/2026-10-22-minima-all-collections/main-to-matched-control/comparison.json) retains its exact diagnostic labels and source/work proofs. The [26 diagnostic ledgers](../../experiments/2026-10-22-minima-all-collections/main-to-matched-control/profiles-vs-matched-control.json), [diagnostic CSV](../../experiments/2026-10-22-minima-all-collections/main-to-matched-control/profiles-vs-matched-control.csv) and [capacity inspections](../../experiments/2026-10-22-minima-all-collections/main-to-matched-control/capacity-vs-matched-control.json) are retained separately. The [paper scope](../../experiments/2026-10-22-minima-all-collections/main-papers/profile-scope.json) separates 13 reconciled instruction/API/page ledgers from physical stack attribution: Exa alone reaches its stack-detail cap. Unmapped source/inline origins remain unavailable. Paper provider read/write counts and bytes come from separate instrumented `io-counts` companions, exclude allocator/growth/init and are not exhaustive IC API/page counts.

The [operation comparison](../../experiments/2026-10-22-minima-all-collections/main-operations/comparison.json) qualifies six strict matched profiles: neighboring Slot/prefix32, Vec append/set32, Bloom32 and HLL P8-32. Each has zero observer delta and equal saved replies. Its explicitly derived combined stable payload bytes use the pinned wasm64 nonempty replacement rule `20 + length`; per-event names/directional lengths are not reconstructed, and no inference is transferred to other operations. Historical P12/CMS/FrozenMap observer failures remain unqualified and preserved.

The pinned implementation tracks 64KiB heap/native stable charge regions, with first access and first dirty each costing 80,000 instructions. Direct stable-read eligibility checks untouched 4KiB logical source granules. Tracking starts fresh for each new physical execution; DTS suspension resumes the same trackers, while restart starts a new epoch. It does not remove copy/API or destination-heap work. Grouping/copy savings can add scratch regions; complete endpoint totals, stable charges and heap charges must remain separate.

Exclusive payload blocks remain 64KiB; small logical payloads still pay whole blocks. Inline metadata holds the first sixteen physical-page/generation pairs and spills beyond that; it is not an ownership limit. Main operation heap capacity remains 16,842,752B; stable capacity grows 4,259,840→4,456,448B for reusable arena capacity while all temporary owners retire. The historical old operation run did not reach its final inspection; no old final-capacity value is invented. Other lane inspections and per-owner block layouts remain in the linked JSON. Capacity is neither live allocation nor host RSS.

## Exact source, flags and qualification

Five canonical Main Minima artifacts were rebuilt: core normal/reject, paper normal/IO/reject. They use wasm64, pinned nightly-2026-10-15 (rustc 7df81381/LLVM23.1.3), opt3, thin LTO, one codegen unit, panic abort, SIMD128, 1MiB stack and 16,842,752B initial heap. Full debug/source/origin archives remain local with exact hashes/root remaps per artifact; IO/reject flags are separate. PocketIC is 16.1 with SHA256 `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`, with deterministic slicing and ordinary application limits.

| Main variant | Features | Installed Wasm SHA256 |
| --- | --- | --- |
| core | normal | `5055592b1e1de7c277df596e19f689de3786fbb7c7ec9a59cd39eeec6562ef6f` |
| core-reject | reject-contract | `3c50a92ae98b5b40992e6ddccd278f02231972bc08e6fe1d0c19e4e53c207bac` |
| papers | normal | `79602cb7dcba246c8fe2f43b64cd9f21428214953c51fa07c5dd25ade74f89fa` |
| papers-io | io-counts | `3ba0e75fad99a46f246ac40439436b6b81e16fccc5bbfea73d59adc5f1918beb` |
| papers-reject | reject-contract | `0fe8ae5a423755674a350edf0ff5054bd25aba5a854cc9d429fd6b619ba86c24` |

Main manifests record HEAD `dd497158` because the selected code was staged during the builds. Exact source/output manifests and the [formal source proof](../../experiments/2026-10-22-minima-all-collections/main-qualification/source-native-equivalence.json) identify the actual inputs: compiled Rust/Cargo/host code equals selected E `8dd48fb1`; only three package READMEs differ. This is not a claim that HEAD alone identifies the built implementation. The core old control is `3318fc1a` with the original library plus benchmark-only adapters; paper’s canonical original artifact records historical Git `eadeea6b`, not `9ede538d`.

| Gate | Primary rows/calls | Diagnostic pairs | Lifecycle stages |
| --- | ---: | ---: | ---: |
| Core | 159 / 5,088 | 17 | 5 |
| Sketch | 150 / 4,800 | 9 | 4 |
| Paper | 32 / 1,024 | 13 + 32 IO companions | 9 |
| Supplementary | 37 / 1,184 | 6 complete | separate suites |

All final Main gates and independent raw/semantic/source audits pass. Core’s no-op accounts for 32 calls without business replies; 5,056 core business replies are retained. Paper’s 91 traces contain 1,083 committed captured executions; its 13 observer deltas are zero. Native evidence is reused by exact source equality: 317 engine/collection/integration/doctest passes, one existing ignore, one independent operation-model fixture and five paper-fixture tests. Native wall time is not IC performance evidence.

The [RRT proof](../../experiments/2026-10-22-minima-all-collections/main-qualification/rrt-exact-reuse.json) confirms actual installed **and raw** Main Nyxus/Hylix modules match their qualified controls, with compiler/flags/features/Cargo/Wasm-tool equality. Historical Heavy16 work, latency and capacities are reused unchanged; no fresh Heavy16 execution or collection-matrix throughput claim is made. SDK/Store and ordinary engine implementations remain unchanged; Minima’s provider wrapping does not qualify arbitrary ordinary-carrier workloads.

Root/owner/domain/generation/bounds checks, exact encoding/hash/seed semantics, overflow/full preflight and exact-set-authorized deletion remain required. Mutation failures trap and use IC rollback. There is no journal, silent cuckoo eviction, production compatibility adapter or abandoned-format migration. Native/reference/property/fault tests and lifecycle checks supplement the bounded measured operation coverage; they do not create a universal performance claim.

[Frozen core/sketch evidence index](../../experiments/2026-10-22-minima-all-collections/final-core-evidence/index.json) and [scoped repository checks](../../experiments/2026-10-22-minima-all-collections/main-qualification/repository-checks.json) retain the final receipts. Modified Minima packages and both fixtures pass scoped formatting; whole-workspace formatting still reports unrelated unchanged packages.

Tracked evidence is a compact capsule of before/after metrics, replies, page/API ledgers, pins, patches and selected bounded profiles/lifecycle captures. Complete raw sessions and full raw/debug/source/origin bundles remain gitignored in `playground/minima-all-20261022/`, indexed by manifest/hashes. The compact tracked capsule does not provide portable replay of every raw frame. Full re-symbolization or complete raw replay requires those exact local inputs; independent raw audits were performed on them.

Generated by `research/experiments/2026-10-22-minima-all-collections/tooling/render-final-report.py` from pinned dated comparison evidence.
