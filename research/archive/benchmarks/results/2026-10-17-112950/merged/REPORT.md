# cdk-rsx collection API benchmark — 2026-10-17 11:30:32 UTC

Focused configuration (complete for the selected cases): 132 cases, 132 verified samples, 560 measured canister messages; 1 trial(s) per case. Sizes: 100, 10,000, 100,000. Placements: retained, stable.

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
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,490,049 | 1,404,190 | 46,564.03 | 43,880.94 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 312,394 | 226,504 | 312,394 | 226,504 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 196,391 | 110,501 | 196,391 | 110,501 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 95,141 | 10,251 | 95,141 | 10,251 |
| rtree | retained | 100 | len | 1 / call | 1 | 95,147 | 10,257 | 95,147 | 10,257 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 2,810,027 | 2,724,397 | 28,100.27 | 27,243.97 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,166,754 | 1,080,895 | 36,461.06 | 33,777.97 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 199,678 | 113,788 | 199,678 | 113,788 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 199,678 | 113,788 | 199,678 | 113,788 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,382 | 13,492 | 99,382 | 13,492 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,361 | 13,471 | 99,361 | 13,471 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 199,699 | 113,809 | 199,699 | 113,809 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 104,508 | 19,234 | 104,508 | 19,234 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 101,099 | 15,825 | 101,099 | 15,825 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 257,721 | 172,447 | 2,577.21 | 1,724.47 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 180,718 | 95,444 | 1,807.18 | 954.44 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 180,373 | 95,099 | 1,803.73 | 950.99 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 563,967 | 478,693 | 5,639.67 | 4,786.93 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 161,525 | 76,251 | 1,615.25 | 762.51 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 107,405 | 22,131 | 107,405 | 22,131 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 99,555 | 14,281 | 99,555 | 14,281 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 130,194 | 45,065 | 130,194 | 45,065 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,112,809 | 3,027,064 | 97,275.28 | 94,595.75 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,019,585 | 933,695 | 1,019,585 | 933,695 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,016,873 | 930,983 | 1,016,873 | 930,983 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 95,261 | 10,371 | 95,261 | 10,371 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 95,267 | 10,377 | 95,267 | 10,377 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 519,307,785 | 517,592,667 | 51,930.78 | 51,759.27 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 5,250,528 | 5,164,783 | 164,079 | 161,399.47 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 939,093 | 853,203 | 939,093 | 853,203 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 939,093 | 853,203 | 939,093 | 853,203 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 179,391 | 93,501 | 179,391 | 93,501 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 179,370 | 93,480 | 179,370 | 93,480 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 939,114 | 853,224 | 939,114 | 853,224 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 770,806 | 685,532 | 770,806 | 685,532 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 181,095 | 95,821 | 181,095 | 95,821 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 19,730,985 | 19,645,711 | 1,973.10 | 1,964.57 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 9,749,424 | 9,664,150 | 974.94 | 966.41 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 10,394,227 | 10,308,953 | 1,039.42 | 1,030.90 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 47,600,706 | 47,515,432 | 4,760.07 | 4,751.54 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 8,010,031 | 7,924,757 | 801.00 | 792.48 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 853,026 | 767,752 | 853,026 | 767,752 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 179,555 | 94,281 | 179,555 | 94,281 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 868,687 | 783,294 | 868,687 | 783,294 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,544,977 | 3,459,232 | 110,780.53 | 108,101 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,567,991 | 1,482,101 | 1,567,991 | 1,482,101 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,186,476 | 1,100,586 | 1,186,476 | 1,100,586 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 95,261 | 10,371 | 95,261 | 10,371 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 95,267 | 10,377 | 95,267 | 10,377 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,561,954,745 | 8,545,145,349 | 85,619.55 | 85,451.45 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,592,174 | 22,506,429 | 706,005.44 | 703,325.91 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,707,356 | 2,621,466 | 2,707,356 | 2,621,466 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,707,356 | 2,621,466 | 2,707,356 | 2,621,466 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 179,542 | 93,652 | 179,542 | 93,652 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 179,521 | 93,631 | 179,521 | 93,631 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,707,373 | 2,621,483 | 2,707,373 | 2,621,483 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 768,434 | 683,160 | 768,434 | 683,160 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 181,181 | 95,907 | 181,181 | 95,907 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 194,600,985 | 194,515,711 | 1,946.01 | 1,945.16 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 95,321,085 | 95,235,811 | 953.21 | 952.36 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 101,653,785 | 101,568,511 | 1,016.54 | 1,015.69 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 474,137,796 | 474,052,522 | 4,741.38 | 4,740.53 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 77,958,100 | 77,872,826 | 779.58 | 778.73 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,089,813 | 2,004,539 | 2,089,813 | 2,004,539 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 179,671 | 94,397 | 179,671 | 94,397 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 950,636 | 865,243 | 950,636 | 865,243 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,513,249 | 1,427,054 | 47,289.03 | 44,595.44 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 475,783 | 389,570 | 475,783 | 389,570 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 360,490 | 274,277 | 360,490 | 274,277 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 95,968 | 10,856 | 95,968 | 10,856 |
| rtree | stable | 100 | len | 1 / call | 1 | 95,974 | 10,862 | 95,974 | 10,862 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,037,293 | 2,951,322 | 30,372.93 | 29,513.22 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,375,956 | 1,289,761 | 42,998.62 | 40,305.03 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 364,008 | 277,761 | 364,008 | 277,761 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 364,008 | 277,761 | 364,008 | 277,761 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 102,764 | 16,551 | 102,764 | 16,551 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 102,544 | 16,297 | 102,544 | 16,297 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 364,228 | 278,015 | 364,228 | 278,015 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 188,741 | 103,110 | 188,741 | 103,110 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 104,342 | 18,711 | 104,342 | 18,711 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 355,749 | 270,118 | 3,557.49 | 2,701.18 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 280,638 | 195,007 | 2,806.38 | 1,950.07 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 278,757 | 193,126 | 2,787.57 | 1,931.26 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 704,630 | 618,999 | 7,046.30 | 6,189.99 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 260,062 | 174,431 | 2,600.62 | 1,744.31 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 192,133 | 106,502 | 192,133 | 106,502 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 102,798 | 17,167 | 102,798 | 17,167 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 218,298 | 132,812 | 218,298 | 132,812 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,340,819 | 3,254,728 | 104,400.59 | 101,710.25 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,024,675 | 938,563 | 1,024,675 | 938,563 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,021,963 | 935,851 | 1,021,963 | 935,851 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 96,202 | 10,976 | 96,202 | 10,976 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 96,208 | 10,982 | 96,208 | 10,982 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 537,885,327 | 536,163,484 | 53,788.53 | 53,616.35 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 5,425,072 | 5,338,981 | 169,533.50 | 166,843.16 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 865,150 | 778,893 | 865,150 | 778,893 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 865,150 | 778,893 | 865,150 | 778,893 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 102,552 | 16,440 | 102,552 | 16,440 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 102,573 | 16,316 | 102,573 | 16,316 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 865,129 | 779,017 | 865,129 | 779,017 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 464,460 | 378,819 | 464,460 | 378,819 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 104,354 | 18,713 | 104,354 | 18,713 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 21,648,409 | 21,562,768 | 2,164.84 | 2,156.28 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 11,788,535 | 11,702,894 | 1,178.85 | 1,170.29 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 12,300,287 | 12,214,646 | 1,230.03 | 1,221.46 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 53,602,375 | 53,516,734 | 5,360.24 | 5,351.67 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 9,941,844 | 9,856,203 | 994.18 | 985.62 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 627,670 | 542,029 | 627,670 | 542,029 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 102,814 | 17,173 | 102,814 | 17,173 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 484,781 | 399,032 | 484,781 | 399,032 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,789,349 | 3,703,258 | 118,417.16 | 115,726.81 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,730,304 | 1,644,192 | 1,730,304 | 1,644,192 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,191,976 | 1,105,864 | 1,191,976 | 1,105,864 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 96,202 | 10,976 | 96,202 | 10,976 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 96,208 | 10,982 | 96,208 | 10,982 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 8,804,573,872 | 8,787,698,626 | 88,045.74 | 87,876.99 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 20,101,098 | 20,015,007 | 628,159.31 | 625,468.97 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,247,423 | 2,161,166 | 2,247,423 | 2,161,166 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,247,423 | 2,161,166 | 2,247,423 | 2,161,166 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 102,709 | 16,597 | 102,709 | 16,597 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 102,730 | 16,473 | 102,730 | 16,473 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,247,398 | 2,161,286 | 2,247,398 | 2,161,286 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 461,104 | 375,463 | 461,104 | 375,463 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 104,446 | 18,805 | 104,446 | 18,805 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 213,789,270 | 213,703,629 | 2,137.89 | 2,137.04 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 115,707,015 | 115,621,374 | 1,157.07 | 1,156.21 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 120,729,314 | 120,643,673 | 1,207.29 | 1,206.44 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 534,188,826 | 534,103,185 | 5,341.89 | 5,341.03 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 97,297,876 | 97,212,235 | 972.98 | 972.12 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,478,323 | 1,392,682 | 1,478,323 | 1,392,682 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 102,936 | 17,295 | 102,936 | 17,295 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 567,231 | 481,482 | 567,231 | 481,482 |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| rtree | retained | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 33,024 (4,096) |
| rtree | retained | 100 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 29,952 (1,024) |
| rtree | retained | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 28,928 (9,216) |
| rtree | retained | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 27,904 (-1,024) |
| rtree | retained | 100 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-boundary | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-point-miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 100 | search-window | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 28,928 → 28,928 (0) |
| rtree | retained | 10,000 | insert-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,109,248 (4,096) |
| rtree | retained | 10,000 | insert-duplicate | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | insert-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | is-empty | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | len | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | populate | 18,153,472 → 19,202,048 (1,048,576) | 65,536 → 65,536 (0) | 19,712 → 1,105,152 (1,085,440) |
| rtree | retained | 10,000 | remove-batch | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,102,592 (-2,560) |
| rtree | retained | 10,000 | remove-budget-4096 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-budget-65536 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-missing | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-missing-budget-1 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | remove-single | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-boundary | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-page-node-budget | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-1 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-128 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-budget-8 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-result-1 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-pages-result-256 | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-point-hit | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-point-miss | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 10,000 | search-window | 19,202,048 → 19,202,048 (0) | 65,536 → 65,536 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | retained | 100,000 | insert-batch | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,852,096 (4,096) |
| rtree | retained | 100,000 | insert-duplicate | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,512 (512) |
| rtree | retained | 100,000 | insert-single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | is-empty | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | len | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | populate | 18,153,472 → 28,639,232 (10,485,760) | 65,536 → 65,536 (0) | 19,712 → 10,848,000 (10,828,288) |
| rtree | retained | 100,000 | remove-batch | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,846,976 (-1,024) |
| rtree | retained | 100,000 | remove-budget-4096 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-budget-65536 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-missing | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-missing-budget-1 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | remove-single | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-boundary | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-page-node-budget | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-1 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-128 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-budget-8 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-result-1 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-pages-result-256 | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-point-hit | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-point-miss | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | retained | 100,000 | search-window | 28,639,232 → 28,639,232 (0) | 65,536 → 65,536 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100 | insert-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 33,024 (4,096) |
| rtree | stable | 100 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 29,952 (1,024) |
| rtree | stable | 100 | insert-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | is-empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 28,928 (9,216) |
| rtree | stable | 100 | remove-batch | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 27,904 (-1,024) |
| rtree | stable | 100 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | remove-single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-boundary | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-point-miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 100 | search-window | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 28,928 → 28,928 (0) |
| rtree | stable | 10,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,109,248 (4,096) |
| rtree | stable | 10,000 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | insert-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | is-empty | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | len | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 2,424,832 (1,048,576) | 19,712 → 1,105,152 (1,085,440) |
| rtree | stable | 10,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,102,592 (-2,560) |
| rtree | stable | 10,000 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | remove-single | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-boundary | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-point-hit | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-point-miss | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 10,000 | search-window | 18,153,472 → 18,153,472 (0) | 2,424,832 → 2,424,832 (0) | 1,105,152 → 1,105,152 (0) |
| rtree | stable | 100,000 | insert-batch | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,852,096 (4,096) |
| rtree | stable | 100,000 | insert-duplicate | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,512 (512) |
| rtree | stable | 100,000 | insert-single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | is-empty | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 11,862,016 (10,485,760) | 19,712 → 10,848,000 (10,828,288) |
| rtree | stable | 100,000 | remove-batch | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,846,976 (-1,024) |
| rtree | stable | 100,000 | remove-budget-4096 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-budget-65536 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-missing | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-missing-budget-1 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | remove-single | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-boundary | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-page-node-budget | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-1 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-128 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-budget-8 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-result-1 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-pages-result-256 | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-point-hit | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-point-miss | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |
| rtree | stable | 100,000 | search-window | 18,153,472 → 18,153,472 (0) | 11,862,016 → 11,862,016 (0) | 10,848,000 → 10,848,000 (0) |

## API coverage

Method names identify the public API exercised by each timed workload. A row can cover collaborating methods; it is not an isolated timing for each method in that row. The mandatory source/catalog check passed with scope **explicit subset/custom configuration**: [coverage.json](coverage.json). The exact authoritative method classifications, case catalog and exclusions are archived in [api-coverage.json](api-coverage.json); the checker is [check-api-coverage.py](check-api-coverage.py). These inputs are hash-bound to the raw run's source manifest.

| Method | Timed case(s) |
|---|---|
| `RTree::insert` | rtree/insert-batch, rtree/insert-duplicate, rtree/insert-single |
| `RTree::is_empty` | rtree/is-empty |
| `RTree::len` | rtree/len |
| `RTree::remove` | rtree/remove-batch, rtree/remove-missing, rtree/remove-single |
| `RTree::remove_with_budget` | rtree/remove-budget-4096, rtree/remove-budget-65536, rtree/remove-missing-budget-1 |
| `RTree::search_page` | rtree/search-boundary, rtree/search-page-node-budget, rtree/search-pages-budget-1, rtree/search-pages-budget-128, rtree/search-pages-budget-8, rtree/search-pages-result-1, rtree/search-pages-result-256, rtree/search-point-hit, rtree/search-point-miss, rtree/search-window |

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
- Archived raw-file SHA-256: `af6e357ce8bb5a616816410ea8f4a86db8a9d26f9ff851a569559ba20310287a` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,011,776 | `b80ebdac8eb1aded11569e47fbab2a30b4e0793254d595f8edcfe290681c5755` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,011,800 | `60b504c37bd3765c995dff053f8a0649e74144807d647614d1d45ffdf54d30fd` |
