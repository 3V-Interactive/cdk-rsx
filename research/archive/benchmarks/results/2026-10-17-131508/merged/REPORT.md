# cdk-rsx collection API benchmark — 2026-10-17 13:15:49 UTC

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

**Hash partition probe:** insert_partition_boundary_probe inserts key100123 at every size; historical baseline16 leaf-partition probe, not a selected32 split-boundary guarantee

## Instructions

Body/inner columns are total instructions for the case; `/unit` columns use the declared normalization. Min/max over trials are retained in CSV.

| Collection | Placement | Size | Case | Count / unit | Messages | Body total | Inner total | Body/unit | Inner/unit |
|---|---|---:|---|---|---:|---:|---:|---:|---:|
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,490,049 | 1,404,190 | 46,564.03 | 43,880.94 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 312,394 | 226,504 | 312,394 | 226,504 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 196,391 | 110,501 | 196,391 | 110,501 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 93,350 | 8,998 | 93,350 | 8,998 |
| rtree | retained | 100 | len | 1 / call | 1 | 93,356 | 9,004 | 93,356 | 9,004 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 2,810,027 | 2,724,397 | 28,100.27 | 27,243.97 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 988,988 | 903,129 | 30,905.88 | 28,222.78 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 194,116 | 108,226 | 194,116 | 108,226 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 194,116 | 108,226 | 194,116 | 108,226 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,372 | 13,482 | 99,372 | 13,482 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,351 | 13,461 | 99,351 | 13,461 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 194,137 | 108,247 | 194,137 | 108,247 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 102,115 | 17,644 | 102,115 | 17,644 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 98,704 | 14,233 | 98,704 | 14,233 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 252,361 | 167,890 | 2,523.61 | 1,678.90 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 176,193 | 91,722 | 1,761.93 | 917.22 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 175,193 | 90,722 | 1,751.93 | 907.22 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 556,127 | 471,656 | 5,561.27 | 4,716.56 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 158,475 | 74,004 | 1,584.75 | 740.04 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 105,010 | 20,539 | 105,010 | 20,539 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 97,162 | 12,691 | 97,162 | 12,691 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 127,411 | 42,677 | 127,411 | 42,677 |
| rtree | retained | 10,000 | insert-batch | 32 / call | 1 | 3,112,809 | 3,027,064 | 97,275.28 | 94,595.75 |
| rtree | retained | 10,000 | insert-duplicate | 1 / call | 1 | 1,019,585 | 933,695 | 1,019,585 | 933,695 |
| rtree | retained | 10,000 | insert-single | 1 / call | 1 | 1,016,873 | 930,983 | 1,016,873 | 930,983 |
| rtree | retained | 10,000 | is-empty | 1 / call | 1 | 93,466 | 9,127 | 93,466 | 9,127 |
| rtree | retained | 10,000 | len | 1 / call | 1 | 93,472 | 9,133 | 93,472 | 9,133 |
| rtree | retained | 10,000 | populate | 10,000 / entry | 20 | 519,307,785 | 517,592,667 | 51,930.78 | 51,759.27 |
| rtree | retained | 10,000 | remove-batch | 32 / call | 1 | 4,842,306 | 4,756,561 | 151,322.06 | 148,642.53 |
| rtree | retained | 10,000 | remove-budget-4096 | 1 / call | 1 | 927,969 | 842,079 | 927,969 | 842,079 |
| rtree | retained | 10,000 | remove-budget-65536 | 1 / call | 1 | 927,969 | 842,079 | 927,969 | 842,079 |
| rtree | retained | 10,000 | remove-missing | 1 / call | 1 | 179,381 | 93,491 | 179,381 | 93,491 |
| rtree | retained | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 179,360 | 93,470 | 179,360 | 93,470 |
| rtree | retained | 10,000 | remove-single | 1 / call | 1 | 927,990 | 842,100 | 927,990 | 842,100 |
| rtree | retained | 10,000 | search-boundary | 1 / call | 1 | 768,901 | 684,171 | 768,901 | 684,171 |
| rtree | retained | 10,000 | search-page-node-budget | 1 / call | 1 | 179,192 | 94,462 | 179,192 | 94,462 |
| rtree | retained | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 18,731,247 | 18,646,517 | 1,873.12 | 1,864.65 |
| rtree | retained | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 9,417,258 | 9,332,528 | 941.73 | 933.25 |
| rtree | retained | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 9,894,629 | 9,809,899 | 989.46 | 980.99 |
| rtree | retained | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 47,048,856 | 46,964,126 | 4,704.89 | 4,696.41 |
| rtree | retained | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 7,901,725 | 7,816,995 | 790.17 | 781.70 |
| rtree | retained | 10,000 | search-point-hit | 1 / call | 1 | 851,121 | 766,391 | 851,121 | 766,391 |
| rtree | retained | 10,000 | search-point-miss | 1 / call | 1 | 177,654 | 92,924 | 177,654 | 92,924 |
| rtree | retained | 10,000 | search-window | 1 / call | 1 | 865,781 | 781,062 | 865,781 | 781,062 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,544,977 | 3,459,232 | 110,780.53 | 108,101 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,567,991 | 1,482,101 | 1,567,991 | 1,482,101 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,186,476 | 1,100,586 | 1,186,476 | 1,100,586 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 93,466 | 9,127 | 93,466 | 9,127 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 93,472 | 9,133 | 93,472 | 9,133 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,561,954,745 | 8,545,145,349 | 85,619.55 | 85,451.45 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 21,975,964 | 21,890,219 | 686,748.88 | 684,069.34 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,684,480 | 2,598,590 | 2,684,480 | 2,598,590 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,684,480 | 2,598,590 | 2,684,480 | 2,598,590 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 179,530 | 93,640 | 179,530 | 93,640 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 179,509 | 93,619 | 179,509 | 93,619 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,684,497 | 2,598,607 | 2,684,497 | 2,598,607 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 766,529 | 681,799 | 766,529 | 681,799 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 179,278 | 94,548 | 179,278 | 94,548 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 184,764,050 | 184,679,320 | 1,847.64 | 1,846.79 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 92,019,235 | 91,934,505 | 920.19 | 919.35 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 96,716,433 | 96,631,703 | 967.16 | 966.32 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 468,635,946 | 468,551,216 | 4,686.36 | 4,685.51 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 76,897,422 | 76,812,692 | 768.97 | 768.13 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,087,908 | 2,003,178 | 2,087,908 | 2,003,178 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 177,770 | 93,040 | 177,770 | 93,040 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 947,730 | 863,011 | 947,730 | 863,011 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,513,249 | 1,427,054 | 47,289.03 | 44,595.44 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 475,783 | 389,570 | 475,783 | 389,570 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 360,490 | 274,277 | 360,490 | 274,277 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 94,199 | 9,625 | 94,199 | 9,625 |
| rtree | stable | 100 | len | 1 / call | 1 | 94,205 | 9,631 | 94,205 | 9,631 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,037,293 | 2,951,322 | 30,372.93 | 29,513.22 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,198,190 | 1,111,995 | 37,443.44 | 34,749.84 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 358,446 | 272,199 | 358,446 | 272,199 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 358,446 | 272,199 | 358,446 | 272,199 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 102,754 | 16,541 | 102,754 | 16,541 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 102,534 | 16,287 | 102,534 | 16,287 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 358,666 | 272,453 | 358,666 | 272,453 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 185,846 | 101,273 | 185,846 | 101,273 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 101,445 | 16,872 | 101,445 | 16,872 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 350,447 | 265,874 | 3,504.47 | 2,658.74 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 275,764 | 191,191 | 2,757.64 | 1,911.91 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 273,279 | 188,706 | 2,732.79 | 1,887.06 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 696,288 | 611,715 | 6,962.88 | 6,117.15 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 256,561 | 171,988 | 2,565.61 | 1,719.88 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 189,236 | 104,663 | 189,236 | 104,663 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 99,903 | 15,330 | 99,903 | 15,330 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 215,343 | 130,266 | 215,343 | 130,266 |
| rtree | stable | 10,000 | insert-batch | 32 / call | 1 | 3,340,819 | 3,254,728 | 104,400.59 | 101,710.25 |
| rtree | stable | 10,000 | insert-duplicate | 1 / call | 1 | 1,024,675 | 938,563 | 1,024,675 | 938,563 |
| rtree | stable | 10,000 | insert-single | 1 / call | 1 | 1,021,963 | 935,851 | 1,021,963 | 935,851 |
| rtree | stable | 10,000 | is-empty | 1 / call | 1 | 94,429 | 9,754 | 94,429 | 9,754 |
| rtree | stable | 10,000 | len | 1 / call | 1 | 94,435 | 9,760 | 94,435 | 9,760 |
| rtree | stable | 10,000 | populate | 10,000 / entry | 20 | 537,885,327 | 536,163,484 | 53,788.53 | 53,616.35 |
| rtree | stable | 10,000 | remove-batch | 32 / call | 1 | 5,016,850 | 4,930,759 | 156,776.56 | 154,086.22 |
| rtree | stable | 10,000 | remove-budget-4096 | 1 / call | 1 | 854,026 | 767,769 | 854,026 | 767,769 |
| rtree | stable | 10,000 | remove-budget-65536 | 1 / call | 1 | 854,026 | 767,769 | 854,026 | 767,769 |
| rtree | stable | 10,000 | remove-missing | 1 / call | 1 | 102,542 | 16,430 | 102,542 | 16,430 |
| rtree | stable | 10,000 | remove-missing-budget-1 | 1 / call | 1 | 102,563 | 16,306 | 102,563 | 16,306 |
| rtree | stable | 10,000 | remove-single | 1 / call | 1 | 854,005 | 767,893 | 854,005 | 767,893 |
| rtree | stable | 10,000 | search-boundary | 1 / call | 1 | 462,061 | 377,229 | 462,061 | 377,229 |
| rtree | stable | 10,000 | search-page-node-budget | 1 / call | 1 | 101,957 | 17,125 | 101,957 | 17,125 |
| rtree | stable | 10,000 | search-pages-budget-1 | 10,000 / entry | 1 | 21,303,905 | 21,219,073 | 2,130.39 | 2,121.91 |
| rtree | stable | 10,000 | search-pages-budget-128 | 10,000 / entry | 1 | 11,815,821 | 11,730,989 | 1,181.58 | 1,173.10 |
| rtree | stable | 10,000 | search-pages-budget-8 | 10,000 / entry | 1 | 12,356,543 | 12,271,711 | 1,235.65 | 1,227.17 |
| rtree | stable | 10,000 | search-pages-result-1 | 10,000 / entry | 1 | 53,050,031 | 52,965,199 | 5,305.00 | 5,296.52 |
| rtree | stable | 10,000 | search-pages-result-256 | 10,000 / entry | 1 | 9,879,040 | 9,794,208 | 987.90 | 979.42 |
| rtree | stable | 10,000 | search-point-hit | 1 / call | 1 | 625,271 | 540,439 | 625,271 | 540,439 |
| rtree | stable | 10,000 | search-point-miss | 1 / call | 1 | 100,419 | 15,587 | 100,419 | 15,587 |
| rtree | stable | 10,000 | search-window | 1 / call | 1 | 482,796 | 397,721 | 482,796 | 397,721 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,789,349 | 3,703,258 | 118,417.16 | 115,726.81 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,730,304 | 1,644,192 | 1,730,304 | 1,644,192 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,191,976 | 1,105,864 | 1,191,976 | 1,105,864 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 94,429 | 9,754 | 94,429 | 9,754 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 94,435 | 9,760 | 94,435 | 9,760 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 8,804,573,872 | 8,787,698,626 | 88,045.74 | 87,876.99 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,484,888 | 19,398,797 | 608,902.75 | 606,212.41 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,224,547 | 2,138,290 | 2,224,547 | 2,138,290 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,224,547 | 2,138,290 | 2,224,547 | 2,138,290 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 102,697 | 16,585 | 102,697 | 16,585 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 102,718 | 16,461 | 102,718 | 16,461 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,224,522 | 2,138,410 | 2,224,522 | 2,138,410 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 458,705 | 373,873 | 458,705 | 373,873 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 102,049 | 17,217 | 102,049 | 17,217 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 210,392,841 | 210,308,009 | 2,103.93 | 2,103.08 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 115,998,421 | 115,913,589 | 1,159.98 | 1,159.14 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 121,335,834 | 121,251,002 | 1,213.36 | 1,212.51 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 528,686,482 | 528,601,650 | 5,286.86 | 5,286.02 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 96,686,354 | 96,601,522 | 966.86 | 966.02 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,475,924 | 1,391,092 | 1,475,924 | 1,391,092 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 100,541 | 15,709 | 100,541 | 15,709 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 565,246 | 480,171 | 565,246 | 480,171 |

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
- Runner: `ce03990df38bb87586fa003e54721f078957ac32d97a2917ade2cd578191182a`.
- PocketIC: `pocket-ic-server 16.0.0`; SHA-256 `69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.
- Toolchain: `rustc 1.101.0-nightly (7df81381d 2026-10-14) binary: rustc commit-hash: 7df81381d027710708209f36b98d11b1c88f8d2e commit-date: 2026-10-14 host: x86_64-unknown-linux-gnu release: 1.101.0-nightly LLVM version: 23.1.3`.
- Archived raw-file SHA-256: `30f4c8a5809e97a147d41d2e28c76ce6386e5d84e26b325c5e144aa34b1e2859` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,011,027 | `31857454ecb062f34f7476567a2b14b947b3eefb77dc860c9899fb186507baf6` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,011,051 | `225120b36560c8d5bf0730231f5fd312f4bea82da78ef6feb813478860421ced` |
