# cdk-rsx collection API benchmark — 2026-10-17 11:29:09 UTC

Focused configuration (complete for the selected cases): 186 cases, 186 verified samples, 614 measured canister messages; 1 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

Raw verified outputs and per-message snapshots: [api.json.gz](api.json.gz). All instruction summaries: [summary.csv](summary.csv); per-trial totals: [samples.csv](samples.csv); per-message counters: [steps.csv](steps.csv); all memory summaries: [memory-summary.csv](memory-summary.csv); all per-trial memory measurements: [memory.csv](memory.csv).

## Measurement boundaries

performance_counter(0). Body includes root scope admission/finalization; inner includes module field access, collection operation, output allocation/checksum. Candid decoding/encoding, request construction, snapshot control, preparation, verification and memory queries excluded. Read workloads execute as updates with immutable scoped access.

Each row reports the median of measured totals, and divides that median by the declared number of units. Operations that stream or clear in several bounded messages sum those measured messages. Setup and verification are outside the timed samples. `populate` measures construction of the initial population; it does not imply separate timing of every constructor. The raw run records its setup and output checks. Cell and Blob sizes denote bytes; Bloom filter sizes denote configured capacity; other collection sizes denote entries unless the case unit says otherwise. Bloom filters have no exact cardinality: `state.entries` is null, never a capacity or insertion count disguised as cardinality.

Wasm/stable figures are committed IC capacities. Store counters are separately named and may overlap; do not add allocated, reserved and pooled bytes. Net means after minus before, including negative changes. The maximum observed committed snapshot samples message boundaries; it is **not an intra-call memory peak**. Allocation traffic, temporary peak heap, dirty pages and billed cycles are **unavailable** unless explicitly recorded by the runner. No absent metric is zero-filled. One trial supplies no repeatability evidence; repeated deterministic trials do not cover other payload types or key distributions.

This is the current RSX API suite. It does not establish a comparison with mo:fast or upstream stable structures; such comparisons require matched workloads and recorded reference runs.

All canonical workloads use module-owned persistent memory and ordinary scoped field access. Fixture composition changed from historical direct collection bindings; body deltas are not isolated algorithm changes.

**New collection trace:** hash-map/hash-set/radix-map/bloom-filter use shuffled integer ordinals 0..size; map values equal keys, radix keys are BE8; differs from BTreeMap full-width alternating-key trace

**Radix auxiliary corpus:** corpus32_* uses a fixed separate 32-key long-prefix/branching/binary-key corpus; size remains the main numeric population, not the auxiliary corpus size

**Hash partition probe:** insert_partition_boundary_probe inserts key100123 at every size; independently selected to split a local hash leaf only at100000 in this fixture

## Instructions

Body/inner columns are total instructions for the case; `/unit` columns use the declared normalization. Min/max over trials are retained in CSV.

| Collection | Placement | Size | Case | Count / unit | Messages | Body total | Inner total | Body/unit | Inner/unit |
|---|---|---:|---|---|---:|---:|---:|---:|---:|
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 212,522 | 127,292 | 6,641.31 | 3,977.88 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 100,005 | 14,731 | 100,005 | 14,731 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 99,718 | 14,589 | 99,718 | 14,589 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,332,012 | 1,246,211 | 41,625.38 | 38,944.09 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 211,892 | 126,192 | 211,892 | 126,192 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 227,839 | 142,609 | 7,119.97 | 4,456.53 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 100,110 | 14,836 | 100,110 | 14,836 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 100,226 | 15,097 | 100,226 | 15,097 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 239,900 | 154,771 | 2,399 | 1,547.71 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 238,503 | 153,374 | 2,385.03 | 1,533.74 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 934,327 | 848,030 | 29,197.72 | 26,500.94 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 197,297 | 111,234 | 197,297 | 111,234 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 95,189 | 10,299 | 95,189 | 10,299 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 112,150 | 27,021 | 112,150 | 27,021 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 144,482 | 59,353 | 4,515.06 | 1,854.78 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 188,385 | 103,256 | 1,883.85 | 1,032.56 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 239,961 | 154,832 | 2,399.61 | 1,548.32 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 187,032 | 101,903 | 1,870.32 | 1,019.03 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 238,477 | 153,348 | 2,384.77 | 1,533.48 |
| node-store | retained | 100 | len | 1 / call | 1 | 95,198 | 10,308 | 95,198 | 10,308 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 2,630,295 | 2,544,446 | 26,302.95 | 25,444.46 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,531,834 | 2,446,033 | 79,119.81 | 76,438.53 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 125,936 | 40,091 | 125,936 | 40,091 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 325,837 | 240,137 | 325,837 | 240,137 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 111,241 | 26,112 | 111,241 | 26,112 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 245,022 | 159,628 | 245,022 | 159,628 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 234,894 | 149,500 | 234,894 | 149,500 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 217,950 | 132,821 | 2,179.50 | 1,328.21 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 259,697 | 174,568 | 2,596.97 | 1,745.68 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 232,783 | 147,389 | 232,783 | 147,389 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 91,125 | 6,235 | 91,125 | 6,235 |
| node-store | retained | 10,000 | contains-batch | 32 / call | 1 | 1,609,937 | 1,524,436 | 50,310.53 | 47,638.62 |
| node-store | retained | 10,000 | contains-missing | 1 / call | 1 | 341,656 | 256,159 | 341,656 | 256,159 |
| node-store | retained | 10,000 | contains-single | 1 / call | 1 | 261,467 | 175,983 | 261,467 | 175,983 |
| node-store | retained | 10,000 | edit-batch | 32 / call | 1 | 4,096,487 | 4,010,419 | 128,015.22 | 125,325.59 |
| node-store | retained | 10,000 | edit-single | 1 / call | 1 | 613,362 | 527,294 | 613,362 | 527,294 |
| node-store | retained | 10,000 | get-batch | 32 / call | 1 | 1,625,254 | 1,539,753 | 50,789.19 | 48,117.28 |
| node-store | retained | 10,000 | get-missing | 1 / call | 1 | 341,752 | 256,255 | 341,752 | 256,255 |
| node-store | retained | 10,000 | get-single | 1 / call | 1 | 341,957 | 256,473 | 341,957 | 256,473 |
| node-store | retained | 10,000 | ids-full | 10,000 / entry | 1 | 15,199,106 | 15,113,622 | 1,519.91 | 1,511.36 |
| node-store | retained | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,098,824 | 15,013,340 | 1,509.88 | 1,501.33 |
| node-store | retained | 10,000 | insert-batch | 32 / call | 1 | 1,591,724 | 1,505,655 | 49,741.38 | 47,051.72 |
| node-store | retained | 10,000 | insert-single | 1 / call | 1 | 864,903 | 778,462 | 864,903 | 778,462 |
| node-store | retained | 10,000 | is-empty | 1 / call | 1 | 95,681 | 10,550 | 95,681 | 10,550 |
| node-store | retained | 10,000 | iter-from-after-last | 1 / call | 1 | 359,758 | 274,274 | 359,758 | 274,274 |
| node-store | retained | 10,000 | iter-from-middle | 32 / entry | 1 | 381,487 | 296,003 | 11,921.47 | 9,250.09 |
| node-store | retained | 10,000 | iter-full | 10,000 / entry | 1 | 9,951,708 | 9,866,224 | 995.17 | 986.62 |
| node-store | retained | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,199,167 | 15,113,683 | 1,519.92 | 1,511.37 |
| node-store | retained | 10,000 | iter-try-next | 10,000 / entry | 1 | 9,851,464 | 9,765,980 | 985.15 | 976.60 |
| node-store | retained | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,098,798 | 15,013,314 | 1,509.88 | 1,501.33 |
| node-store | retained | 10,000 | len | 1 / call | 1 | 95,690 | 10,559 | 95,690 | 10,559 |
| node-store | retained | 10,000 | populate | 10,000 / entry | 20 | 270,194,659 | 268,477,034 | 27,019.47 | 26,847.70 |
| node-store | retained | 10,000 | remove-batch | 32 / call | 1 | 8,263,931 | 8,177,863 | 258,247.84 | 255,558.22 |
| node-store | retained | 10,000 | remove-missing | 1 / call | 1 | 368,223 | 282,155 | 368,223 | 282,155 |
| node-store | retained | 10,000 | remove-single | 1 / call | 1 | 1,090,963 | 1,004,895 | 1,090,963 | 1,004,895 |
| node-store | retained | 10,000 | scan-after-last | 1 / call | 1 | 358,806 | 273,322 | 358,806 | 273,322 |
| node-store | retained | 10,000 | scan-after-removed | 1 / call | 1 | 580,383 | 494,989 | 580,383 | 494,989 |
| node-store | retained | 10,000 | scan-middle | 1 / call | 1 | 493,193 | 407,823 | 493,193 | 407,823 |
| node-store | retained | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 13,618,916 | 13,533,432 | 1,361.89 | 1,353.34 |
| node-store | retained | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 17,705,967 | 17,620,483 | 1,770.60 | 1,762.05 |
| node-store | retained | 10,000 | scan-prefix | 1 / call | 1 | 309,462 | 224,079 | 309,462 | 224,079 |
| node-store | retained | 10,000 | scan-zero | 1 / call | 1 | 91,617 | 6,486 | 91,617 | 6,486 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,416,240 | 4,330,742 | 138,007.50 | 135,335.69 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 261,810 | 176,294 | 261,810 | 176,294 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 341,735 | 256,248 | 341,735 | 256,248 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,176,027 | 12,089,955 | 380,500.84 | 377,811.09 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 694,802 | 608,744 | 694,802 | 608,744 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,431,557 | 6,346,059 | 200,986.16 | 198,314.34 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 261,915 | 176,399 | 261,915 | 176,399 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 422,234 | 336,747 | 422,234 | 336,747 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,773,635 | 149,688,148 | 1,497.74 | 1,496.88 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,773,476 | 148,687,989 | 1,487.73 | 1,486.88 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 1,592,708 | 1,506,639 | 49,772.12 | 47,082.47 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 855,341 | 768,920 | 855,341 | 768,920 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 95,665 | 10,531 | 95,665 | 10,531 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 279,775 | 194,288 | 279,775 | 194,288 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 461,441 | 375,954 | 14,420.03 | 11,748.56 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,293,112 | 97,207,625 | 972.93 | 972.08 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,773,696 | 149,688,209 | 1,497.74 | 1,496.88 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,293,431 | 96,207,944 | 962.93 | 962.08 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,773,450 | 148,687,963 | 1,487.73 | 1,486.88 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 95,674 | 10,540 | 95,674 | 10,540 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 2,813,128,775 | 2,796,306,555 | 28,131.29 | 27,963.07 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,570,625 | 24,484,553 | 767,832.03 | 765,142.28 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,392 | 202,305 | 288,392 | 202,305 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,738,764 | 1,652,706 | 1,738,764 | 1,652,706 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 278,934 | 193,447 | 278,934 | 193,447 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 497,712 | 412,318 | 497,712 | 412,318 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 573,782 | 488,437 | 573,782 | 488,437 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,716,713 | 134,631,226 | 1,347.17 | 1,346.31 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,454,852 | 175,369,365 | 1,754.55 | 1,753.69 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 324,238 | 238,893 | 324,238 | 238,893 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 91,601 | 6,467 | 91,601 | 6,467 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 433,563 | 347,960 | 13,548.84 | 10,873.75 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 109,603 | 23,990 | 109,603 | 23,990 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 109,843 | 24,240 | 109,843 | 24,240 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 1,625,274 | 1,539,100 | 50,789.81 | 48,096.88 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 381,818 | 295,644 | 381,818 | 295,644 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 452,176 | 366,573 | 14,130.50 | 11,455.41 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 109,717 | 24,104 | 109,717 | 24,104 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 110,202 | 24,599 | 110,202 | 24,599 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 334,074 | 248,471 | 3,340.74 | 2,484.71 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 332,672 | 247,069 | 3,326.72 | 2,470.69 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 1,214,325 | 1,127,895 | 37,947.66 | 35,246.72 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 366,917 | 280,624 | 366,917 | 280,624 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 96,085 | 10,964 | 96,085 | 10,964 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 122,257 | 36,654 | 122,257 | 36,654 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 234,672 | 149,069 | 7,333.50 | 4,658.41 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 282,359 | 196,756 | 2,823.59 | 1,967.56 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 334,135 | 248,532 | 3,341.35 | 2,485.32 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 280,995 | 195,392 | 2,809.95 | 1,953.92 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 332,646 | 247,043 | 3,326.46 | 2,470.43 |
| node-store | stable | 100 | len | 1 / call | 1 | 96,094 | 10,973 | 96,094 | 10,973 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 2,855,530 | 2,769,354 | 28,555.30 | 27,693.54 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 2,866,271 | 2,780,097 | 89,570.97 | 86,878.03 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 135,707 | 49,523 | 135,707 | 49,523 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 500,307 | 414,133 | 500,307 | 414,133 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 121,071 | 35,468 | 121,071 | 35,468 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 353,793 | 268,049 | 353,793 | 268,049 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 332,696 | 246,952 | 332,696 | 246,952 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 321,859 | 236,256 | 3,218.59 | 2,362.56 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 376,595 | 290,992 | 3,765.95 | 2,909.92 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 323,000 | 237,256 | 323,000 | 237,256 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 91,901 | 6,780 | 91,901 | 6,780 |
| node-store | stable | 10,000 | contains-batch | 32 / call | 1 | 1,222,593 | 1,136,973 | 38,206.03 | 35,530.41 |
| node-store | stable | 10,000 | contains-missing | 1 / call | 1 | 114,793 | 29,187 | 114,793 | 29,187 |
| node-store | stable | 10,000 | contains-single | 1 / call | 1 | 114,778 | 29,049 | 114,778 | 29,049 |
| node-store | stable | 10,000 | edit-batch | 32 / call | 1 | 4,498,906 | 4,412,726 | 140,590.81 | 137,897.69 |
| node-store | stable | 10,000 | edit-single | 1 / call | 1 | 546,784 | 460,484 | 546,784 | 460,484 |
| node-store | stable | 10,000 | get-batch | 32 / call | 1 | 1,241,206 | 1,155,586 | 38,787.69 | 36,112.06 |
| node-store | stable | 10,000 | get-missing | 1 / call | 1 | 114,898 | 29,292 | 114,898 | 29,292 |
| node-store | stable | 10,000 | get-single | 1 / call | 1 | 115,380 | 29,651 | 115,380 | 29,651 |
| node-store | stable | 10,000 | ids-full | 10,000 / entry | 1 | 15,780,026 | 15,694,297 | 1,578.00 | 1,569.43 |
| node-store | stable | 10,000 | ids-try-next | 10,000 / entry | 1 | 15,679,633 | 15,593,904 | 1,567.96 | 1,559.39 |
| node-store | stable | 10,000 | insert-batch | 32 / call | 1 | 1,991,807 | 1,905,378 | 62,243.97 | 59,543.06 |
| node-store | stable | 10,000 | insert-single | 1 / call | 1 | 950,943 | 864,296 | 950,943 | 864,296 |
| node-store | stable | 10,000 | is-empty | 1 / call | 1 | 96,666 | 11,187 | 96,666 | 11,187 |
| node-store | stable | 10,000 | iter-from-after-last | 1 / call | 1 | 133,083 | 47,354 | 133,083 | 47,354 |
| node-store | stable | 10,000 | iter-from-middle | 32 / entry | 1 | 316,559 | 230,830 | 9,892.47 | 7,213.44 |
| node-store | stable | 10,000 | iter-full | 10,000 / entry | 1 | 10,478,163 | 10,392,434 | 1,047.82 | 1,039.24 |
| node-store | stable | 10,000 | iter-ids-full | 10,000 / entry | 1 | 15,780,087 | 15,694,358 | 1,578.01 | 1,569.44 |
| node-store | stable | 10,000 | iter-try-next | 10,000 / entry | 1 | 10,377,808 | 10,292,079 | 1,037.78 | 1,029.21 |
| node-store | stable | 10,000 | iter-try-next-id | 10,000 / entry | 1 | 15,679,607 | 15,593,878 | 1,567.96 | 1,559.39 |
| node-store | stable | 10,000 | len | 1 / call | 1 | 96,675 | 11,196 | 96,675 | 11,196 |
| node-store | stable | 10,000 | populate | 10,000 / entry | 20 | 340,518,402 | 338,796,628 | 34,051.84 | 33,879.66 |
| node-store | stable | 10,000 | remove-batch | 32 / call | 1 | 9,111,434 | 9,025,243 | 284,732.31 | 282,038.84 |
| node-store | stable | 10,000 | remove-missing | 1 / call | 1 | 142,466 | 56,064 | 142,466 | 56,064 |
| node-store | stable | 10,000 | remove-single | 1 / call | 1 | 1,199,208 | 1,112,908 | 1,199,208 | 1,112,908 |
| node-store | stable | 10,000 | scan-after-last | 1 / call | 1 | 132,139 | 46,410 | 132,139 | 46,410 |
| node-store | stable | 10,000 | scan-after-removed | 1 / call | 1 | 432,900 | 347,415 | 432,900 | 347,415 |
| node-store | stable | 10,000 | scan-middle | 1 / call | 1 | 431,200 | 345,585 | 431,200 | 345,585 |
| node-store | stable | 10,000 | scan-pages-256 | 10,000 / entry | 1 | 15,531,693 | 15,445,964 | 1,553.17 | 1,544.60 |
| node-store | stable | 10,000 | scan-pages-32 | 10,000 / entry | 1 | 21,737,174 | 21,651,445 | 2,173.72 | 2,165.14 |
| node-store | stable | 10,000 | scan-prefix | 1 / call | 1 | 341,950 | 256,335 | 341,950 | 256,335 |
| node-store | stable | 10,000 | scan-zero | 1 / call | 1 | 92,602 | 7,123 | 92,602 | 7,123 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 668,889 | 583,163 | 20,902.78 | 18,223.84 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 115,127 | 29,290 | 115,127 | 29,290 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 115,133 | 29,289 | 115,133 | 29,289 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 11,063,433 | 10,977,123 | 345,732.28 | 343,035.09 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 547,992 | 461,564 | 547,992 | 461,564 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 687,502 | 601,776 | 21,484.44 | 18,805.50 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 115,232 | 29,395 | 115,232 | 29,395 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 115,846 | 30,002 | 115,846 | 30,002 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,759,554 | 154,673,697 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,759,174 | 153,673,317 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 1,984,006 | 1,897,705 | 62,000.19 | 59,303.28 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 946,065 | 859,284 | 946,065 | 859,284 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 96,784 | 11,317 | 96,784 | 11,317 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 133,160 | 47,316 | 133,160 | 47,316 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 316,375 | 230,531 | 9,886.72 | 7,204.09 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,729,566 | 101,643,709 | 1,017.30 | 1,016.44 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,759,615 | 154,673,758 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,729,228 | 100,643,371 | 1,007.29 | 1,006.43 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,759,148 | 153,673,291 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 96,793 | 11,326 | 96,793 | 11,326 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 3,571,530,831 | 3,554,653,369 | 35,715.31 | 35,546.53 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,349,954 | 23,263,644 | 729,686.06 | 726,988.88 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 142,362 | 55,961 | 142,362 | 55,961 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,851,810 | 1,765,382 | 1,851,810 | 1,765,382 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 132,325 | 46,481 | 132,325 | 46,481 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 439,031 | 353,422 | 439,031 | 353,422 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 428,697 | 342,954 | 428,697 | 342,954 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 151,882,053 | 151,796,196 | 1,518.82 | 1,517.96 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 214,076,810 | 213,990,953 | 2,140.77 | 2,139.91 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 342,505 | 256,637 | 342,505 | 256,637 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 92,622 | 7,155 | 92,622 | 7,155 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| node-store | retained | 100 | contains-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | contains-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | contains-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | edit-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | edit-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | get-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | get-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | get-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | ids-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | ids-try-next | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 37,120 (3,072) |
| node-store | retained | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-try-next | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 20,224 → 34,048 (13,824) |
| node-store | retained | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 29,440 (-4,608) |
| node-store | retained | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 32,512 (-1,536) |
| node-store | retained | 100 | scan-after-last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 32,512 (0) |
| node-store | retained | 100 | scan-middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 100 | scan-zero | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 34,048 → 34,048 (0) |
| node-store | retained | 10,000 | contains-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | contains-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | contains-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | edit-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | edit-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | get-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | get-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | get-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | ids-full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | ids-try-next | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | insert-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,023,232 (3,072) |
| node-store | retained | 10,000 | insert-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,021,696 (1,536) |
| node-store | retained | 10,000 | is-empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-from-after-last | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-from-middle | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-ids-full | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-try-next | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | iter-try-next-id | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 20,224 → 1,020,160 (999,936) |
| node-store | retained | 10,000 | remove-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 960,256 (-59,904) |
| node-store | retained | 10,000 | remove-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | remove-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,014,528 (-5,632) |
| node-store | retained | 10,000 | scan-after-last | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-after-removed | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | retained | 10,000 | scan-middle | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-pages-256 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-pages-32 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-prefix | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 10,000 | scan-zero | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | retained | 100,000 | contains-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | contains-missing | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | contains-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | edit-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | edit-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | get-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | get-missing | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | get-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | ids-full | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | ids-try-next | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | insert-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,019,584 (3,072) |
| node-store | retained | 100,000 | insert-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,018,048 (1,536) |
| node-store | retained | 100,000 | is-empty | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-from-after-last | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-from-middle | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-full | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-ids-full | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-try-next | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | iter-try-next-id | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | len | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | populate | 18,153,472 → 27,590,656 (9,437,184) | 65,536 → 65,536 (0) | 20,224 → 10,016,512 (9,996,288) |
| node-store | retained | 100,000 | remove-batch | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 9,841,920 (-174,592) |
| node-store | retained | 100,000 | remove-missing | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | remove-single | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,010,880 (-5,632) |
| node-store | retained | 100,000 | scan-after-last | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-after-removed | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | retained | 100,000 | scan-middle | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-pages-256 | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-pages-32 | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-prefix | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | retained | 100,000 | scan-zero | 27,590,656 → 27,590,656 (0) | 65,536 → 65,536 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100 | contains-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | contains-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | contains-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | edit-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | edit-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | get-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | get-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | get-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | ids-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | ids-try-next | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 37,120 (3,072) |
| node-store | stable | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-try-next | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 20,224 → 34,048 (13,824) |
| node-store | stable | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 29,440 (-4,608) |
| node-store | stable | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 32,512 (-1,536) |
| node-store | stable | 100 | scan-after-last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 32,512 (0) |
| node-store | stable | 100 | scan-middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 100 | scan-zero | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 34,048 → 34,048 (0) |
| node-store | stable | 10,000 | contains-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | contains-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | contains-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | edit-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | edit-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | get-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | get-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | get-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | ids-full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | ids-try-next | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,023,232 (3,072) |
| node-store | stable | 10,000 | insert-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,021,696 (1,536) |
| node-store | stable | 10,000 | is-empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-try-next | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 20,224 → 1,020,160 (999,936) |
| node-store | stable | 10,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 960,256 (-59,904) |
| node-store | stable | 10,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | remove-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,014,528 (-5,632) |
| node-store | stable | 10,000 | scan-after-last | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,014,528 → 1,014,528 (0) |
| node-store | stable | 10,000 | scan-middle | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-prefix | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 10,000 | scan-zero | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,020,160 → 1,020,160 (0) |
| node-store | stable | 100,000 | contains-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | contains-missing | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | contains-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | edit-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | edit-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | get-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | get-missing | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | get-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | ids-full | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | ids-try-next | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,019,584 (3,072) |
| node-store | stable | 100,000 | insert-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,018,048 (1,536) |
| node-store | stable | 100,000 | is-empty | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-from-after-last | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-from-middle | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-full | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-ids-full | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-try-next | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | iter-try-next-id | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 10,813,440 (9,437,184) | 20,224 → 10,016,512 (9,996,288) |
| node-store | stable | 100,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 9,841,920 (-174,592) |
| node-store | stable | 100,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | remove-single | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,010,880 (-5,632) |
| node-store | stable | 100,000 | scan-after-last | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-after-removed | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,010,880 → 10,010,880 (0) |
| node-store | stable | 100,000 | scan-middle | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-pages-256 | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-pages-32 | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-prefix | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |
| node-store | stable | 100,000 | scan-zero | 18,153,472 → 18,153,472 (0) | 10,813,440 → 10,813,440 (0) | 10,016,512 → 10,016,512 (0) |

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
| `NodeIds::next` | node-store/ids-full |
| `NodeIds::try_next` | node-store/ids-try-next |
| `NodeIter::ids` | node-store/iter-ids-full |
| `NodeIter::next` | node-store/iter-full |
| `NodeIter::try_next` | node-store/iter-try-next |
| `NodeIter::try_next_id` | node-store/iter-try-next-id |
| `NodeStore::contains` | node-store/contains-batch, node-store/contains-missing, node-store/contains-single |
| `NodeStore::edit` | node-store/edit-batch, node-store/edit-single |
| `NodeStore::get` | node-store/get-batch, node-store/get-missing, node-store/get-single |
| `NodeStore::ids` | node-store/ids-full |
| `NodeStore::insert` | node-store/insert-batch, node-store/insert-single |
| `NodeStore::is_empty` | node-store/is-empty |
| `NodeStore::iter` | node-store/iter-full |
| `NodeStore::iter_from` | node-store/iter-from-after-last, node-store/iter-from-middle |
| `NodeStore::len` | node-store/len |
| `NodeStore::remove` | node-store/remove-batch, node-store/remove-missing, node-store/remove-single |
| `NodeStore::scan` | node-store/scan-after-last, node-store/scan-after-removed, node-store/scan-middle, node-store/scan-pages-256, node-store/scan-pages-32, node-store/scan-prefix, node-store/scan-zero |

Authoritative exclusions from this scoped timing matrix follow. These are not claimed as separately timed functions.

| Excluded surface | Classification | Explanation |
|---|---|---|
| Cell::new | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| Deque::new | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| HistoryRing::new | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| AppendLog::new | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| NodeStore::new | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| BlobBuilder::create | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| RTree::create | setup_constructor | Persistent module setup is performed and checked before population; installation instruction cost is not included in the scoped-operation matrix. Constructor allocation is visible in empty-state memory snapshots. This constructor is not claimed as a separately timed method. |
| raw Store-argument variants of scoped operations, id/resource/from_id, dispose/retire, allocation/profile helpers | raw_collection_author_interface | Trusted collection/lifecycle authoring interface, not ordinary scoped application operations. Equivalent public scoped operations are required in the matrix; ownership/disposal are validated by native and PocketIC qualification. |
| Codec, FixedCodec, Binding, MemoryField, Copy/Clone/Debug, UpgradeCollections | persistence_and_binding_traits | Representation, capability construction, handle copying and upgrade contracts are build/lifecycle behavior, not standalone collection workloads. Handle clone is not a deep collection copy. |
| Rect constructors and geometry predicates, NodeId identity/codec helpers, SearchCursor codec, progress/page field access | value_types_and_validation | Auxiliary value operations are used by verified fixtures and qualified tests; the matrix measures persistent collection access rather than every public value helper. |
| rejected edits, stale/fused iterators, invalid schema/ownership, input-stream failure rollback | error_paths | Meaningful hit/miss/empty/bounded variants are timed. Deliberate rejection and rollback are correctness tests, not successful performance samples; an unexpected error aborts the benchmark. |
| Collection::bind | capability_projection | Zero-storage capability projection; used when binding newly built output handles, not reported as a standalone storage operation. |

## Provenance and reproduction

- Run `bash bench/run.sh` from the repository root. The command builds, runs, verifies and renders the configured matrix.
- Runner: `5394cc360c816df4725dedb0ac0f92481d06ca94769998b3c5eb0be4ab86cf8f`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `8b2bba2d317cbbda192cabd6ec17a4471737b86bd16babe96709092eb418e08d` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,097,592 | `27efad8c61c563af45b36b8fbd31820c8eb8d74e499be5513bff2216cc1bb753` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,097,647 | `bded90e87fdc0d4d2799758c15379e2c04131c45c0b8f91f52435505a0133263` |
