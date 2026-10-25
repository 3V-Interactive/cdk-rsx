# cdk-rsx collection API benchmark — 2026-10-17 03:50:27 UTC

Focused configuration (complete for the selected cases): 1,304 cases, 1,304 verified samples, 5,210 measured canister messages; 1 trial(s) per case. Sizes: 100, 100,000. Placements: retained, stable.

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
| blob | retained | 100 | append_byte | 1 / byte | 1 | 182,907 | 97,502 | 182,907 | 97,502 |
| blob | retained | 100 | append_chunk16000 | 16,000 / byte | 1 | 391,998 | 306,328 | 24.50 | 19.15 |
| blob | retained | 100 | append_empty | 1 / call | 1 | 93,913 | 8,871 | 93,913 | 8,871 |
| blob | retained | 100 | builder_stats | 1 / call | 1 | 95,026 | 10,211 | 95,026 | 10,211 |
| blob | retained | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 119,404 | 34,216 | 1,194.04 | 342.16 |
| blob | retained | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 107,500 | 22,312 | 1,075 | 223.12 |
| blob | retained | 100 | cursor_prefix64 | 64 / byte | 1 | 103,496 | 18,308 | 1,617.12 | 286.06 |
| blob | retained | 100 | cursor_seek_eof | 1 / call | 1 | 96,577 | 11,762 | 96,577 | 11,762 |
| blob | retained | 100 | cursor_seek_middle128 | 50 / byte | 1 | 104,235 | 19,036 | 2,084.70 | 380.72 |
| blob | retained | 100 | cursor_seek_past_eof | 1 / call | 1 | 95,397 | 10,582 | 95,397 | 10,582 |
| blob | retained | 100 | finish | 1 / call | 1 | 175,337 | 90,295 | 175,337 | 90,295 |
| blob | retained | 100 | finish_idempotent | 1 / call | 1 | 93,877 | 8,835 | 93,877 | 8,835 |
| blob | retained | 100 | is_empty | 1 / call | 1 | 95,301 | 10,486 | 95,301 | 10,486 |
| blob | retained | 100 | len | 1 / call | 1 | 95,309 | 10,494 | 95,309 | 10,494 |
| blob | retained | 100 | populate | 100 / byte | 1 | 381,665 | 296,150 | 3,816.65 | 2,961.50 |
| blob | retained | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 103,007 | 17,819 | 6,437.94 | 1,113.69 |
| blob | retained | 100 | read_range_eof | 1 / call | 1 | 95,706 | 10,891 | 95,706 | 10,891 |
| blob | retained | 100 | read_range_first64 | 64 / byte | 1 | 103,447 | 18,259 | 1,616.36 | 285.30 |
| blob | retained | 100 | read_range_full | 100 / byte | 1 | 103,903 | 18,715 | 1,039.03 | 187.15 |
| blob | retained | 100 | read_range_middle128 | 50 / byte | 1 | 103,385 | 18,197 | 2,067.70 | 363.94 |
| blob | retained | 100 | read_range_past_eof | 1 / call | 1 | 96,375 | 11,560 | 96,375 | 11,560 |
| blob | retained | 100 | stats | 1 / call | 1 | 95,234 | 10,419 | 95,234 | 10,419 |
| blob | retained | 100,000 | append_byte | 1 / byte | 1 | 343,422 | 257,753 | 343,422 | 257,753 |
| blob | retained | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 392,017 | 306,348 | 24.50 | 19.15 |
| blob | retained | 100,000 | append_empty | 1 / call | 1 | 94,409 | 9,113 | 94,409 | 9,113 |
| blob | retained | 100,000 | builder_stats | 1 / call | 1 | 95,522 | 10,453 | 95,522 | 10,453 |
| blob | retained | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,333,629 | 1,248,186 | 13.34 | 12.48 |
| blob | retained | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,465,113 | 1,379,670 | 14.65 | 13.80 |
| blob | retained | 100,000 | cursor_prefix64 | 64 / byte | 1 | 103,974 | 18,531 | 1,624.59 | 289.55 |
| blob | retained | 100,000 | cursor_seek_eof | 1 / call | 1 | 97,069 | 12,000 | 97,069 | 12,000 |
| blob | retained | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 185,252 | 99,809 | 1,447.28 | 779.76 |
| blob | retained | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 95,884 | 10,815 | 95,884 | 10,815 |
| blob | retained | 100,000 | finish | 1 / call | 1 | 175,833 | 90,537 | 175,833 | 90,537 |
| blob | retained | 100,000 | finish_idempotent | 1 / call | 1 | 94,373 | 9,077 | 94,373 | 9,077 |
| blob | retained | 100,000 | is_empty | 1 / call | 1 | 95,775 | 10,706 | 95,775 | 10,706 |
| blob | retained | 100,000 | len | 1 / call | 1 | 95,783 | 10,714 | 95,783 | 10,714 |
| blob | retained | 100,000 | populate | 100,000 / byte | 7 | 3,193,918 | 2,593,496 | 31.94 | 25.93 |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,609 | 105,166 | 1,489.13 | 821.61 |
| blob | retained | 100,000 | read_range_eof | 1 / call | 1 | 96,194 | 11,125 | 96,194 | 11,125 |
| blob | retained | 100,000 | read_range_first64 | 64 / byte | 1 | 103,925 | 18,482 | 1,623.83 | 288.78 |
| blob | retained | 100,000 | read_range_full | 100,000 / byte | 1 | 1,781,632 | 1,696,189 | 17.82 | 16.96 |
| blob | retained | 100,000 | read_range_middle128 | 128 / byte | 1 | 184,675 | 99,232 | 1,442.77 | 775.25 |
| blob | retained | 100,000 | read_range_past_eof | 1 / call | 1 | 96,875 | 11,806 | 96,875 | 11,806 |
| blob | retained | 100,000 | stats | 1 / call | 1 | 95,708 | 10,639 | 95,708 | 10,639 |
| blob | stable | 100 | append_byte | 1 / byte | 1 | 343,494 | 257,753 | 343,494 | 257,753 |
| blob | stable | 100 | append_chunk16000 | 16,000 / byte | 1 | 551,282 | 465,390 | 34.46 | 29.09 |
| blob | stable | 100 | append_empty | 1 / call | 1 | 175,081 | 89,703 | 175,081 | 89,703 |
| blob | stable | 100 | builder_stats | 1 / call | 1 | 95,772 | 10,735 | 95,772 | 10,735 |
| blob | stable | 100 | cursor_full_chunk16000 | 100 / byte | 1 | 199,878 | 114,354 | 1,998.78 | 1,143.54 |
| blob | stable | 100 | cursor_full_chunk4096 | 100 / byte | 1 | 187,974 | 102,450 | 1,879.74 | 1,024.50 |
| blob | stable | 100 | cursor_prefix64 | 64 / byte | 1 | 183,970 | 98,446 | 2,874.53 | 1,538.22 |
| blob | stable | 100 | cursor_seek_eof | 1 / call | 1 | 97,612 | 12,461 | 97,612 | 12,461 |
| blob | stable | 100 | cursor_seek_middle128 | 50 / byte | 1 | 184,709 | 99,174 | 3,694.18 | 1,983.48 |
| blob | stable | 100 | cursor_seek_past_eof | 1 / call | 1 | 96,432 | 11,281 | 96,432 | 11,281 |
| blob | stable | 100 | finish | 1 / call | 1 | 256,505 | 171,127 | 256,505 | 171,127 |
| blob | stable | 100 | finish_idempotent | 1 / call | 1 | 174,820 | 89,556 | 174,820 | 89,556 |
| blob | stable | 100 | is_empty | 1 / call | 1 | 96,336 | 11,185 | 96,336 | 11,185 |
| blob | stable | 100 | len | 1 / call | 1 | 96,344 | 11,193 | 96,344 | 11,193 |
| blob | stable | 100 | populate | 100 / byte | 1 | 375,403 | 289,424 | 3,754.03 | 2,894.24 |
| blob | stable | 100 | read_range_chunk_boundary128 | 16 / byte | 1 | 183,250 | 97,732 | 11,453.12 | 6,108.25 |
| blob | stable | 100 | read_range_eof | 1 / call | 1 | 96,741 | 11,590 | 96,741 | 11,590 |
| blob | stable | 100 | read_range_first64 | 64 / byte | 1 | 183,921 | 98,397 | 2,873.77 | 1,537.45 |
| blob | stable | 100 | read_range_full | 100 / byte | 1 | 184,371 | 98,739 | 1,843.71 | 987.39 |
| blob | stable | 100 | read_range_middle128 | 50 / byte | 1 | 183,628 | 98,110 | 3,672.56 | 1,962.20 |
| blob | stable | 100 | read_range_past_eof | 1 / call | 1 | 97,410 | 12,259 | 97,410 | 12,259 |
| blob | stable | 100 | stats | 1 / call | 1 | 96,269 | 11,118 | 96,269 | 11,118 |
| blob | stable | 100,000 | append_byte | 1 / byte | 1 | 423,784 | 337,893 | 423,784 | 337,893 |
| blob | stable | 100,000 | append_chunk16000 | 16,000 / byte | 1 | 714,453 | 628,562 | 44.65 | 39.29 |
| blob | stable | 100,000 | append_empty | 1 / call | 1 | 175,352 | 89,834 | 175,352 | 89,834 |
| blob | stable | 100,000 | builder_stats | 1 / call | 1 | 96,493 | 11,088 | 96,493 | 11,088 |
| blob | stable | 100,000 | cursor_full_chunk16000 | 100,000 / byte | 1 | 1,411,705 | 1,325,939 | 14.12 | 13.26 |
| blob | stable | 100,000 | cursor_full_chunk4096 | 100,000 / byte | 1 | 1,537,501 | 1,451,735 | 15.38 | 14.52 |
| blob | stable | 100,000 | cursor_prefix64 | 64 / byte | 1 | 184,444 | 98,678 | 2,881.94 | 1,541.84 |
| blob | stable | 100,000 | cursor_seek_eof | 1 / call | 1 | 97,875 | 12,575 | 97,875 | 12,575 |
| blob | stable | 100,000 | cursor_seek_middle128 | 128 / byte | 1 | 265,501 | 179,827 | 2,074.23 | 1,404.90 |
| blob | stable | 100,000 | cursor_seek_past_eof | 1 / call | 1 | 96,690 | 11,390 | 96,690 | 11,390 |
| blob | stable | 100,000 | finish | 1 / call | 1 | 256,776 | 171,258 | 256,776 | 171,258 |
| blob | stable | 100,000 | finish_idempotent | 1 / call | 1 | 175,312 | 89,785 | 175,312 | 89,785 |
| blob | stable | 100,000 | is_empty | 1 / call | 1 | 96,705 | 11,414 | 96,705 | 11,414 |
| blob | stable | 100,000 | len | 1 / call | 1 | 96,713 | 11,422 | 96,713 | 11,422 |
| blob | stable | 100,000 | populate | 100,000 / byte | 7 | 3,971,722 | 3,369,404 | 39.72 | 33.69 |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 128 / byte | 1 | 190,712 | 104,933 | 1,489.94 | 819.79 |
| blob | stable | 100,000 | read_range_eof | 1 / call | 1 | 97,219 | 11,833 | 97,219 | 11,833 |
| blob | stable | 100,000 | read_range_first64 | 64 / byte | 1 | 184,389 | 98,629 | 2,881.08 | 1,541.08 |
| blob | stable | 100,000 | read_range_full | 100,000 / byte | 1 | 1,859,708 | 1,773,942 | 18.60 | 17.74 |
| blob | stable | 100,000 | read_range_middle128 | 128 / byte | 1 | 265,177 | 179,398 | 2,071.70 | 1,401.55 |
| blob | stable | 100,000 | read_range_past_eof | 1 / call | 1 | 97,681 | 12,381 | 97,681 | 12,381 |
| blob | stable | 100,000 | stats | 1 / call | 1 | 96,638 | 11,347 | 96,638 | 11,347 |
| bloom-filter | retained | 100 | capacity | 1 / calls | 1 | 95,223 | 10,333 | 95,223 | 10,333 |
| bloom-filter | retained | 100 | clear | 1 / calls | 1 | 175,881 | 90,491 | 175,881 | 90,491 |
| bloom-filter | retained | 100 | contains_hit_batch32 | 32 / queries | 1 | 183,880 | 98,637 | 5,746.25 | 3,082.41 |
| bloom-filter | retained | 100 | contains_hit_single | 1 / queries | 1 | 99,278 | 14,004 | 99,278 | 14,004 |
| bloom-filter | retained | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 171,340 | 86,097 | 5,354.38 | 2,690.53 |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 9,544,472 | 9,458,955 | 2,330.19 | 2,309.32 |
| bloom-filter | retained | 100 | contains_miss_single | 1 / absent queries | 1 | 98,894 | 13,620 | 98,894 | 13,620 |
| bloom-filter | retained | 100 | extend_duplicates32 | 32 / insertions | 1 | 175,059 | 89,430 | 5,470.59 | 2,794.69 |
| bloom-filter | retained | 100 | extend_new32 | 32 / insertions | 1 | 316,595 | 230,966 | 9,893.59 | 7,217.69 |
| bloom-filter | retained | 100 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 100 | insert_after_clear | 1 / insertions | 1 | 180,626 | 94,863 | 180,626 | 94,863 |
| bloom-filter | retained | 100 | insert_duplicate_single | 1 / insertions | 1 | 98,702 | 12,928 | 98,702 | 12,928 |
| bloom-filter | retained | 100 | insert_new_single | 1 / insertions | 1 | 180,625 | 94,851 | 180,625 | 94,851 |
| bloom-filter | retained | 100 | is_empty_cleared | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 100 | is_empty_populated | 1 / calls | 1 | 95,218 | 10,328 | 95,218 | 10,328 |
| bloom-filter | retained | 100 | new_empty | 1 / calls | 1 | 257,601 | 170,326 | 257,601 | 170,326 |
| bloom-filter | retained | 100 | populate | 100 / insertion | 1 | 655,679 | 569,936 | 6,556.79 | 5,699.36 |
| bloom-filter | retained | 100 | with_config | 1 / calls | 1 | 257,698 | 170,423 | 257,698 | 170,423 |
| bloom-filter | retained | 100,000 | capacity | 1 / calls | 1 | 95,343 | 10,453 | 95,343 | 10,453 |
| bloom-filter | retained | 100,000 | clear | 1 / calls | 1 | 175,881 | 90,491 | 175,881 | 90,491 |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 434,053 | 348,924 | 13,564.16 | 10,903.88 |
| bloom-filter | retained | 100,000 | contains_hit_single | 1 / queries | 1 | 179,591 | 94,317 | 179,591 | 94,317 |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 421,324 | 336,195 | 13,166.38 | 10,506.09 |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 11,081,154 | 10,995,637 | 2,705.36 | 2,684.48 |
| bloom-filter | retained | 100,000 | contains_miss_single | 1 / absent queries | 1 | 179,144 | 93,870 | 179,144 | 93,870 |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 425,215 | 339,441 | 13,287.97 | 10,607.53 |
| bloom-filter | retained | 100,000 | extend_new32 | 32 / insertions | 1 | 806,751 | 720,977 | 25,210.97 | 22,530.53 |
| bloom-filter | retained | 100,000 | info | 1 / calls | 1 | 95,271 | 10,381 | 95,271 | 10,381 |
| bloom-filter | retained | 100,000 | insert_after_clear | 1 / insertions | 1 | 340,946 | 255,183 | 340,946 | 255,183 |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,013 | 93,239 | 179,013 | 93,239 |
| bloom-filter | retained | 100,000 | insert_new_single | 1 / insertions | 1 | 340,936 | 255,162 | 340,936 | 255,162 |
| bloom-filter | retained | 100,000 | is_empty_cleared | 1 / calls | 1 | 95,329 | 10,439 | 95,329 | 10,439 |
| bloom-filter | retained | 100,000 | is_empty_populated | 1 / calls | 1 | 95,338 | 10,448 | 95,338 | 10,448 |
| bloom-filter | retained | 100,000 | new_empty | 1 / calls | 1 | 249,977 | 162,702 | 249,977 | 162,702 |
| bloom-filter | retained | 100,000 | populate | 100,000 / insertion | 196 | 605,040,653 | 588,234,094 | 6,050.41 | 5,882.34 |
| bloom-filter | retained | 100,000 | with_config | 1 / calls | 1 | 250,074 | 162,799 | 250,074 | 162,799 |
| bloom-filter | stable | 100 | capacity | 1 / calls | 1 | 96,274 | 11,048 | 96,274 | 11,048 |
| bloom-filter | stable | 100 | clear | 1 / calls | 1 | 256,828 | 171,216 | 256,828 | 171,216 |
| bloom-filter | stable | 100 | contains_hit_batch32 | 32 / queries | 1 | 260,206 | 174,627 | 8,131.44 | 5,457.09 |
| bloom-filter | stable | 100 | contains_hit_single | 1 / queries | 1 | 179,996 | 94,386 | 179,996 | 94,386 |
| bloom-filter | stable | 100 | contains_miss_batch32 | 32 / absent queries | 1 | 247,666 | 162,087 | 7,739.56 | 5,065.22 |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 8,925,433 | 8,839,580 | 2,179.06 | 2,158.10 |
| bloom-filter | stable | 100 | contains_miss_single | 1 / absent queries | 1 | 179,612 | 94,002 | 179,612 | 94,002 |
| bloom-filter | stable | 100 | extend_duplicates32 | 32 / insertions | 1 | 250,394 | 164,543 | 7,824.81 | 5,141.97 |
| bloom-filter | stable | 100 | extend_new32 | 32 / insertions | 1 | 468,954 | 383,103 | 14,654.81 | 11,971.97 |
| bloom-filter | stable | 100 | info | 1 / calls | 1 | 96,322 | 11,096 | 96,322 | 11,096 |
| bloom-filter | stable | 100 | insert_after_clear | 1 / insertions | 1 | 341,147 | 255,162 | 341,147 | 255,162 |
| bloom-filter | stable | 100 | insert_duplicate_single | 1 / insertions | 1 | 179,316 | 93,320 | 179,316 | 93,320 |
| bloom-filter | stable | 100 | insert_new_single | 1 / insertions | 1 | 341,146 | 255,150 | 341,146 | 255,150 |
| bloom-filter | stable | 100 | is_empty_cleared | 1 / calls | 1 | 96,389 | 11,163 | 96,389 | 11,163 |
| bloom-filter | stable | 100 | is_empty_populated | 1 / calls | 1 | 96,269 | 11,043 | 96,269 | 11,043 |
| bloom-filter | stable | 100 | new_empty | 1 / calls | 1 | 409,170 | 321,673 | 409,170 | 321,673 |
| bloom-filter | stable | 100 | populate | 100 / insertion | 1 | 789,988 | 703,909 | 7,899.88 | 7,039.09 |
| bloom-filter | stable | 100 | with_config | 1 / calls | 1 | 409,267 | 321,770 | 409,267 | 321,770 |
| bloom-filter | stable | 100,000 | capacity | 1 / calls | 1 | 96,394 | 11,168 | 96,394 | 11,168 |
| bloom-filter | stable | 100,000 | clear | 1 / calls | 1 | 256,828 | 171,216 | 256,828 | 171,216 |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 32 / queries | 1 | 427,142 | 341,677 | 13,348.19 | 10,677.41 |
| bloom-filter | stable | 100,000 | contains_hit_single | 1 / queries | 1 | 180,221 | 94,611 | 180,221 | 94,611 |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 32 / absent queries | 1 | 494,413 | 408,948 | 15,450.41 | 12,779.62 |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 4,096 / absent queries | 1 | 10,100,845 | 10,014,992 | 2,466.03 | 2,445.07 |
| bloom-filter | stable | 100,000 | contains_miss_single | 1 / absent queries | 1 | 179,774 | 94,164 | 179,774 | 94,164 |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 32 / insertions | 1 | 417,712 | 331,716 | 13,053.50 | 10,366.12 |
| bloom-filter | stable | 100,000 | extend_new32 | 32 / insertions | 1 | 956,272 | 870,276 | 29,883.50 | 27,196.12 |
| bloom-filter | stable | 100,000 | info | 1 / calls | 1 | 96,322 | 11,096 | 96,322 | 11,096 |
| bloom-filter | stable | 100,000 | insert_after_clear | 1 / insertions | 1 | 421,379 | 335,394 | 421,379 | 335,394 |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 1 / insertions | 1 | 179,539 | 93,543 | 179,539 | 93,543 |
| bloom-filter | stable | 100,000 | insert_new_single | 1 / insertions | 1 | 421,369 | 335,373 | 421,369 | 335,373 |
| bloom-filter | stable | 100,000 | is_empty_cleared | 1 / calls | 1 | 96,151 | 11,030 | 96,151 | 11,030 |
| bloom-filter | stable | 100,000 | is_empty_populated | 1 / calls | 1 | 96,389 | 11,163 | 96,389 | 11,163 |
| bloom-filter | stable | 100,000 | new_empty | 1 / calls | 1 | 409,170 | 321,673 | 409,170 | 321,673 |
| bloom-filter | stable | 100,000 | populate | 100,000 / insertion | 196 | 601,124,920 | 584,274,507 | 6,011.25 | 5,842.75 |
| bloom-filter | stable | 100,000 | with_config | 1 / calls | 1 | 409,267 | 321,770 | 409,267 | 321,770 |
| deque | retained | 100 | back | 1 / entry | 1 | 96,622 | 11,732 | 96,622 | 11,732 |
| deque | retained | 100 | front | 1 / entry | 1 | 96,596 | 11,706 | 96,596 | 11,706 |
| deque | retained | 100 | get_hit_batch32 | 32 / entry | 1 | 170,807 | 85,917 | 5,337.72 | 2,684.91 |
| deque | retained | 100 | get_hit_single | 1 / entry | 1 | 97,242 | 12,352 | 97,242 | 12,352 |
| deque | retained | 100 | get_miss_single | 1 / entry | 1 | 95,531 | 10,641 | 95,531 | 10,641 |
| deque | retained | 100 | is_empty | 1 / call | 1 | 95,197 | 10,307 | 95,197 | 10,307 |
| deque | retained | 100 | iter_all_false | 51 / entry | 1 | 123,237 | 38,347 | 2,416.41 | 751.90 |
| deque | retained | 100 | iter_all_true | 100 / entry | 1 | 148,166 | 63,276 | 1,481.66 | 632.76 |
| deque | retained | 100 | iter_any_hit | 51 / entry | 1 | 123,230 | 38,340 | 2,416.27 | 751.76 |
| deque | retained | 100 | iter_any_miss | 100 / entry | 1 | 148,159 | 63,269 | 1,481.59 | 632.69 |
| deque | retained | 100 | iter_find_middle | 51 / entry | 1 | 123,259 | 38,369 | 2,416.84 | 752.33 |
| deque | retained | 100 | iter_find_miss | 100 / entry | 1 | 148,188 | 63,298 | 1,481.88 | 632.98 |
| deque | retained | 100 | iter_from_end | 1 / call | 1 | 96,155 | 11,265 | 96,155 | 11,265 |
| deque | retained | 100 | iter_from_middle32 | 32 / entry | 1 | 112,815 | 27,925 | 3,525.47 | 872.66 |
| deque | retained | 100 | iter_full | 100 / entry | 1 | 146,531 | 61,641 | 1,465.31 | 616.41 |
| deque | retained | 100 | iter_prefix32 | 32 / entry | 1 | 112,308 | 27,418 | 3,509.62 | 856.81 |
| deque | retained | 100 | iter_read_page32 | 32 / entry | 1 | 102,287 | 17,397 | 3,196.47 | 543.66 |
| deque | retained | 100 | iter_remaining | 1 / call | 1 | 97,048 | 12,158 | 97,048 | 12,158 |
| deque | retained | 100 | iter_size_hint | 1 / call | 1 | 96,763 | 11,873 | 96,763 | 11,873 |
| deque | retained | 100 | iter_try_fold_full | 100 / entry | 1 | 146,153 | 61,263 | 1,461.53 | 612.63 |
| deque | retained | 100 | iter_try_next32 | 32 / entry | 1 | 112,216 | 27,326 | 3,506.75 | 853.94 |
| deque | retained | 100 | len | 1 / call | 1 | 95,204 | 10,314 | 95,204 | 10,314 |
| deque | retained | 100 | pop_back_batch32 | 32 / entry | 1 | 314,287 | 228,816 | 9,821.47 | 7,150.50 |
| deque | retained | 100 | pop_back_single | 1 / entry | 1 | 178,720 | 93,249 | 178,720 | 93,249 |
| deque | retained | 100 | pop_front_batch32 | 32 / entry | 1 | 323,381 | 237,910 | 10,105.66 | 7,434.69 |
| deque | retained | 100 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 100 | populate | 100 / entry | 1 | 640,076 | 554,860 | 6,400.76 | 5,548.60 |
| deque | retained | 100 | push_back_batch32 | 32 / entry | 1 | 317,610 | 232,139 | 9,925.31 | 7,254.34 |
| deque | retained | 100 | push_back_single | 1 / entry | 1 | 178,401 | 92,930 | 178,401 | 92,930 |
| deque | retained | 100 | push_front_batch32 | 32 / entry | 1 | 331,996 | 246,525 | 10,374.88 | 7,703.91 |
| deque | retained | 100 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 100 | read_page_end | 1 / call | 1 | 96,535 | 11,645 | 96,535 | 11,645 |
| deque | retained | 100 | read_page_middle32 | 32 / entry | 1 | 102,480 | 17,590 | 3,202.50 | 549.69 |
| deque | retained | 100 | read_page_tail32 | 8 / entry | 1 | 99,044 | 14,154 | 12,380.50 | 1,769.25 |
| deque | retained | 100 | truncate_front_budget256 | 100 / entry | 1 | 219,481 | 134,010 | 2,194.81 | 1,340.10 |
| deque | retained | 100 | truncate_front_budget32 | 32 / entry | 1 | 188,428 | 102,957 | 5,888.38 | 3,217.41 |
| deque | retained | 100 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
| deque | retained | 100,000 | back | 1 / entry | 1 | 176,742 | 91,852 | 176,742 | 91,852 |
| deque | retained | 100,000 | front | 1 / entry | 1 | 96,716 | 11,826 | 96,716 | 11,826 |
| deque | retained | 100,000 | get_hit_batch32 | 32 / entry | 1 | 1,397,783 | 1,312,893 | 43,680.72 | 41,027.91 |
| deque | retained | 100,000 | get_hit_single | 1 / entry | 1 | 257,966 | 173,076 | 257,966 | 173,076 |
| deque | retained | 100,000 | get_miss_single | 1 / entry | 1 | 95,531 | 10,641 | 95,531 | 10,641 |
| deque | retained | 100,000 | is_empty | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| deque | retained | 100,000 | iter_all_false | 50,001 / entry | 1 | 26,310,735 | 26,225,845 | 526.20 | 524.51 |
| deque | retained | 100,000 | iter_all_true | 100,000 / entry | 1 | 52,603,162 | 52,518,272 | 526.03 | 525.18 |
| deque | retained | 100,000 | iter_any_hit | 50,001 / entry | 1 | 26,310,728 | 26,225,838 | 526.20 | 524.51 |
| deque | retained | 100,000 | iter_any_miss | 100,000 / entry | 1 | 52,603,155 | 52,518,265 | 526.03 | 525.18 |
| deque | retained | 100,000 | iter_find_middle | 50,001 / entry | 1 | 26,310,757 | 26,225,867 | 526.20 | 524.51 |
| deque | retained | 100,000 | iter_find_miss | 100,000 / entry | 1 | 52,603,184 | 52,518,294 | 526.03 | 525.18 |
| deque | retained | 100,000 | iter_from_end | 1 / call | 1 | 96,155 | 11,265 | 96,155 | 11,265 |
| deque | retained | 100,000 | iter_from_middle32 | 32 / entry | 1 | 273,539 | 188,649 | 8,548.09 | 5,895.28 |
| deque | retained | 100,000 | iter_full | 100,000 / entry | 1 | 51,702,427 | 51,617,537 | 517.02 | 516.18 |
| deque | retained | 100,000 | iter_prefix32 | 32 / entry | 1 | 112,308 | 27,418 | 3,509.62 | 856.81 |
| deque | retained | 100,000 | iter_read_page32 | 32 / entry | 1 | 262,484 | 177,594 | 8,202.62 | 5,549.81 |
| deque | retained | 100,000 | iter_remaining | 1 / call | 1 | 257,772 | 172,882 | 257,772 | 172,882 |
| deque | retained | 100,000 | iter_size_hint | 1 / call | 1 | 257,487 | 172,597 | 257,487 | 172,597 |
| deque | retained | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 50,603,149 | 50,518,259 | 506.03 | 505.18 |
| deque | retained | 100,000 | iter_try_next32 | 32 / entry | 1 | 272,940 | 188,050 | 8,529.38 | 5,876.56 |
| deque | retained | 100,000 | len | 1 / call | 1 | 95,324 | 10,434 | 95,324 | 10,434 |
| deque | retained | 100,000 | pop_back_batch32 | 32 / entry | 1 | 636,552 | 551,081 | 19,892.25 | 17,221.28 |
| deque | retained | 100,000 | pop_back_single | 1 / entry | 1 | 258,840 | 173,369 | 258,840 | 173,369 |
| deque | retained | 100,000 | pop_front_batch32 | 32 / entry | 1 | 406,995 | 321,524 | 12,718.59 | 10,047.62 |
| deque | retained | 100,000 | pop_front_single | 1 / entry | 1 | 179,141 | 93,670 | 179,141 | 93,670 |
| deque | retained | 100,000 | populate | 100,000 / entry | 196 | 541,890,372 | 525,164,234 | 5,418.90 | 5,251.64 |
| deque | retained | 100,000 | push_back_batch32 | 32 / entry | 1 | 638,416 | 552,945 | 19,950.50 | 17,279.53 |
| deque | retained | 100,000 | push_back_single | 1 / entry | 1 | 338,401 | 252,930 | 338,401 | 252,930 |
| deque | retained | 100,000 | push_front_batch32 | 32 / entry | 1 | 572,802 | 487,331 | 17,900.06 | 15,229.09 |
| deque | retained | 100,000 | push_front_single | 1 / entry | 1 | 178,862 | 93,391 | 178,862 | 93,391 |
| deque | retained | 100,000 | read_page_end | 1 / call | 1 | 96,535 | 11,645 | 96,535 | 11,645 |
| deque | retained | 100,000 | read_page_middle32 | 32 / entry | 1 | 262,677 | 177,787 | 8,208.66 | 5,555.84 |
| deque | retained | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,044 | 94,154 | 22,380.50 | 11,769.25 |
| deque | retained | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 360,038 | 274,567 | 1,406.40 | 1,072.53 |
| deque | retained | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 271,831 | 186,360 | 8,494.72 | 5,823.75 |
| deque | retained | 100,000 | truncate_front_single | 1 / entry | 1 | 178,698 | 93,227 | 178,698 | 93,227 |
| deque | stable | 100 | back | 1 / entry | 1 | 177,469 | 92,357 | 177,469 | 92,357 |
| deque | stable | 100 | front | 1 / entry | 1 | 177,443 | 92,331 | 177,443 | 92,331 |
| deque | stable | 100 | get_hit_batch32 | 32 / entry | 1 | 251,365 | 166,139 | 7,855.16 | 5,191.84 |
| deque | stable | 100 | get_hit_single | 1 / entry | 1 | 177,890 | 92,778 | 177,890 | 92,778 |
| deque | stable | 100 | get_miss_single | 1 / entry | 1 | 96,251 | 11,139 | 96,251 | 11,139 |
| deque | stable | 100 | is_empty | 1 / call | 1 | 96,028 | 10,916 | 96,028 | 10,916 |
| deque | stable | 100 | iter_all_false | 51 / entry | 1 | 208,997 | 123,885 | 4,097.98 | 2,429.12 |
| deque | stable | 100 | iter_all_true | 100 / entry | 1 | 238,934 | 153,822 | 2,389.34 | 1,538.22 |
| deque | stable | 100 | iter_any_hit | 51 / entry | 1 | 208,990 | 123,878 | 4,097.84 | 2,428.98 |
| deque | stable | 100 | iter_any_miss | 100 / entry | 1 | 238,927 | 153,815 | 2,389.27 | 1,538.15 |
| deque | stable | 100 | iter_find_middle | 51 / entry | 1 | 209,015 | 123,894 | 4,098.33 | 2,429.29 |
| deque | stable | 100 | iter_find_miss | 100 / entry | 1 | 238,952 | 153,831 | 2,389.52 | 1,538.31 |
| deque | stable | 100 | iter_from_end | 1 / call | 1 | 177,012 | 91,786 | 177,012 | 91,786 |
| deque | stable | 100 | iter_from_middle32 | 32 / entry | 1 | 196,824 | 111,598 | 6,150.75 | 3,487.44 |
| deque | stable | 100 | iter_full | 100 / entry | 1 | 237,524 | 152,298 | 2,375.24 | 1,522.98 |
| deque | stable | 100 | iter_prefix32 | 32 / entry | 1 | 196,405 | 111,179 | 6,137.66 | 3,474.34 |
| deque | stable | 100 | iter_read_page32 | 32 / entry | 1 | 184,800 | 99,580 | 5,775 | 3,111.88 |
| deque | stable | 100 | iter_remaining | 1 / call | 1 | 177,592 | 92,480 | 177,592 | 92,480 |
| deque | stable | 100 | iter_size_hint | 1 / call | 1 | 177,532 | 92,306 | 177,532 | 92,306 |
| deque | stable | 100 | iter_try_fold_full | 100 / entry | 1 | 236,921 | 151,809 | 2,369.21 | 1,518.09 |
| deque | stable | 100 | iter_try_next32 | 32 / entry | 1 | 196,225 | 110,999 | 6,132.03 | 3,468.72 |
| deque | stable | 100 | len | 1 / call | 1 | 96,035 | 10,923 | 96,035 | 10,923 |
| deque | stable | 100 | pop_back_batch32 | 32 / entry | 1 | 474,713 | 389,020 | 14,834.78 | 12,156.88 |
| deque | stable | 100 | pop_back_single | 1 / entry | 1 | 259,679 | 173,986 | 259,679 | 173,986 |
| deque | stable | 100 | pop_front_batch32 | 32 / entry | 1 | 480,924 | 395,231 | 15,028.88 | 12,350.97 |
| deque | stable | 100 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 100 | populate | 100 / entry | 1 | 775,108 | 689,670 | 7,751.08 | 6,896.70 |
| deque | stable | 100 | push_back_batch32 | 32 / entry | 1 | 471,651 | 385,958 | 14,739.09 | 12,061.19 |
| deque | stable | 100 | push_back_single | 1 / entry | 1 | 339,163 | 253,470 | 339,163 | 253,470 |
| deque | stable | 100 | push_front_batch32 | 32 / entry | 1 | 483,154 | 397,461 | 15,098.56 | 12,420.66 |
| deque | stable | 100 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 100 | read_page_end | 1 / call | 1 | 177,392 | 92,166 | 177,392 | 92,166 |
| deque | stable | 100 | read_page_middle32 | 32 / entry | 1 | 184,993 | 99,773 | 5,781.03 | 3,117.91 |
| deque | stable | 100 | read_page_tail32 | 8 / entry | 1 | 179,832 | 94,619 | 22,479 | 11,827.38 |
| deque | stable | 100 | truncate_front_budget256 | 100 / entry | 1 | 376,124 | 290,431 | 3,761.24 | 2,904.31 |
| deque | stable | 100 | truncate_front_budget32 | 32 / entry | 1 | 348,254 | 262,561 | 10,882.94 | 8,205.03 |
| deque | stable | 100 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
| deque | stable | 100,000 | back | 1 / entry | 1 | 177,703 | 92,477 | 177,703 | 92,477 |
| deque | stable | 100,000 | front | 1 / entry | 1 | 177,677 | 92,451 | 177,677 | 92,451 |
| deque | stable | 100,000 | get_hit_batch32 | 32 / entry | 1 | 912,042 | 826,816 | 28,501.31 | 25,838 |
| deque | stable | 100,000 | get_hit_single | 1 / entry | 1 | 258,663 | 173,437 | 258,663 | 173,437 |
| deque | stable | 100,000 | get_miss_single | 1 / entry | 1 | 96,476 | 11,250 | 96,476 | 11,250 |
| deque | stable | 100,000 | is_empty | 1 / call | 1 | 96,262 | 11,036 | 96,262 | 11,036 |
| deque | stable | 100,000 | iter_all_false | 50,001 / entry | 1 | 31,454,152 | 31,368,926 | 629.07 | 627.37 |
| deque | stable | 100,000 | iter_all_true | 100,000 / entry | 1 | 62,729,019 | 62,643,793 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_any_hit | 50,001 / entry | 1 | 31,454,145 | 31,368,919 | 629.07 | 627.37 |
| deque | stable | 100,000 | iter_any_miss | 100,000 / entry | 1 | 62,729,012 | 62,643,786 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_find_middle | 50,001 / entry | 1 | 31,453,949 | 31,368,837 | 629.07 | 627.36 |
| deque | stable | 100,000 | iter_find_miss | 100,000 / entry | 1 | 62,728,816 | 62,643,704 | 627.29 | 626.44 |
| deque | stable | 100,000 | iter_from_end | 1 / call | 1 | 177,012 | 91,786 | 177,012 | 91,786 |
| deque | stable | 100,000 | iter_from_middle32 | 32 / entry | 1 | 277,372 | 192,146 | 8,667.88 | 6,004.56 |
| deque | stable | 100,000 | iter_full | 100,000 / entry | 1 | 61,828,284 | 61,743,058 | 618.28 | 617.43 |
| deque | stable | 100,000 | iter_prefix32 | 32 / entry | 1 | 196,405 | 111,179 | 6,137.66 | 3,474.34 |
| deque | stable | 100,000 | iter_read_page32 | 32 / entry | 1 | 264,282 | 179,056 | 8,258.81 | 5,595.50 |
| deque | stable | 100,000 | iter_remaining | 1 / call | 1 | 258,365 | 173,139 | 258,365 | 173,139 |
| deque | stable | 100,000 | iter_size_hint | 1 / call | 1 | 258,080 | 172,854 | 258,080 | 172,854 |
| deque | stable | 100,000 | iter_try_fold_full | 100,000 / entry | 1 | 60,729,006 | 60,643,780 | 607.29 | 606.44 |
| deque | stable | 100,000 | iter_try_next32 | 32 / entry | 1 | 276,773 | 191,547 | 8,649.16 | 5,985.84 |
| deque | stable | 100,000 | len | 1 / call | 1 | 96,269 | 11,043 | 96,269 | 11,043 |
| deque | stable | 100,000 | pop_back_batch32 | 32 / entry | 1 | 716,714 | 631,021 | 22,397.31 | 19,719.41 |
| deque | stable | 100,000 | pop_back_single | 1 / entry | 1 | 259,799 | 174,106 | 259,799 | 174,106 |
| deque | stable | 100,000 | pop_front_batch32 | 32 / entry | 1 | 563,950 | 478,257 | 17,623.44 | 14,945.53 |
| deque | stable | 100,000 | pop_front_single | 1 / entry | 1 | 340,007 | 254,314 | 340,007 | 254,314 |
| deque | stable | 100,000 | populate | 100,000 / entry | 196 | 550,946,320 | 534,176,670 | 5,509.46 | 5,341.77 |
| deque | stable | 100,000 | push_back_batch32 | 32 / entry | 1 | 632,281 | 546,588 | 19,758.78 | 17,080.88 |
| deque | stable | 100,000 | push_back_single | 1 / entry | 1 | 419,163 | 333,470 | 419,163 | 333,470 |
| deque | stable | 100,000 | push_front_batch32 | 32 / entry | 1 | 643,784 | 558,091 | 20,118.25 | 17,440.34 |
| deque | stable | 100,000 | push_front_single | 1 / entry | 1 | 339,531 | 253,838 | 339,531 | 253,838 |
| deque | stable | 100,000 | read_page_end | 1 / call | 1 | 177,392 | 92,166 | 177,392 | 92,166 |
| deque | stable | 100,000 | read_page_middle32 | 32 / entry | 1 | 264,475 | 179,249 | 8,264.84 | 5,601.53 |
| deque | stable | 100,000 | read_page_tail32 | 8 / entry | 1 | 179,947 | 94,835 | 22,493.38 | 11,854.38 |
| deque | stable | 100,000 | truncate_front_budget256 | 256 / entry | 1 | 510,876 | 425,183 | 1,995.61 | 1,660.87 |
| deque | stable | 100,000 | truncate_front_budget32 | 32 / entry | 1 | 431,069 | 345,376 | 13,470.91 | 10,793 |
| deque | stable | 100,000 | truncate_front_single | 1 / entry | 1 | 339,460 | 253,767 | 339,460 | 253,767 |
| hash-map | retained | 100 | all_false | 1 / calls | 1 | 110,334 | 25,060 | 110,334 | 25,060 |
| hash-map | retained | 100 | all_true | 1 / calls | 1 | 383,001 | 297,727 | 383,001 | 297,727 |
| hash-map | retained | 100 | any_false | 1 / calls | 1 | 383,053 | 297,779 | 383,053 | 297,779 |
| hash-map | retained | 100 | any_true | 1 / calls | 1 | 122,342 | 37,068 | 122,342 | 37,068 |
| hash-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 2,923,105 | 2,837,331 | 29,231.05 | 28,373.31 |
| hash-map | retained | 100 | clear_step32 | 32 / entries | 1 | 1,093,116 | 1,007,342 | 34,159.88 | 31,479.44 |
| hash-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 99,935 | 14,661 | 99,935 | 14,661 |
| hash-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 99,087 | 13,813 | 99,087 | 13,813 |
| hash-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 344,557 | 259,283 | 3,445.57 | 2,592.83 |
| hash-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 383,655 | 298,381 | 3,836.55 | 2,983.81 |
| hash-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 189,379 | 103,605 | 189,379 | 103,605 |
| hash-map | retained | 100 | edit_miss_single | 1 / calls | 1 | 102,400 | 16,626 | 102,400 | 16,626 |
| hash-map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 639,816 | 554,187 | 19,994.25 | 17,318.34 |
| hash-map | retained | 100 | find_hit | 1 / calls | 1 | 123,548 | 38,274 | 123,548 | 38,274 |
| hash-map | retained | 100 | find_miss | 1 / calls | 1 | 382,378 | 297,104 | 382,378 | 297,104 |
| hash-map | retained | 100 | fold_full | 100 / entries | 1 | 391,920 | 306,646 | 3,919.20 | 3,066.46 |
| hash-map | retained | 100 | for_each_full | 100 / entries | 1 | 384,674 | 299,400 | 3,846.74 | 2,994 |
| hash-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 203,504 | 118,261 | 6,359.50 | 3,695.66 |
| hash-map | retained | 100 | get_hit_single | 1 / calls | 1 | 100,066 | 14,792 | 100,066 | 14,792 |
| hash-map | retained | 100 | get_key_value_hit | 1 / calls | 1 | 101,099 | 15,825 | 101,099 | 15,825 |
| hash-map | retained | 100 | get_key_value_miss | 1 / calls | 1 | 99,699 | 14,425 | 99,699 | 14,425 |
| hash-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 178,992 | 93,749 | 5,593.50 | 2,929.66 |
| hash-map | retained | 100 | get_miss_single | 1 / calls | 1 | 99,132 | 13,858 | 99,132 | 13,858 |
| hash-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 188,128 | 102,354 | 188,128 | 102,354 |
| hash-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 743,010 | 657,267 | 23,219.06 | 20,539.59 |
| hash-map | retained | 100 | insert_new_single | 1 / calls | 1 | 198,401 | 112,627 | 198,401 | 112,627 |
| hash-map | retained | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 199,262 | 113,488 | 199,262 | 113,488 |
| hash-map | retained | 100 | is_empty | 1 / calls | 1 | 95,265 | 10,375 | 95,265 | 10,375 |
| hash-map | retained | 100 | iter_full | 100 / entries | 1 | 384,447 | 299,173 | 3,844.47 | 2,991.73 |
| hash-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 219,435 | 134,062 | 6,857.34 | 4,189.44 |
| hash-map | retained | 100 | keys_full | 100 / entries | 1 | 345,267 | 259,993 | 3,452.67 | 2,599.93 |
| hash-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 344,379 | 259,105 | 3,443.79 | 2,591.05 |
| hash-map | retained | 100 | len | 1 / calls | 1 | 95,272 | 10,382 | 95,272 | 10,382 |
| hash-map | retained | 100 | new_empty | 1 / calls | 1 | 247,495 | 160,220 | 247,495 | 160,220 |
| hash-map | retained | 100 | populate | 100 / entry | 1 | 2,081,226 | 1,995,035 | 20,812.26 | 19,950.35 |
| hash-map | retained | 100 | put_existing_single | 1 / calls | 1 | 187,414 | 101,640 | 187,414 | 101,640 |
| hash-map | retained | 100 | put_new_single | 1 / calls | 1 | 197,687 | 111,913 | 197,687 | 111,913 |
| hash-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 191,040 | 105,266 | 191,040 | 105,266 |
| hash-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 102,263 | 16,489 | 102,263 | 16,489 |
| hash-map | retained | 100 | replace_hit_single | 1 / calls | 1 | 189,389 | 103,615 | 189,389 | 103,615 |
| hash-map | retained | 100 | replace_miss_single | 1 / calls | 1 | 102,434 | 16,660 | 102,434 | 16,660 |
| hash-map | retained | 100 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 188,495 | 102,721 | 188,495 | 102,721 |
| hash-map | retained | 100 | swap_new_single | 1 / calls | 1 | 198,392 | 112,618 | 198,392 | 112,618 |
| hash-map | retained | 100 | take_hit_single | 1 / calls | 1 | 191,377 | 105,603 | 191,377 | 105,603 |
| hash-map | retained | 100 | take_miss_single | 1 / calls | 1 | 102,219 | 16,445 | 102,219 | 16,445 |
| hash-map | retained | 100 | try_extend_mixed32 | 32 / entries | 1 | 639,592 | 553,963 | 19,987.25 | 17,311.34 |
| hash-map | retained | 100 | try_next_full | 100 / entries | 1 | 384,250 | 298,976 | 3,842.50 | 2,989.76 |
| hash-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 344,049 | 258,775 | 3,440.49 | 2,587.75 |
| hash-map | retained | 100 | upsert_existing_single | 1 / calls | 1 | 189,015 | 103,241 | 189,015 | 103,241 |
| hash-map | retained | 100 | upsert_new_single | 1 / calls | 1 | 198,897 | 113,123 | 198,897 | 113,123 |
| hash-map | retained | 100 | values_full | 100 / entries | 1 | 384,065 | 298,791 | 3,840.65 | 2,987.91 |
| hash-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 383,040 | 297,766 | 3,830.40 | 2,977.66 |
| hash-map | retained | 100,000 | all_false | 1 / calls | 1 | 440,466 | 355,192 | 440,466 | 355,192 |
| hash-map | retained | 100,000 | all_true | 1 / calls | 1 | 392,524,198 | 392,438,924 | 392,524,198 | 392,438,924 |
| hash-map | retained | 100,000 | any_false | 1 / calls | 1 | 392,624,150 | 392,538,876 | 392,624,150 | 392,538,876 |
| hash-map | retained | 100,000 | any_true | 1 / calls | 1 | 125,157,748 | 125,072,474 | 125,157,748 | 125,072,474 |
| hash-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,037,360,064 | 11,028,954,223 | 110,373.60 | 110,289.54 |
| hash-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 6,809,106 | 6,723,332 | 212,784.56 | 210,104.12 |
| hash-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 421,222 | 335,948 | 421,222 | 335,948 |
| hash-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 340,500 | 255,226 | 340,500 | 255,226 |
| hash-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 355,923,150 | 355,837,876 | 3,559.23 | 3,558.38 |
| hash-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 395,023,148 | 394,937,874 | 3,950.23 | 3,949.38 |
| hash-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 594,550 | 508,776 | 594,550 | 508,776 |
| hash-map | retained | 100,000 | edit_miss_single | 1 / calls | 1 | 347,795 | 262,021 | 347,795 | 262,021 |
| hash-map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 8,493,714 | 8,407,582 | 265,428.56 | 262,736.94 |
| hash-map | retained | 100,000 | find_hit | 1 / calls | 1 | 125,133,799 | 125,048,525 | 125,133,799 | 125,048,525 |
| hash-map | retained | 100,000 | find_miss | 1 / calls | 1 | 392,523,455 | 392,438,181 | 392,523,455 | 392,438,181 |
| hash-map | retained | 100,000 | fold_full | 100,000 / entries | 1 | 402,123,397 | 402,038,123 | 4,021.23 | 4,020.38 |
| hash-map | retained | 100,000 | for_each_full | 100,000 / entries | 1 | 394,823,451 | 394,738,177 | 3,948.23 | 3,947.38 |
| hash-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 6,648,415 | 6,563,286 | 207,762.97 | 205,102.69 |
| hash-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 421,353 | 336,079 | 421,353 | 336,079 |
| hash-map | retained | 100,000 | get_key_value_hit | 1 / calls | 1 | 422,288 | 337,014 | 422,288 | 337,014 |
| hash-map | retained | 100,000 | get_key_value_miss | 1 / calls | 1 | 341,125 | 255,851 | 341,125 | 255,851 |
| hash-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 4,137,440 | 4,052,311 | 129,295 | 126,634.72 |
| hash-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 340,545 | 255,271 | 340,545 | 255,271 |
| hash-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 593,299 | 507,525 | 593,299 | 507,525 |
| hash-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 7,558,753 | 7,472,767 | 236,211.03 | 233,523.97 |
| hash-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 684,058 | 598,284 | 684,058 | 598,284 |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 833,016 | 746,784 | 833,016 | 746,784 |
| hash-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,385 | 10,495 | 95,385 | 10,495 |
| hash-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 395,422,624 | 395,337,350 | 3,954.23 | 3,953.37 |
| hash-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,732,152 | 2,646,758 | 85,379.75 | 82,711.19 |
| hash-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 355,922,944 | 355,837,670 | 3,559.23 | 3,558.38 |
| hash-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 355,423,472 | 355,338,198 | 3,554.23 | 3,553.38 |
| hash-map | retained | 100,000 | len | 1 / calls | 1 | 95,392 | 10,502 | 95,392 | 10,502 |
| hash-map | retained | 100,000 | new_empty | 1 / calls | 1 | 567,360 | 480,085 | 567,360 | 480,085 |
| hash-map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,320,569,485 | 6,303,666,766 | 63,205.69 | 63,036.67 |
| hash-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 592,585 | 506,811 | 592,585 | 506,811 |
| hash-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 683,344 | 597,570 | 683,344 | 597,570 |
| hash-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 676,876 | 591,102 | 676,876 | 591,102 |
| hash-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 347,658 | 261,884 | 347,658 | 261,884 |
| hash-map | retained | 100,000 | replace_hit_single | 1 / calls | 1 | 594,560 | 508,786 | 594,560 | 508,786 |
| hash-map | retained | 100,000 | replace_miss_single | 1 / calls | 1 | 347,829 | 262,055 | 347,829 | 262,055 |
| hash-map | retained | 100,000 | storage | 1 / calls | 1 | 94,441 | 9,551 | 94,441 | 9,551 |
| hash-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 593,666 | 507,892 | 593,666 | 507,892 |
| hash-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 684,049 | 598,275 | 684,049 | 598,275 |
| hash-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 677,213 | 591,439 | 677,213 | 591,439 |
| hash-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 347,614 | 261,840 | 347,614 | 261,840 |
| hash-map | retained | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 8,496,307 | 8,410,207 | 265,509.59 | 262,818.97 |
| hash-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 395,222,627 | 395,137,353 | 3,952.23 | 3,951.37 |
| hash-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 355,423,142 | 355,337,868 | 3,554.23 | 3,553.38 |
| hash-map | retained | 100,000 | upsert_existing_single | 1 / calls | 1 | 594,186 | 508,412 | 594,186 | 508,412 |
| hash-map | retained | 100,000 | upsert_new_single | 1 / calls | 1 | 684,556 | 598,782 | 684,556 | 598,782 |
| hash-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 395,022,642 | 394,937,368 | 3,950.23 | 3,949.37 |
| hash-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 394,423,133 | 394,337,859 | 3,944.23 | 3,943.38 |
| hash-map | stable | 100 | all_false | 1 / calls | 1 | 194,348 | 108,738 | 194,348 | 108,738 |
| hash-map | stable | 100 | all_true | 1 / calls | 1 | 529,768 | 444,158 | 529,768 | 444,158 |
| hash-map | stable | 100 | any_false | 1 / calls | 1 | 529,820 | 444,210 | 529,820 | 444,210 |
| hash-map | stable | 100 | any_true | 1 / calls | 1 | 209,206 | 123,596 | 209,206 | 123,596 |
| hash-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 3,353,339 | 3,267,229 | 33,533.39 | 32,672.29 |
| hash-map | stable | 100 | clear_step32 | 32 / entries | 1 | 1,341,468 | 1,255,358 | 41,920.88 | 39,229.94 |
| hash-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 183,494 | 97,998 | 183,494 | 97,998 |
| hash-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 182,510 | 97,014 | 182,510 | 97,014 |
| hash-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 480,895 | 395,285 | 4,808.95 | 3,952.85 |
| hash-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 530,393 | 444,783 | 5,303.93 | 4,447.83 |
| hash-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 353,089 | 266,979 | 353,089 | 266,979 |
| hash-map | stable | 100 | edit_miss_single | 1 / calls | 1 | 185,963 | 99,853 | 185,963 | 99,853 |
| hash-map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 833,198 | 747,233 | 26,037.44 | 23,351.03 |
| hash-map | stable | 100 | find_hit | 1 / calls | 1 | 210,412 | 124,802 | 210,412 | 124,802 |
| hash-map | stable | 100 | find_miss | 1 / calls | 1 | 529,145 | 443,535 | 529,145 | 443,535 |
| hash-map | stable | 100 | fold_full | 100 / entries | 1 | 538,687 | 453,077 | 5,386.87 | 4,530.77 |
| hash-map | stable | 100 | for_each_full | 100 / entries | 1 | 531,441 | 445,831 | 5,314.41 | 4,458.31 |
| hash-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 335,260 | 249,681 | 10,476.88 | 7,802.53 |
| hash-map | stable | 100 | get_hit_single | 1 / calls | 1 | 183,862 | 98,252 | 183,862 | 98,252 |
| hash-map | stable | 100 | get_key_value_hit | 1 / calls | 1 | 184,679 | 99,183 | 184,679 | 99,183 |
| hash-map | stable | 100 | get_key_value_miss | 1 / calls | 1 | 183,135 | 97,639 | 183,135 | 97,639 |
| hash-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 291,074 | 205,495 | 9,096.06 | 6,421.72 |
| hash-map | stable | 100 | get_miss_single | 1 / calls | 1 | 182,784 | 97,174 | 182,784 | 97,174 |
| hash-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 351,734 | 265,624 | 351,734 | 265,624 |
| hash-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 909,708 | 823,629 | 28,428.38 | 25,738.41 |
| hash-map | stable | 100 | insert_new_single | 1 / calls | 1 | 360,883 | 274,773 | 360,883 | 274,773 |
| hash-map | stable | 100 | insert_partition_boundary_probe | 1 / calls | 1 | 361,795 | 275,685 | 361,795 | 275,685 |
| hash-map | stable | 100 | is_empty | 1 / calls | 1 | 96,249 | 11,023 | 96,249 | 11,023 |
| hash-map | stable | 100 | iter_full | 100 / entries | 1 | 531,214 | 445,604 | 5,312.14 | 4,456.04 |
| hash-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 322,749 | 237,030 | 10,085.91 | 7,407.19 |
| hash-map | stable | 100 | keys_full | 100 / entries | 1 | 481,634 | 396,024 | 4,816.34 | 3,960.24 |
| hash-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 480,717 | 395,107 | 4,807.17 | 3,951.07 |
| hash-map | stable | 100 | len | 1 / calls | 1 | 96,256 | 11,030 | 96,256 | 11,030 |
| hash-map | stable | 100 | new_empty | 1 / calls | 1 | 400,966 | 313,469 | 400,966 | 313,469 |
| hash-map | stable | 100 | populate | 100 / entry | 1 | 2,105,346 | 2,018,825 | 21,053.46 | 20,188.25 |
| hash-map | stable | 100 | put_existing_single | 1 / calls | 1 | 351,020 | 264,910 | 351,020 | 264,910 |
| hash-map | stable | 100 | put_new_single | 1 / calls | 1 | 360,169 | 274,059 | 360,169 | 274,059 |
| hash-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 354,160 | 268,050 | 354,160 | 268,050 |
| hash-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 185,826 | 99,716 | 185,826 | 99,716 |
| hash-map | stable | 100 | replace_hit_single | 1 / calls | 1 | 353,099 | 266,989 | 353,099 | 266,989 |
| hash-map | stable | 100 | replace_miss_single | 1 / calls | 1 | 185,997 | 99,887 | 185,997 | 99,887 |
| hash-map | stable | 100 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 352,205 | 266,095 | 352,205 | 266,095 |
| hash-map | stable | 100 | swap_new_single | 1 / calls | 1 | 360,874 | 274,764 | 360,874 | 274,764 |
| hash-map | stable | 100 | take_hit_single | 1 / calls | 1 | 354,601 | 268,491 | 354,601 | 268,491 |
| hash-map | stable | 100 | take_miss_single | 1 / calls | 1 | 185,782 | 99,672 | 185,782 | 99,672 |
| hash-map | stable | 100 | try_extend_mixed32 | 32 / entries | 1 | 832,912 | 746,947 | 26,028.50 | 23,342.09 |
| hash-map | stable | 100 | try_next_full | 100 / entries | 1 | 531,017 | 445,407 | 5,310.17 | 4,454.07 |
| hash-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 480,387 | 394,777 | 4,803.87 | 3,947.77 |
| hash-map | stable | 100 | upsert_existing_single | 1 / calls | 1 | 352,725 | 266,615 | 352,725 | 266,615 |
| hash-map | stable | 100 | upsert_new_single | 1 / calls | 1 | 361,379 | 275,269 | 361,379 | 275,269 |
| hash-map | stable | 100 | values_full | 100 / entries | 1 | 530,832 | 445,222 | 5,308.32 | 4,452.22 |
| hash-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 529,778 | 444,168 | 5,297.78 | 4,441.68 |
| hash-map | stable | 100,000 | all_false | 1 / calls | 1 | 284,705 | 199,209 | 284,705 | 199,209 |
| hash-map | stable | 100,000 | all_true | 1 / calls | 1 | 486,317,907 | 486,232,411 | 486,317,907 | 486,232,411 |
| hash-map | stable | 100,000 | any_false | 1 / calls | 1 | 486,417,859 | 486,332,363 | 486,417,859 | 486,332,363 |
| hash-map | stable | 100,000 | any_true | 1 / calls | 1 | 148,743,621 | 148,658,125 | 148,743,621 | 148,658,125 |
| hash-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 11,664,110,476 | 11,655,682,899 | 116,641.10 | 116,556.83 |
| hash-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 7,289,477 | 7,203,481 | 227,796.16 | 225,108.78 |
| hash-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 186,525 | 100,884 | 186,525 | 100,884 |
| hash-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 185,667 | 100,026 | 185,667 | 100,026 |
| hash-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 439,349,724 | 439,264,114 | 4,393.50 | 4,392.64 |
| hash-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 488,849,722 | 488,764,112 | 4,888.50 | 4,887.64 |
| hash-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 439,495 | 353,499 | 439,495 | 353,499 |
| hash-map | stable | 100,000 | edit_miss_single | 1 / calls | 1 | 192,597 | 106,601 | 192,597 | 106,601 |
| hash-map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 6,087,340 | 6,000,862 | 190,229.38 | 187,526.94 |
| hash-map | stable | 100,000 | find_hit | 1 / calls | 1 | 148,719,681 | 148,634,185 | 148,719,681 | 148,634,185 |
| hash-map | stable | 100,000 | find_miss | 1 / calls | 1 | 486,317,398 | 486,231,788 | 486,317,398 | 486,231,788 |
| hash-map | stable | 100,000 | fold_full | 100,000 / entries | 1 | 495,917,340 | 495,831,730 | 4,959.17 | 4,958.32 |
| hash-map | stable | 100,000 | for_each_full | 100,000 / entries | 1 | 488,617,394 | 488,531,784 | 4,886.17 | 4,885.32 |
| hash-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 907,697 | 822,222 | 28,365.53 | 25,694.44 |
| hash-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 186,388 | 100,892 | 186,388 | 100,892 |
| hash-map | stable | 100,000 | get_key_value_hit | 1 / calls | 1 | 187,599 | 101,958 | 187,599 | 101,958 |
| hash-map | stable | 100,000 | get_key_value_miss | 1 / calls | 1 | 186,292 | 100,651 | 186,292 | 100,651 |
| hash-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 693,144 | 607,669 | 21,660.75 | 18,989.66 |
| hash-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 185,436 | 99,940 | 185,436 | 99,940 |
| hash-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 438,140 | 352,144 | 438,140 | 352,144 |
| hash-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 6,731,022 | 6,644,658 | 210,344.44 | 207,645.56 |
| hash-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 767,779 | 681,783 | 767,779 | 681,783 |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 1 / calls | 1 | 1,069,439 | 982,974 | 1,069,439 | 982,974 |
| hash-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,369 | 11,143 | 96,369 | 11,143 |
| hash-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 489,216,567 | 489,130,957 | 4,892.17 | 4,891.31 |
| hash-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,684,890 | 2,599,274 | 83,902.81 | 81,227.31 |
| hash-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 439,316,887 | 439,231,277 | 4,393.17 | 4,392.31 |
| hash-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 438,850,046 | 438,764,436 | 4,388.50 | 4,387.64 |
| hash-map | stable | 100,000 | len | 1 / calls | 1 | 96,376 | 11,150 | 96,376 | 11,150 |
| hash-map | stable | 100,000 | new_empty | 1 / calls | 1 | 400,966 | 313,469 | 400,966 | 313,469 |
| hash-map | stable | 100,000 | populate | 100,000 / entry | 196 | 6,460,523,445 | 6,443,550,132 | 64,605.23 | 64,435.50 |
| hash-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 437,651 | 351,541 | 437,651 | 351,541 |
| hash-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 767,290 | 681,180 | 767,290 | 681,180 |
| hash-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 680,911 | 594,915 | 680,911 | 594,915 |
| hash-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 192,460 | 106,464 | 192,460 | 106,464 |
| hash-map | stable | 100,000 | replace_hit_single | 1 / calls | 1 | 439,505 | 353,509 | 439,505 | 353,509 |
| hash-map | stable | 100,000 | replace_miss_single | 1 / calls | 1 | 192,631 | 106,635 | 192,631 | 106,635 |
| hash-map | stable | 100,000 | storage | 1 / calls | 1 | 95,425 | 10,199 | 95,425 | 10,199 |
| hash-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 438,611 | 352,615 | 438,611 | 352,615 |
| hash-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 767,770 | 681,774 | 767,770 | 681,774 |
| hash-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 681,352 | 595,356 | 681,352 | 595,356 |
| hash-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 192,416 | 106,420 | 192,416 | 106,420 |
| hash-map | stable | 100,000 | try_extend_mixed32 | 32 / entries | 1 | 6,081,591 | 5,995,258 | 190,049.72 | 187,351.81 |
| hash-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 489,016,570 | 488,930,960 | 4,890.17 | 4,889.31 |
| hash-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 438,849,716 | 438,764,106 | 4,388.50 | 4,387.64 |
| hash-map | stable | 100,000 | upsert_existing_single | 1 / calls | 1 | 439,131 | 353,135 | 439,131 | 353,135 |
| hash-map | stable | 100,000 | upsert_new_single | 1 / calls | 1 | 768,277 | 682,281 | 768,277 | 682,281 |
| hash-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 488,816,585 | 488,730,975 | 4,888.17 | 4,887.31 |
| hash-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 488,249,707 | 488,164,097 | 4,882.50 | 4,881.64 |
| map | retained | 100 | all_false_first | 1 / entries | 1 | 114,864 | 29,590 | 114,864 | 29,590 |
| map | retained | 100 | all_true_full | 100 / entries | 1 | 189,382 | 104,108 | 1,893.82 | 1,041.08 |
| map | retained | 100 | any_first | 1 / entries | 1 | 114,893 | 29,619 | 114,893 | 29,619 |
| map | retained | 100 | any_miss_full | 100 / entries | 1 | 190,303 | 105,029 | 1,903.03 | 1,050.29 |
| map | retained | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,341,622 | 2,255,848 | 23,416.22 | 22,558.48 |
| map | retained | 100 | clear_budget32 | 32 / entries | 1 | 656,704 | 570,930 | 20,522 | 17,841.56 |
| map | retained | 100 | collect_seek75_page32 | 25 / entries | 1 | 140,760 | 55,486 | 5,630.40 | 2,219.44 |
| map | retained | 100 | contains_key_hit | 1 / entries | 1 | 100,593 | 15,319 | 100,593 | 15,319 |
| map | retained | 100 | contains_key_miss | 1 / entries | 1 | 103,644 | 18,370 | 103,644 | 18,370 |
| map | retained | 100 | copied | 100 / entries | 1 | 4,910,409 | 4,822,736 | 49,104.09 | 48,227.36 |
| map | retained | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 4,856,310 | 4,770,536 | 48,563.10 | 47,705.36 |
| map | retained | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 124,924 | 39,650 | 4,996.96 | 1,586 |
| map | retained | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 134,643 | 49,369 | 5,385.72 | 1,974.76 |
| map | retained | 100 | edit_hit_single | 1 / entries | 1 | 212,211 | 126,437 | 212,211 | 126,437 |
| map | retained | 100 | edit_miss_single | 1 / entries | 1 | 115,181 | 29,407 | 115,181 | 29,407 |
| map | retained | 100 | extend_existing32 | 32 / entries | 1 | 1,364,103 | 1,278,329 | 42,628.22 | 39,947.78 |
| map | retained | 100 | extend_mixed32 | 32 / entries | 1 | 1,372,388 | 1,286,614 | 42,887.12 | 40,206.69 |
| map | retained | 100 | extend_new32 | 32 / entries | 1 | 1,677,597 | 1,591,823 | 52,424.91 | 49,744.47 |
| map | retained | 100 | filter_map_half | 100 / entries | 1 | 2,575,641 | 2,487,968 | 25,756.41 | 24,879.68 |
| map | retained | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,522,499 | 2,436,725 | 25,224.99 | 24,367.25 |
| map | retained | 100 | find_first | 1 / entries | 1 | 114,883 | 29,609 | 114,883 | 29,609 |
| map | retained | 100 | find_last | 100 / entries | 1 | 190,039 | 104,765 | 1,900.39 | 1,047.65 |
| map | retained | 100 | find_middle | 51 / entries | 1 | 149,952 | 64,678 | 2,940.24 | 1,268.20 |
| map | retained | 100 | find_miss_full | 100 / entries | 1 | 190,186 | 104,912 | 1,901.86 | 1,049.12 |
| map | retained | 100 | first | 1 / calls | 1 | 115,383 | 30,109 | 115,383 | 30,109 |
| map | retained | 100 | fold | 100 / entries | 1 | 198,210 | 112,936 | 1,982.10 | 1,129.36 |
| map | retained | 100 | for_each | 100 / entries | 1 | 190,370 | 105,096 | 1,903.70 | 1,050.96 |
| map | retained | 100 | from_iter | 100 / entries | 1 | 4,744,799 | 4,657,139 | 47,447.99 | 46,571.39 |
| map | retained | 100 | get_hit_batch32 | 32 / entries | 1 | 333,708 | 248,434 | 10,428.38 | 7,763.56 |
| map | retained | 100 | get_hit_single | 1 / entries | 1 | 101,051 | 15,777 | 101,051 | 15,777 |
| map | retained | 100 | get_key_value_hit | 1 / entries | 1 | 100,911 | 15,637 | 100,911 | 15,637 |
| map | retained | 100 | get_key_value_miss | 1 / entries | 1 | 103,586 | 18,312 | 103,586 | 18,312 |
| map | retained | 100 | get_miss_single | 1 / entries | 1 | 103,709 | 18,435 | 103,709 | 18,435 |
| map | retained | 100 | insert_existing_single | 1 / entries | 1 | 207,834 | 122,060 | 207,834 | 122,060 |
| map | retained | 100 | insert_new_single | 1 / entries | 1 | 211,374 | 125,600 | 211,374 | 125,600 |
| map | retained | 100 | is_empty | 1 / calls | 1 | 95,442 | 10,552 | 95,442 | 10,552 |
| map | retained | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 134,810 | 49,536 | 5,392.40 | 1,981.44 |
| map | retained | 100 | iter_full | 100 / entries | 1 | 192,128 | 106,854 | 1,921.28 | 1,068.54 |
| map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 134,882 | 49,608 | 4,215.06 | 1,550.25 |
| map | retained | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 140,671 | 55,397 | 4,395.97 | 1,731.16 |
| map | retained | 100 | iter_rev_full | 100 / entries | 1 | 201,821 | 116,547 | 2,018.21 | 1,165.47 |
| map | retained | 100 | iter_rev_prefix32 | 32 / entries | 1 | 144,853 | 59,579 | 4,526.66 | 1,861.84 |
| map | retained | 100 | keys_full | 100 / entries | 1 | 159,375 | 74,101 | 1,593.75 | 741.01 |
| map | retained | 100 | keys_prefix32 | 32 / entries | 1 | 122,985 | 37,711 | 3,843.28 | 1,178.47 |
| map | retained | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 131,364 | 46,090 | 5,254.56 | 1,843.60 |
| map | retained | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 126,009 | 40,735 | 5,040.36 | 1,629.40 |
| map | retained | 100 | keys_rev_full | 100 / entries | 1 | 167,249 | 81,975 | 1,672.49 | 819.75 |
| map | retained | 100 | keys_rev_prefix32 | 32 / entries | 1 | 131,219 | 45,945 | 4,100.59 | 1,435.78 |
| map | retained | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 125,953 | 40,679 | 5,038.12 | 1,627.16 |
| map | retained | 100 | last | 1 / calls | 1 | 117,723 | 32,449 | 117,723 | 32,449 |
| map | retained | 100 | len | 1 / calls | 1 | 95,440 | 10,550 | 95,440 | 10,550 |
| map | retained | 100 | new | 1 / calls | 1 | 244,271 | 157,009 | 244,271 | 157,009 |
| map | retained | 100 | pop_first | 1 / entries | 1 | 217,816 | 132,042 | 217,816 | 132,042 |
| map | retained | 100 | pop_last | 1 / entries | 1 | 210,710 | 124,936 | 210,710 | 124,936 |
| map | retained | 100 | populate | 100 / entry | 1 | 4,739,662 | 4,654,216 | 47,396.62 | 46,542.16 |
| map | retained | 100 | put_existing_single | 1 / entries | 1 | 207,144 | 121,370 | 207,144 | 121,370 |
| map | retained | 100 | put_new_single | 1 / entries | 1 | 210,684 | 124,910 | 210,684 | 124,910 |
| map | retained | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 145,724 | 60,450 | 5,828.96 | 2,418 |
| map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 139,639 | 54,365 | 5,585.56 | 2,174.60 |
| map | retained | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 131,616 | 46,342 | 5,264.64 | 1,853.68 |
| map | retained | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 125,779 | 40,505 | 5,031.16 | 1,620.20 |
| map | retained | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 144,522 | 59,248 | 5,780.88 | 2,369.92 |
| map | retained | 100 | read_page_seek75_page32 | 25 / entries | 1 | 138,680 | 53,406 | 5,547.20 | 2,136.24 |
| map | retained | 100 | remove_hit_single | 1 / entries | 1 | 291,030 | 205,256 | 291,030 | 205,256 |
| map | retained | 100 | remove_miss_single | 1 / entries | 1 | 115,178 | 29,404 | 115,178 | 29,404 |
| map | retained | 100 | replace_hit_single | 1 / entries | 1 | 212,164 | 126,390 | 212,164 | 126,390 |
| map | retained | 100 | replace_miss_single | 1 / entries | 1 | 115,126 | 29,352 | 115,126 | 29,352 |
| map | retained | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,189,027 | 4,103,253 | 41,890.27 | 41,032.53 |
| map | retained | 100 | retain_budget32 | 32 / entries | 1 | 971,196 | 885,422 | 30,349.88 | 27,669.44 |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 128,320 | 43,046 | 4,010 | 1,345.19 |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 140,447 | 55,173 | 4,388.97 | 1,724.16 |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 127,834 | 42,560 | 3,994.81 | 1,330 |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 127,824 | 42,550 | 3,994.50 | 1,329.69 |
| map | retained | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 139,549 | 54,275 | 4,360.91 | 1,696.09 |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 139,416 | 54,142 | 4,356.75 | 1,691.94 |
| map | retained | 100 | storage | 1 / calls | 1 | 94,508 | 9,618 | 94,508 | 9,618 |
| map | retained | 100 | swap_existing_single | 1 / entries | 1 | 208,264 | 122,490 | 208,264 | 122,490 |
| map | retained | 100 | swap_new_single | 1 / entries | 1 | 211,405 | 125,631 | 211,405 | 125,631 |
| map | retained | 100 | take_entry_hit_single | 1 / entries | 1 | 291,635 | 205,861 | 291,635 | 205,861 |
| map | retained | 100 | take_entry_miss_single | 1 / entries | 1 | 115,148 | 29,374 | 115,148 | 29,374 |
| map | retained | 100 | take_hit_single | 1 / entries | 1 | 291,419 | 205,645 | 291,419 | 205,645 |
| map | retained | 100 | take_miss_single | 1 / entries | 1 | 115,161 | 29,387 | 115,161 | 29,387 |
| map | retained | 100 | try_extend_new32 | 32 / entries | 1 | 1,677,381 | 1,591,607 | 52,418.16 | 49,737.72 |
| map | retained | 100 | try_fold_full | 100 / entries | 1 | 290,276 | 205,002 | 2,902.76 | 2,050.02 |
| map | retained | 100 | try_fold_prefix32 | 32 / entries | 1 | 166,526 | 81,252 | 5,203.94 | 2,539.12 |
| map | retained | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 124,445 | 39,171 | 4,977.80 | 1,566.84 |
| map | retained | 100 | try_next_seek75_page32 | 25 / entries | 1 | 134,317 | 49,043 | 5,372.68 | 1,961.72 |
| map | retained | 100 | upsert_existing_single | 1 / entries | 1 | 212,215 | 126,441 | 212,215 | 126,441 |
| map | retained | 100 | upsert_new_single | 1 / entries | 1 | 229,946 | 144,172 | 229,946 | 144,172 |
| map | retained | 100 | values_full | 100 / entries | 1 | 191,194 | 105,920 | 1,911.94 | 1,059.20 |
| map | retained | 100 | values_prefix32 | 32 / entries | 1 | 134,288 | 49,014 | 4,196.50 | 1,531.69 |
| map | retained | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 134,170 | 48,896 | 5,366.80 | 1,955.84 |
| map | retained | 100,000 | all_false_first | 1 / entries | 1 | 193,035 | 107,761 | 193,035 | 107,761 |
| map | retained | 100,000 | all_true_full | 100,000 / entries | 1 | 95,311,805 | 95,226,531 | 953.12 | 952.27 |
| map | retained | 100,000 | any_first | 1 / entries | 1 | 193,064 | 107,790 | 193,064 | 107,790 |
| map | retained | 100,000 | any_miss_full | 100,000 / entries | 1 | 96,211,826 | 96,126,552 | 962.12 | 961.27 |
| map | retained | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 5,551,253,588 | 5,542,847,736 | 55,512.54 | 55,428.48 |
| map | retained | 100,000 | clear_budget32 | 32 / entries | 1 | 3,210,158 | 3,124,384 | 100,317.44 | 97,637 |
| map | retained | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 798,456 | 713,182 | 24,951.75 | 22,286.94 |
| map | retained | 100,000 | contains_key_hit | 1 / entries | 1 | 351,270 | 265,996 | 351,270 | 265,996 |
| map | retained | 100,000 | contains_key_miss | 1 / entries | 1 | 344,354 | 259,080 | 344,354 | 259,080 |
| map | retained | 100,000 | copied | 100,000 / entries | 1 | 5,038,386,164 | 5,038,298,497 | 50,383.86 | 50,382.98 |
| map | retained | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 5,607,222,458 | 5,598,816,606 | 56,072.22 | 55,988.17 |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 538,233 | 452,959 | 16,819.78 | 14,154.97 |
| map | retained | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 791,434 | 706,160 | 24,732.31 | 22,067.50 |
| map | retained | 100,000 | edit_hit_single | 1 / entries | 1 | 708,512 | 622,738 | 708,512 | 622,738 |
| map | retained | 100,000 | edit_miss_single | 1 / entries | 1 | 356,078 | 270,304 | 356,078 | 270,304 |
| map | retained | 100,000 | extend_existing32 | 32 / entries | 1 | 9,063,319 | 8,977,545 | 283,228.72 | 280,548.28 |
| map | retained | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,300,648 | 2,214,874 | 71,895.25 | 69,214.81 |
| map | retained | 100,000 | extend_new32 | 32 / entries | 1 | 2,950,031 | 2,864,257 | 92,188.47 | 89,508.03 |
| map | retained | 100,000 | filter_map_half | 100,000 / entries | 1 | 2,559,586,641 | 2,559,498,974 | 25,595.87 | 25,594.99 |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,088,640,329 | 3,080,234,477 | 30,886.40 | 30,802.34 |
| map | retained | 100,000 | find_first | 1 / entries | 1 | 193,054 | 107,780 | 193,054 | 107,780 |
| map | retained | 100,000 | find_last | 100,000 / entries | 1 | 96,111,662 | 96,026,388 | 961.12 | 960.26 |
| map | retained | 100,000 | find_middle | 50,001 / entries | 1 | 52,515,307 | 52,430,033 | 1,050.29 | 1,048.58 |
| map | retained | 100,000 | find_miss_full | 100,000 / entries | 1 | 96,111,809 | 96,026,535 | 961.12 | 960.27 |
| map | retained | 100,000 | first | 1 / calls | 1 | 193,554 | 108,280 | 193,554 | 108,280 |
| map | retained | 100,000 | fold | 100,000 / entries | 1 | 104,311,624 | 104,226,350 | 1,043.12 | 1,042.26 |
| map | retained | 100,000 | for_each | 100,000 / entries | 1 | 97,011,084 | 96,925,810 | 970.11 | 969.26 |
| map | retained | 100,000 | from_iter | 100,000 / entries | 1 | 5,039,355,463 | 5,039,267,759 | 50,393.55 | 50,392.68 |
| map | retained | 100,000 | get_hit_batch32 | 32 / entries | 1 | 4,538,999 | 4,453,870 | 141,843.72 | 139,183.44 |
| map | retained | 100,000 | get_hit_single | 1 / entries | 1 | 431,719 | 346,445 | 431,719 | 346,445 |
| map | retained | 100,000 | get_key_value_hit | 1 / entries | 1 | 431,585 | 346,311 | 431,585 | 346,311 |
| map | retained | 100,000 | get_key_value_miss | 1 / entries | 1 | 344,293 | 259,019 | 344,293 | 259,019 |
| map | retained | 100,000 | get_miss_single | 1 / entries | 1 | 344,410 | 259,136 | 344,410 | 259,136 |
| map | retained | 100,000 | insert_existing_single | 1 / entries | 1 | 707,132 | 621,358 | 707,132 | 621,358 |
| map | retained | 100,000 | insert_new_single | 1 / entries | 1 | 692,686 | 606,912 | 692,686 | 606,912 |
| map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,451 | 10,561 | 95,451 | 10,561 |
| map | retained | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 791,657 | 706,383 | 24,739.28 | 22,074.47 |
| map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 98,211,642 | 98,126,368 | 982.12 | 981.26 |
| map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 373,822 | 288,548 | 11,681.94 | 9,017.12 |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 664,629 | 579,355 | 20,769.66 | 18,104.84 |
| map | retained | 100,000 | iter_rev_full | 100,000 / entries | 1 | 101,893,783 | 101,808,509 | 1,018.94 | 1,018.09 |
| map | retained | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 587,877 | 502,603 | 18,371.16 | 15,706.34 |
| map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 67,417,564 | 67,332,290 | 674.18 | 673.32 |
| map | retained | 100,000 | keys_prefix32 | 32 / entries | 1 | 282,284 | 197,010 | 8,821.38 | 6,156.56 |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 578,678 | 493,404 | 18,083.69 | 15,418.88 |
| map | retained | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 539,383 | 454,109 | 16,855.72 | 14,190.91 |
| map | retained | 100,000 | keys_rev_full | 100,000 / entries | 1 | 70,012,663 | 69,927,389 | 700.13 | 699.27 |
| map | retained | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 494,464 | 409,190 | 15,452 | 12,787.19 |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 539,579 | 454,305 | 16,861.84 | 14,197.03 |
| map | retained | 100,000 | last | 1 / calls | 1 | 366,332 | 281,058 | 366,332 | 281,058 |
| map | retained | 100,000 | len | 1 / calls | 1 | 95,449 | 10,559 | 95,449 | 10,559 |
| map | retained | 100,000 | new | 1 / calls | 1 | 244,326 | 157,020 | 244,326 | 157,020 |
| map | retained | 100,000 | pop_first | 1 / entries | 1 | 291,219 | 205,445 | 291,219 | 205,445 |
| map | retained | 100,000 | pop_last | 1 / entries | 1 | 536,947 | 451,173 | 536,947 | 451,173 |
| map | retained | 100,000 | populate | 100,000 / entry | 196 | 6,907,093,506 | 6,890,036,398 | 69,070.94 | 68,900.36 |
| map | retained | 100,000 | put_existing_single | 1 / entries | 1 | 706,442 | 620,668 | 706,442 | 620,668 |
| map | retained | 100,000 | put_new_single | 1 / entries | 1 | 691,996 | 606,222 | 691,996 | 606,222 |
| map | retained | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 836,858 | 751,584 | 26,151.81 | 23,487 |
| map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 796,909 | 711,635 | 24,903.41 | 22,238.59 |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 579,984 | 494,710 | 18,124.50 | 15,459.69 |
| map | retained | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 539,284 | 454,010 | 16,852.62 | 14,187.81 |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 836,585 | 751,311 | 26,143.28 | 23,478.47 |
| map | retained | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 795,851 | 710,577 | 24,870.34 | 22,205.53 |
| map | retained | 100,000 | remove_hit_single | 1 / entries | 1 | 545,377 | 459,603 | 545,377 | 459,603 |
| map | retained | 100,000 | remove_miss_single | 1 / entries | 1 | 356,375 | 270,601 | 356,375 | 270,601 |
| map | retained | 100,000 | replace_hit_single | 1 / entries | 1 | 708,465 | 622,691 | 708,465 | 622,691 |
| map | retained | 100,000 | replace_miss_single | 1 / entries | 1 | 356,023 | 270,249 | 356,023 | 270,249 |
| map | retained | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 5,897,849,835 | 5,889,443,983 | 58,978.50 | 58,894.44 |
| map | retained | 100,000 | retain_budget32 | 32 / entries | 1 | 2,034,380 | 1,948,606 | 63,574.38 | 60,893.94 |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 492,164 | 406,890 | 15,380.12 | 12,715.31 |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 665,119 | 579,845 | 20,784.97 | 18,120.16 |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 491,678 | 406,404 | 15,364.94 | 12,700.12 |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 491,668 | 406,394 | 15,364.62 | 12,699.81 |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 663,507 | 578,233 | 20,734.59 | 18,069.78 |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 664,088 | 578,814 | 20,752.75 | 18,087.94 |
| map | retained | 100,000 | storage | 1 / calls | 1 | 94,508 | 9,618 | 94,508 | 9,618 |
| map | retained | 100,000 | swap_existing_single | 1 / entries | 1 | 707,563 | 621,789 | 707,563 | 621,789 |
| map | retained | 100,000 | swap_new_single | 1 / entries | 1 | 692,718 | 606,944 | 692,718 | 606,944 |
| map | retained | 100,000 | take_entry_hit_single | 1 / entries | 1 | 626,043 | 540,269 | 626,043 | 540,269 |
| map | retained | 100,000 | take_entry_miss_single | 1 / entries | 1 | 356,842 | 271,068 | 356,842 | 271,068 |
| map | retained | 100,000 | take_hit_single | 1 / entries | 1 | 625,767 | 539,993 | 625,767 | 539,993 |
| map | retained | 100,000 | take_miss_single | 1 / entries | 1 | 356,359 | 270,585 | 356,359 | 270,585 |
| map | retained | 100,000 | try_extend_new32 | 32 / entries | 1 | 2,956,666 | 2,870,892 | 92,395.81 | 89,715.38 |
| map | retained | 100,000 | try_fold_full | 100,000 / entries | 1 | 196,011,990 | 195,926,716 | 1,960.12 | 1,959.27 |
| map | retained | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 405,466 | 320,192 | 12,670.81 | 10,006 |
| map | retained | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 537,725 | 452,451 | 16,803.91 | 14,139.09 |
| map | retained | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 791,111 | 705,837 | 24,722.22 | 22,057.41 |
| map | retained | 100,000 | upsert_existing_single | 1 / entries | 1 | 708,516 | 622,742 | 708,516 | 622,742 |
| map | retained | 100,000 | upsert_new_single | 1 / entries | 1 | 712,155 | 626,381 | 712,155 | 626,381 |
| map | retained | 100,000 | values_full | 100,000 / entries | 1 | 97,711,208 | 97,625,934 | 977.11 | 976.26 |
| map | retained | 100,000 | values_prefix32 | 32 / entries | 1 | 373,228 | 287,954 | 11,663.38 | 8,998.56 |
| map | retained | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 790,944 | 705,670 | 24,717 | 22,052.19 |
| map | stable | 100 | all_false_first | 1 / entries | 1 | 204,487 | 118,874 | 204,487 | 118,874 |
| map | stable | 100 | all_true_full | 100 / entries | 1 | 281,789 | 196,176 | 2,817.89 | 1,961.76 |
| map | stable | 100 | any_first | 1 / entries | 1 | 204,516 | 118,903 | 204,516 | 118,903 |
| map | stable | 100 | any_miss_full | 100 / entries | 1 | 282,710 | 197,097 | 2,827.10 | 1,970.97 |
| map | stable | 100 | clear_all_bounded1024 | 100 / entries | 1 | 2,605,006 | 2,518,893 | 26,050.06 | 25,188.93 |
| map | stable | 100 | clear_budget32 | 32 / entries | 1 | 860,319 | 774,206 | 26,884.97 | 24,193.94 |
| map | stable | 100 | collect_seek75_page32 | 25 / entries | 1 | 231,079 | 145,466 | 9,243.16 | 5,818.64 |
| map | stable | 100 | contains_key_hit | 1 / entries | 1 | 190,304 | 104,691 | 190,304 | 104,691 |
| map | stable | 100 | contains_key_miss | 1 / entries | 1 | 193,355 | 107,742 | 193,355 | 107,742 |
| map | stable | 100 | copied | 100 / entries | 1 | 5,372,018 | 5,284,006 | 53,720.18 | 52,840.06 |
| map | stable | 100 | copy_into_all_bounded1024 | 100 / entries | 1 | 5,323,055 | 5,236,942 | 53,230.55 | 52,369.42 |
| map | stable | 100 | cursor_keys_seek75_page32 | 25 / entries | 1 | 215,419 | 129,806 | 8,616.76 | 5,192.24 |
| map | stable | 100 | cursor_values_seek75_page32 | 25 / entries | 1 | 224,962 | 139,349 | 8,998.48 | 5,573.96 |
| map | stable | 100 | edit_hit_single | 1 / entries | 1 | 381,762 | 295,649 | 381,762 | 295,649 |
| map | stable | 100 | edit_miss_single | 1 / entries | 1 | 204,814 | 118,701 | 204,814 | 118,701 |
| map | stable | 100 | extend_existing32 | 32 / entries | 1 | 1,746,520 | 1,660,407 | 54,578.75 | 51,887.72 |
| map | stable | 100 | extend_mixed32 | 32 / entries | 1 | 1,754,805 | 1,668,692 | 54,837.66 | 52,146.62 |
| map | stable | 100 | extend_new32 | 32 / entries | 1 | 2,056,895 | 1,970,782 | 64,277.97 | 61,586.94 |
| map | stable | 100 | filter_map_half | 100 / entries | 1 | 2,696,213 | 2,608,201 | 26,962.13 | 26,082.01 |
| map | stable | 100 | filter_map_into_all_bounded1024 | 100 / entries | 1 | 2,646,297 | 2,560,184 | 26,462.97 | 25,601.84 |
| map | stable | 100 | find_first | 1 / entries | 1 | 204,506 | 118,893 | 204,506 | 118,893 |
| map | stable | 100 | find_last | 100 / entries | 1 | 282,446 | 196,833 | 2,824.46 | 1,968.33 |
| map | stable | 100 | find_middle | 51 / entries | 1 | 240,967 | 155,354 | 4,724.84 | 3,046.16 |
| map | stable | 100 | find_miss_full | 100 / entries | 1 | 282,593 | 196,980 | 2,825.93 | 1,969.80 |
| map | stable | 100 | first | 1 / calls | 1 | 205,006 | 119,393 | 205,006 | 119,393 |
| map | stable | 100 | fold | 100 / entries | 1 | 290,617 | 205,004 | 2,906.17 | 2,050.04 |
| map | stable | 100 | for_each | 100 / entries | 1 | 282,777 | 197,164 | 2,827.77 | 1,971.64 |
| map | stable | 100 | from_iter | 100 / entries | 1 | 5,179,857 | 5,091,858 | 51,798.57 | 50,918.58 |
| map | stable | 100 | get_hit_batch32 | 32 / entries | 1 | 667,307 | 581,694 | 20,853.34 | 18,177.94 |
| map | stable | 100 | get_hit_single | 1 / entries | 1 | 190,866 | 105,253 | 190,866 | 105,253 |
| map | stable | 100 | get_key_value_hit | 1 / entries | 1 | 190,726 | 105,113 | 190,726 | 105,113 |
| map | stable | 100 | get_key_value_miss | 1 / entries | 1 | 193,297 | 107,684 | 193,297 | 107,684 |
| map | stable | 100 | get_miss_single | 1 / entries | 1 | 193,420 | 107,807 | 193,420 | 107,807 |
| map | stable | 100 | insert_existing_single | 1 / entries | 1 | 377,281 | 291,168 | 377,281 | 291,168 |
| map | stable | 100 | insert_new_single | 1 / entries | 1 | 380,821 | 294,708 | 380,821 | 294,708 |
| map | stable | 100 | is_empty | 1 / calls | 1 | 96,312 | 11,200 | 96,312 | 11,200 |
| map | stable | 100 | iter_from_seek75_page32 | 25 / entries | 1 | 225,129 | 139,516 | 9,005.16 | 5,580.64 |
| map | stable | 100 | iter_full | 100 / entries | 1 | 284,535 | 198,922 | 2,845.35 | 1,989.22 |
| map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 225,201 | 139,588 | 7,037.53 | 4,362.12 |
| map | stable | 100 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 230,990 | 145,377 | 7,218.44 | 4,543.03 |
| map | stable | 100 | iter_rev_full | 100 / entries | 1 | 294,228 | 208,615 | 2,942.28 | 2,086.15 |
| map | stable | 100 | iter_rev_prefix32 | 32 / entries | 1 | 235,172 | 149,559 | 7,349.12 | 4,673.72 |
| map | stable | 100 | keys_full | 100 / entries | 1 | 252,222 | 166,609 | 2,522.22 | 1,666.09 |
| map | stable | 100 | keys_prefix32 | 32 / entries | 1 | 213,480 | 127,867 | 6,671.25 | 3,995.84 |
| map | stable | 100 | keys_range_rev_seek75_page32 | 25 / entries | 1 | 221,859 | 136,246 | 8,874.36 | 5,449.84 |
| map | stable | 100 | keys_range_seek75_page32 | 25 / entries | 1 | 216,504 | 130,891 | 8,660.16 | 5,235.64 |
| map | stable | 100 | keys_rev_full | 100 / entries | 1 | 260,096 | 174,483 | 2,600.96 | 1,744.83 |
| map | stable | 100 | keys_rev_prefix32 | 32 / entries | 1 | 221,714 | 136,101 | 6,928.56 | 4,253.16 |
| map | stable | 100 | keys_try_next_seek75_page32 | 25 / entries | 1 | 216,448 | 130,835 | 8,657.92 | 5,233.40 |
| map | stable | 100 | last | 1 / calls | 1 | 207,538 | 121,925 | 207,538 | 121,925 |
| map | stable | 100 | len | 1 / calls | 1 | 96,310 | 11,198 | 96,310 | 11,198 |
| map | stable | 100 | new | 1 / calls | 1 | 401,693 | 314,095 | 401,693 | 314,095 |
| map | stable | 100 | pop_first | 1 / entries | 1 | 387,460 | 301,347 | 387,460 | 301,347 |
| map | stable | 100 | pop_last | 1 / entries | 1 | 380,350 | 294,237 | 380,350 | 294,237 |
| map | stable | 100 | populate | 100 / entry | 1 | 5,244,473 | 5,158,569 | 52,444.73 | 51,585.69 |
| map | stable | 100 | put_existing_single | 1 / entries | 1 | 376,591 | 290,478 | 376,591 | 290,478 |
| map | stable | 100 | put_new_single | 1 / entries | 1 | 380,131 | 294,018 | 380,131 | 294,018 |
| map | stable | 100 | range_rev_seek75_page32 | 25 / entries | 1 | 239,641 | 154,028 | 9,585.64 | 6,161.12 |
| map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 233,556 | 147,943 | 9,342.24 | 5,917.72 |
| map | stable | 100 | read_keys_rev_seek75_page32 | 25 / entries | 1 | 222,111 | 136,498 | 8,884.44 | 5,459.92 |
| map | stable | 100 | read_keys_seek75_page32 | 25 / entries | 1 | 216,274 | 130,661 | 8,650.96 | 5,226.44 |
| map | stable | 100 | read_page_rev_seek75_page32 | 25 / entries | 1 | 238,439 | 152,826 | 9,537.56 | 6,113.04 |
| map | stable | 100 | read_page_seek75_page32 | 25 / entries | 1 | 232,597 | 146,984 | 9,303.88 | 5,879.36 |
| map | stable | 100 | remove_hit_single | 1 / entries | 1 | 467,686 | 381,573 | 467,686 | 381,573 |
| map | stable | 100 | remove_miss_single | 1 / entries | 1 | 204,811 | 118,698 | 204,811 | 118,698 |
| map | stable | 100 | replace_hit_single | 1 / entries | 1 | 381,715 | 295,602 | 381,715 | 295,602 |
| map | stable | 100 | replace_miss_single | 1 / entries | 1 | 204,759 | 118,646 | 204,759 | 118,646 |
| map | stable | 100 | retain_all_bounded1024 | 100 / entries | 1 | 4,885,568 | 4,799,455 | 48,855.68 | 47,994.55 |
| map | stable | 100 | retain_budget32 | 32 / entries | 1 | 1,256,624 | 1,170,511 | 39,269.50 | 36,578.47 |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 218,815 | 133,202 | 6,837.97 | 4,162.56 |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 230,766 | 145,153 | 7,211.44 | 4,536.03 |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 218,329 | 132,716 | 6,822.78 | 4,147.38 |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 218,319 | 132,706 | 6,822.47 | 4,147.06 |
| map | stable | 100 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 229,868 | 144,255 | 7,183.38 | 4,507.97 |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 229,735 | 144,122 | 7,179.22 | 4,503.81 |
| map | stable | 100 | storage | 1 / calls | 1 | 95,492 | 10,266 | 95,492 | 10,266 |
| map | stable | 100 | swap_existing_single | 1 / entries | 1 | 377,815 | 291,702 | 377,815 | 291,702 |
| map | stable | 100 | swap_new_single | 1 / entries | 1 | 380,852 | 294,739 | 380,852 | 294,739 |
| map | stable | 100 | take_entry_hit_single | 1 / entries | 1 | 469,309 | 383,196 | 469,309 | 383,196 |
| map | stable | 100 | take_entry_miss_single | 1 / entries | 1 | 205,015 | 118,902 | 205,015 | 118,902 |
| map | stable | 100 | take_hit_single | 1 / entries | 1 | 468,859 | 382,746 | 468,859 | 382,746 |
| map | stable | 100 | take_miss_single | 1 / entries | 1 | 204,794 | 118,681 | 204,794 | 118,681 |
| map | stable | 100 | try_extend_new32 | 32 / entries | 1 | 2,056,679 | 1,970,566 | 64,271.22 | 61,580.19 |
| map | stable | 100 | try_fold_full | 100 / entries | 1 | 382,683 | 297,070 | 3,826.83 | 2,970.70 |
| map | stable | 100 | try_fold_prefix32 | 32 / entries | 1 | 256,845 | 171,232 | 8,026.41 | 5,351 |
| map | stable | 100 | try_next_key_seek75_page32 | 25 / entries | 1 | 214,940 | 129,327 | 8,597.60 | 5,173.08 |
| map | stable | 100 | try_next_seek75_page32 | 25 / entries | 1 | 224,636 | 139,023 | 8,985.44 | 5,560.92 |
| map | stable | 100 | upsert_existing_single | 1 / entries | 1 | 381,766 | 295,653 | 381,766 | 295,653 |
| map | stable | 100 | upsert_new_single | 1 / entries | 1 | 406,449 | 320,336 | 406,449 | 320,336 |
| map | stable | 100 | values_full | 100 / entries | 1 | 283,601 | 197,988 | 2,836.01 | 1,979.88 |
| map | stable | 100 | values_prefix32 | 32 / entries | 1 | 224,607 | 138,994 | 7,018.97 | 4,343.56 |
| map | stable | 100 | values_try_next_seek75_page32 | 25 / entries | 1 | 224,489 | 138,876 | 8,979.56 | 5,555.04 |
| map | stable | 100,000 | all_false_first | 1 / entries | 1 | 206,142 | 120,529 | 206,142 | 120,529 |
| map | stable | 100,000 | all_true_full | 100,000 / entries | 1 | 98,521,600 | 98,435,987 | 985.22 | 984.36 |
| map | stable | 100,000 | any_first | 1 / entries | 1 | 206,171 | 120,558 | 206,171 | 120,558 |
| map | stable | 100,000 | any_miss_full | 100,000 / entries | 1 | 99,421,621 | 99,336,008 | 994.22 | 993.36 |
| map | stable | 100,000 | clear_all_bounded1024 | 100,000 / entries | 98 | 6,132,943,774 | 6,124,504,700 | 61,329.44 | 61,245.05 |
| map | stable | 100,000 | clear_budget32 | 32 / entries | 1 | 3,630,504 | 3,544,391 | 113,453.25 | 110,762.22 |
| map | stable | 100,000 | collect_seek75_page32 | 32 / entries | 1 | 252,955 | 167,342 | 7,904.84 | 5,229.44 |
| map | stable | 100,000 | contains_key_hit | 1 / entries | 1 | 204,469 | 118,856 | 204,469 | 118,856 |
| map | stable | 100,000 | contains_key_miss | 1 / entries | 1 | 197,553 | 111,940 | 197,553 | 111,940 |
| map | stable | 100,000 | copied | 100,000 / entries | 1 | 6,059,894,711 | 6,059,806,683 | 60,598.95 | 60,598.07 |
| map | stable | 100,000 | copy_into_all_bounded1024 | 100,000 / entries | 98 | 6,204,798,990 | 6,196,359,916 | 62,047.99 | 61,963.60 |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 32 / entries | 1 | 232,996 | 147,383 | 7,281.12 | 4,605.72 |
| map | stable | 100,000 | cursor_values_seek75_page32 | 32 / entries | 1 | 245,933 | 160,320 | 7,685.41 | 5,010 |
| map | stable | 100,000 | edit_hit_single | 1 / entries | 1 | 641,551 | 555,438 | 641,551 | 555,438 |
| map | stable | 100,000 | edit_miss_single | 1 / entries | 1 | 209,199 | 123,086 | 209,199 | 123,086 |
| map | stable | 100,000 | extend_existing32 | 32 / entries | 1 | 8,757,352 | 8,671,239 | 273,667.25 | 270,976.22 |
| map | stable | 100,000 | extend_mixed32 | 32 / entries | 1 | 2,714,681 | 2,628,568 | 84,833.78 | 82,142.75 |
| map | stable | 100,000 | extend_new32 | 32 / entries | 1 | 3,443,550 | 3,357,437 | 107,610.94 | 104,919.91 |
| map | stable | 100,000 | filter_map_half | 100,000 / entries | 1 | 3,068,281,630 | 3,068,193,602 | 30,682.82 | 30,681.94 |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 100,000 / entries | 98 | 3,161,508,161 | 3,153,069,087 | 31,615.08 | 31,530.69 |
| map | stable | 100,000 | find_first | 1 / entries | 1 | 206,161 | 120,548 | 206,161 | 120,548 |
| map | stable | 100,000 | find_last | 100,000 / entries | 1 | 99,321,457 | 99,235,844 | 993.21 | 992.36 |
| map | stable | 100,000 | find_middle | 50,001 / entries | 1 | 54,168,150 | 54,082,537 | 1,083.34 | 1,081.63 |
| map | stable | 100,000 | find_miss_full | 100,000 / entries | 1 | 99,321,604 | 99,235,991 | 993.22 | 992.36 |
| map | stable | 100,000 | first | 1 / calls | 1 | 206,661 | 121,048 | 206,661 | 121,048 |
| map | stable | 100,000 | fold | 100,000 / entries | 1 | 107,521,419 | 107,435,806 | 1,075.21 | 1,074.36 |
| map | stable | 100,000 | for_each | 100,000 / entries | 1 | 100,220,879 | 100,135,266 | 1,002.21 | 1,001.35 |
| map | stable | 100,000 | from_iter | 100,000 / entries | 1 | 6,057,045,589 | 6,056,957,535 | 60,570.46 | 60,569.58 |
| map | stable | 100,000 | get_hit_batch32 | 32 / entries | 1 | 1,624,236 | 1,538,746 | 50,757.38 | 48,085.81 |
| map | stable | 100,000 | get_hit_single | 1 / entries | 1 | 205,018 | 119,405 | 205,018 | 119,405 |
| map | stable | 100,000 | get_key_value_hit | 1 / entries | 1 | 204,888 | 119,275 | 204,888 | 119,275 |
| map | stable | 100,000 | get_key_value_miss | 1 / entries | 1 | 197,492 | 111,879 | 197,492 | 111,879 |
| map | stable | 100,000 | get_miss_single | 1 / entries | 1 | 197,605 | 111,992 | 197,605 | 111,992 |
| map | stable | 100,000 | insert_existing_single | 1 / entries | 1 | 639,842 | 553,729 | 639,842 | 553,729 |
| map | stable | 100,000 | insert_new_single | 1 / entries | 1 | 625,396 | 539,283 | 625,396 | 539,283 |
| map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,431 | 11,218 | 96,431 | 11,218 |
| map | stable | 100,000 | iter_from_seek75_page32 | 32 / entries | 1 | 246,156 | 160,543 | 7,692.38 | 5,016.97 |
| map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 101,421,437 | 101,335,824 | 1,014.21 | 1,013.36 |
| map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 227,625 | 142,012 | 7,113.28 | 4,437.88 |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 32 / entries | 1 | 280,028 | 194,415 | 8,750.88 | 6,075.47 |
| map | stable | 100,000 | iter_rev_full | 100,000 / entries | 1 | 105,415,536 | 105,329,923 | 1,054.16 | 1,053.30 |
| map | stable | 100,000 | iter_rev_prefix32 | 32 / entries | 1 | 283,272 | 197,659 | 8,852.25 | 6,176.84 |
| map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 71,021,511 | 70,935,898 | 710.22 | 709.36 |
| map | stable | 100,000 | keys_prefix32 | 32 / entries | 1 | 216,263 | 130,650 | 6,758.22 | 4,082.81 |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 32 / entries | 1 | 271,908 | 186,295 | 8,497.12 | 5,821.72 |
| map | stable | 100,000 | keys_range_seek75_page32 | 32 / entries | 1 | 234,150 | 148,537 | 7,317.19 | 4,641.78 |
| map | stable | 100,000 | keys_rev_full | 100,000 / entries | 1 | 73,928,568 | 73,842,955 | 739.29 | 738.43 |
| map | stable | 100,000 | keys_rev_prefix32 | 32 / entries | 1 | 270,035 | 184,422 | 8,438.59 | 5,763.19 |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 32 / entries | 1 | 234,342 | 148,729 | 7,323.19 | 4,647.78 |
| map | stable | 100,000 | last | 1 / calls | 1 | 219,343 | 133,736 | 219,343 | 133,736 |
| map | stable | 100,000 | len | 1 / calls | 1 | 96,429 | 11,216 | 96,429 | 11,216 |
| map | stable | 100,000 | new | 1 / calls | 1 | 401,973 | 314,331 | 401,973 | 314,331 |
| map | stable | 100,000 | pop_first | 1 / entries | 1 | 384,351 | 298,238 | 384,351 | 298,238 |
| map | stable | 100,000 | pop_last | 1 / entries | 1 | 470,079 | 383,966 | 470,079 | 383,966 |
| map | stable | 100,000 | populate | 100,000 / entry | 196 | 7,726,154,835 | 7,709,027,890 | 77,261.55 | 77,090.28 |
| map | stable | 100,000 | put_existing_single | 1 / entries | 1 | 639,152 | 553,039 | 639,152 | 553,039 |
| map | stable | 100,000 | put_new_single | 1 / entries | 1 | 624,706 | 538,593 | 624,706 | 538,593 |
| map | stable | 100,000 | range_rev_seek75_page32 | 32 / entries | 1 | 535,060 | 449,447 | 16,720.62 | 14,045.22 |
| map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 496,640 | 411,027 | 15,520 | 12,844.59 |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 32 / entries | 1 | 272,934 | 187,321 | 8,529.19 | 5,853.78 |
| map | stable | 100,000 | read_keys_seek75_page32 | 32 / entries | 1 | 234,051 | 148,438 | 7,314.09 | 4,638.69 |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 32 / entries | 1 | 533,648 | 448,035 | 16,676.50 | 14,001.09 |
| map | stable | 100,000 | read_page_seek75_page32 | 32 / entries | 1 | 495,590 | 409,977 | 15,487.19 | 12,811.78 |
| map | stable | 100,000 | remove_hit_single | 1 / entries | 1 | 478,405 | 392,292 | 478,405 | 392,292 |
| map | stable | 100,000 | remove_miss_single | 1 / entries | 1 | 209,496 | 123,383 | 209,496 | 123,383 |
| map | stable | 100,000 | replace_hit_single | 1 / entries | 1 | 641,504 | 555,391 | 641,504 | 555,391 |
| map | stable | 100,000 | replace_miss_single | 1 / entries | 1 | 209,144 | 123,031 | 209,144 | 123,031 |
| map | stable | 100,000 | retain_all_bounded1024 | 100,000 / entries | 98 | 6,673,214,062 | 6,664,774,988 | 66,732.14 | 66,647.75 |
| map | stable | 100,000 | retain_budget32 | 32 / entries | 1 | 2,393,526 | 2,307,413 | 74,797.69 | 72,106.66 |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 32 / entries | 1 | 267,747 | 182,134 | 8,367.09 | 5,691.69 |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 32 / entries | 1 | 280,526 | 194,913 | 8,766.44 | 6,091.03 |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 32 / entries | 1 | 267,261 | 181,648 | 8,351.91 | 5,676.50 |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 32 / entries | 1 | 267,251 | 181,638 | 8,351.59 | 5,676.19 |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 32 / entries | 1 | 278,906 | 193,293 | 8,715.81 | 6,040.41 |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 32 / entries | 1 | 279,495 | 193,882 | 8,734.22 | 6,058.81 |
| map | stable | 100,000 | storage | 1 / calls | 1 | 95,488 | 10,275 | 95,488 | 10,275 |
| map | stable | 100,000 | swap_existing_single | 1 / entries | 1 | 640,377 | 554,264 | 640,377 | 554,264 |
| map | stable | 100,000 | swap_new_single | 1 / entries | 1 | 625,428 | 539,315 | 625,428 | 539,315 |
| map | stable | 100,000 | take_entry_hit_single | 1 / entries | 1 | 479,175 | 393,062 | 479,175 | 393,062 |
| map | stable | 100,000 | take_entry_miss_single | 1 / entries | 1 | 209,963 | 123,850 | 209,963 | 123,850 |
| map | stable | 100,000 | take_hit_single | 1 / entries | 1 | 478,899 | 392,786 | 478,899 | 392,786 |
| map | stable | 100,000 | take_miss_single | 1 / entries | 1 | 209,480 | 123,367 | 209,480 | 123,367 |
| map | stable | 100,000 | try_extend_new32 | 32 / entries | 1 | 3,449,960 | 3,363,847 | 107,811.25 | 105,120.22 |
| map | stable | 100,000 | try_fold_full | 100,000 / entries | 1 | 199,221,785 | 199,136,172 | 1,992.22 | 1,991.36 |
| map | stable | 100,000 | try_fold_prefix32 | 32 / entries | 1 | 259,269 | 173,656 | 8,102.16 | 5,426.75 |
| map | stable | 100,000 | try_next_key_seek75_page32 | 32 / entries | 1 | 232,488 | 146,875 | 7,265.25 | 4,589.84 |
| map | stable | 100,000 | try_next_seek75_page32 | 32 / entries | 1 | 245,610 | 159,997 | 7,675.31 | 4,999.91 |
| map | stable | 100,000 | upsert_existing_single | 1 / entries | 1 | 641,555 | 555,442 | 641,555 | 555,442 |
| map | stable | 100,000 | upsert_new_single | 1 / entries | 1 | 815,634 | 729,521 | 815,634 | 729,521 |
| map | stable | 100,000 | values_full | 100,000 / entries | 1 | 100,921,003 | 100,835,390 | 1,009.21 | 1,008.35 |
| map | stable | 100,000 | values_prefix32 | 32 / entries | 1 | 227,031 | 141,418 | 7,094.72 | 4,419.31 |
| map | stable | 100,000 | values_try_next_seek75_page32 | 32 / entries | 1 | 245,443 | 159,830 | 7,670.09 | 4,994.69 |
| node-store | retained | 100 | contains-batch | 32 / call | 1 | 316,000 | 230,770 | 9,875 | 7,211.56 |
| node-store | retained | 100 | contains-missing | 1 / call | 1 | 106,659 | 21,385 | 106,659 | 21,385 |
| node-store | retained | 100 | contains-single | 1 / call | 1 | 100,888 | 15,759 | 100,888 | 15,759 |
| node-store | retained | 100 | edit-batch | 32 / call | 1 | 1,439,715 | 1,353,902 | 44,991.09 | 42,309.44 |
| node-store | retained | 100 | edit-single | 1 / call | 1 | 212,153 | 126,441 | 212,153 | 126,441 |
| node-store | retained | 100 | get-batch | 32 / call | 1 | 331,285 | 246,055 | 10,352.66 | 7,689.22 |
| node-store | retained | 100 | get-missing | 1 / call | 1 | 106,764 | 21,490 | 106,764 | 21,490 |
| node-store | retained | 100 | get-single | 1 / call | 1 | 101,395 | 16,266 | 101,395 | 16,266 |
| node-store | retained | 100 | ids-full | 100 / entry | 1 | 240,240 | 155,111 | 2,402.40 | 1,551.11 |
| node-store | retained | 100 | ids-try-next | 100 / entry | 1 | 238,843 | 153,714 | 2,388.43 | 1,537.14 |
| node-store | retained | 100 | insert-batch | 32 / call | 1 | 1,791,835 | 1,705,526 | 55,994.84 | 53,297.69 |
| node-store | retained | 100 | insert-single | 1 / call | 1 | 222,387 | 136,312 | 222,387 | 136,312 |
| node-store | retained | 100 | is-empty | 1 / call | 1 | 95,359 | 10,469 | 95,359 | 10,469 |
| node-store | retained | 100 | iter-from-after-last | 1 / call | 1 | 112,495 | 27,366 | 112,495 | 27,366 |
| node-store | retained | 100 | iter-from-middle | 32 / entry | 1 | 144,825 | 59,696 | 4,525.78 | 1,865.50 |
| node-store | retained | 100 | iter-full | 100 / entry | 1 | 188,725 | 103,596 | 1,887.25 | 1,035.96 |
| node-store | retained | 100 | iter-ids-full | 100 / entry | 1 | 240,301 | 155,172 | 2,403.01 | 1,551.72 |
| node-store | retained | 100 | iter-try-next | 100 / entry | 1 | 187,372 | 102,243 | 1,873.72 | 1,022.43 |
| node-store | retained | 100 | iter-try-next-id | 100 / entry | 1 | 238,817 | 153,688 | 2,388.17 | 1,536.88 |
| node-store | retained | 100 | len | 1 / call | 1 | 95,368 | 10,478 | 95,368 | 10,478 |
| node-store | retained | 100 | populate | 100 / entry | 1 | 5,041,182 | 4,955,321 | 50,411.82 | 49,553.21 |
| node-store | retained | 100 | remove-batch | 32 / call | 1 | 2,555,277 | 2,469,464 | 79,852.41 | 77,170.75 |
| node-store | retained | 100 | remove-missing | 1 / call | 1 | 126,494 | 40,637 | 126,494 | 40,637 |
| node-store | retained | 100 | remove-single | 1 / call | 1 | 334,462 | 248,750 | 334,462 | 248,750 |
| node-store | retained | 100 | scan-after-last | 1 / call | 1 | 111,586 | 26,457 | 111,586 | 26,457 |
| node-store | retained | 100 | scan-after-removed | 1 / call | 1 | 245,333 | 159,939 | 245,333 | 159,939 |
| node-store | retained | 100 | scan-middle | 1 / call | 1 | 235,205 | 149,811 | 235,205 | 149,811 |
| node-store | retained | 100 | scan-pages-256 | 100 / entry | 1 | 218,190 | 133,061 | 2,181.90 | 1,330.61 |
| node-store | retained | 100 | scan-pages-32 | 100 / entry | 1 | 259,925 | 174,796 | 2,599.25 | 1,747.96 |
| node-store | retained | 100 | scan-prefix | 1 / call | 1 | 233,095 | 147,701 | 233,095 | 147,701 |
| node-store | retained | 100 | scan-zero | 1 / call | 1 | 91,295 | 6,405 | 91,295 | 6,405 |
| node-store | retained | 100,000 | contains-batch | 32 / call | 1 | 4,509,023 | 4,423,525 | 140,906.97 | 138,235.16 |
| node-store | retained | 100,000 | contains-missing | 1 / call | 1 | 267,793 | 182,277 | 267,793 | 182,277 |
| node-store | retained | 100,000 | contains-single | 1 / call | 1 | 342,122 | 256,635 | 342,122 | 256,635 |
| node-store | retained | 100,000 | edit-batch | 32 / call | 1 | 12,326,109 | 12,240,025 | 385,190.91 | 382,500.78 |
| node-store | retained | 100,000 | edit-single | 1 / call | 1 | 695,805 | 609,735 | 695,805 | 609,735 |
| node-store | retained | 100,000 | get-batch | 32 / call | 1 | 6,524,308 | 6,438,810 | 203,884.62 | 201,212.81 |
| node-store | retained | 100,000 | get-missing | 1 / call | 1 | 267,898 | 182,382 | 267,898 | 182,382 |
| node-store | retained | 100,000 | get-single | 1 / call | 1 | 422,620 | 337,133 | 422,620 | 337,133 |
| node-store | retained | 100,000 | ids-full | 100,000 / entry | 1 | 149,767,731 | 149,682,244 | 1,497.68 | 1,496.82 |
| node-store | retained | 100,000 | ids-try-next | 100,000 / entry | 1 | 148,767,572 | 148,682,085 | 1,487.68 | 1,486.82 |
| node-store | retained | 100,000 | insert-batch | 32 / call | 1 | 2,535,588 | 2,449,507 | 79,237.12 | 76,547.09 |
| node-store | retained | 100,000 | insert-single | 1 / call | 1 | 854,542 | 768,109 | 854,542 | 768,109 |
| node-store | retained | 100,000 | is-empty | 1 / call | 1 | 95,835 | 10,701 | 95,835 | 10,701 |
| node-store | retained | 100,000 | iter-from-after-last | 1 / call | 1 | 280,119 | 194,632 | 280,119 | 194,632 |
| node-store | retained | 100,000 | iter-from-middle | 32 / entry | 1 | 461,783 | 376,296 | 14,430.72 | 11,759.25 |
| node-store | retained | 100,000 | iter-full | 100,000 / entry | 1 | 97,287,208 | 97,201,721 | 972.87 | 972.02 |
| node-store | retained | 100,000 | iter-ids-full | 100,000 / entry | 1 | 149,767,792 | 149,682,305 | 1,497.68 | 1,496.82 |
| node-store | retained | 100,000 | iter-try-next | 100,000 / entry | 1 | 96,287,527 | 96,202,040 | 962.88 | 962.02 |
| node-store | retained | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 148,767,546 | 148,682,059 | 1,487.68 | 1,486.82 |
| node-store | retained | 100,000 | len | 1 / call | 1 | 95,844 | 10,710 | 95,844 | 10,710 |
| node-store | retained | 100,000 | populate | 100,000 / entry | 196 | 5,522,253,086 | 5,505,428,514 | 55,222.53 | 55,054.29 |
| node-store | retained | 100,000 | remove-batch | 32 / call | 1 | 24,945,021 | 24,858,937 | 779,531.91 | 776,841.78 |
| node-store | retained | 100,000 | remove-missing | 1 / call | 1 | 288,943 | 202,844 | 288,943 | 202,844 |
| node-store | retained | 100,000 | remove-single | 1 / call | 1 | 1,751,425 | 1,665,355 | 1,751,425 | 1,665,355 |
| node-store | retained | 100,000 | scan-after-last | 1 / call | 1 | 279,278 | 193,791 | 279,278 | 193,791 |
| node-store | retained | 100,000 | scan-after-removed | 1 / call | 1 | 498,022 | 412,628 | 498,022 | 412,628 |
| node-store | retained | 100,000 | scan-middle | 1 / call | 1 | 574,092 | 488,747 | 574,092 | 488,747 |
| node-store | retained | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 134,608,859 | 134,523,372 | 1,346.09 | 1,345.23 |
| node-store | retained | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 175,333,328 | 175,247,841 | 1,753.33 | 1,752.48 |
| node-store | retained | 100,000 | scan-prefix | 1 / call | 1 | 324,549 | 239,204 | 324,549 | 239,204 |
| node-store | retained | 100,000 | scan-zero | 1 / call | 1 | 91,771 | 6,637 | 91,771 | 6,637 |
| node-store | stable | 100 | contains-batch | 32 / call | 1 | 624,736 | 539,133 | 19,523 | 16,847.91 |
| node-store | stable | 100 | contains-missing | 1 / call | 1 | 196,142 | 110,529 | 196,142 | 110,529 |
| node-store | stable | 100 | contains-single | 1 / call | 1 | 190,642 | 105,039 | 190,642 | 105,039 |
| node-store | stable | 100 | edit-batch | 32 / call | 1 | 2,057,983 | 1,971,797 | 64,311.97 | 61,618.66 |
| node-store | stable | 100 | edit-single | 1 / call | 1 | 389,509 | 303,323 | 389,509 | 303,323 |
| node-store | stable | 100 | get-batch | 32 / call | 1 | 664,429 | 578,826 | 20,763.41 | 18,088.31 |
| node-store | stable | 100 | get-missing | 1 / call | 1 | 196,247 | 110,634 | 196,247 | 110,634 |
| node-store | stable | 100 | get-single | 1 / call | 1 | 191,244 | 105,641 | 191,244 | 105,641 |
| node-store | stable | 100 | ids-full | 100 / entry | 1 | 334,391 | 248,788 | 3,343.91 | 2,487.88 |
| node-store | stable | 100 | ids-try-next | 100 / entry | 1 | 332,998 | 247,395 | 3,329.98 | 2,473.95 |
| node-store | stable | 100 | insert-batch | 32 / call | 1 | 2,164,935 | 2,078,379 | 67,654.22 | 64,949.34 |
| node-store | stable | 100 | insert-single | 1 / call | 1 | 391,408 | 305,103 | 391,408 | 305,103 |
| node-store | stable | 100 | is-empty | 1 / call | 1 | 96,102 | 10,990 | 96,102 | 10,990 |
| node-store | stable | 100 | iter-from-after-last | 1 / call | 1 | 202,231 | 116,628 | 202,231 | 116,628 |
| node-store | stable | 100 | iter-from-middle | 32 / entry | 1 | 235,353 | 149,750 | 7,354.78 | 4,679.69 |
| node-store | stable | 100 | iter-full | 100 / entry | 1 | 282,684 | 197,081 | 2,826.84 | 1,970.81 |
| node-store | stable | 100 | iter-ids-full | 100 / entry | 1 | 334,452 | 248,849 | 3,344.52 | 2,488.49 |
| node-store | stable | 100 | iter-try-next | 100 / entry | 1 | 281,329 | 195,726 | 2,813.29 | 1,957.26 |
| node-store | stable | 100 | iter-try-next-id | 100 / entry | 1 | 332,972 | 247,369 | 3,329.72 | 2,473.69 |
| node-store | stable | 100 | len | 1 / call | 1 | 96,111 | 10,999 | 96,111 | 10,999 |
| node-store | stable | 100 | populate | 100 / entry | 1 | 5,433,559 | 5,347,371 | 54,335.59 | 53,473.71 |
| node-store | stable | 100 | remove-batch | 32 / call | 1 | 3,020,144 | 2,933,958 | 94,379.50 | 91,686.19 |
| node-store | stable | 100 | remove-missing | 1 / call | 1 | 216,443 | 130,247 | 216,443 | 130,247 |
| node-store | stable | 100 | remove-single | 1 / call | 1 | 510,481 | 424,295 | 510,481 | 424,295 |
| node-store | stable | 100 | scan-after-last | 1 / call | 1 | 201,264 | 115,661 | 201,264 | 115,661 |
| node-store | stable | 100 | scan-after-removed | 1 / call | 1 | 355,590 | 269,846 | 355,590 | 269,846 |
| node-store | stable | 100 | scan-middle | 1 / call | 1 | 348,916 | 263,172 | 348,916 | 263,172 |
| node-store | stable | 100 | scan-pages-256 | 100 / entry | 1 | 326,533 | 240,930 | 3,265.33 | 2,409.30 |
| node-store | stable | 100 | scan-pages-32 | 100 / entry | 1 | 390,188 | 304,585 | 3,901.88 | 3,045.85 |
| node-store | stable | 100 | scan-prefix | 1 / call | 1 | 336,034 | 250,290 | 336,034 | 250,290 |
| node-store | stable | 100 | scan-zero | 1 / call | 1 | 92,038 | 6,926 | 92,038 | 6,926 |
| node-store | stable | 100,000 | contains-batch | 32 / call | 1 | 849,035 | 763,325 | 26,532.34 | 23,853.91 |
| node-store | stable | 100,000 | contains-missing | 1 / call | 1 | 201,048 | 115,174 | 201,048 | 115,174 |
| node-store | stable | 100,000 | contains-single | 1 / call | 1 | 195,350 | 109,497 | 195,350 | 109,497 |
| node-store | stable | 100,000 | edit-batch | 32 / call | 1 | 13,100,301 | 13,013,855 | 409,384.41 | 406,682.97 |
| node-store | stable | 100,000 | edit-single | 1 / call | 1 | 800,867 | 714,545 | 800,867 | 714,545 |
| node-store | stable | 100,000 | get-batch | 32 / call | 1 | 888,728 | 803,018 | 27,772.75 | 25,094.31 |
| node-store | stable | 100,000 | get-missing | 1 / call | 1 | 201,387 | 115,513 | 201,387 | 115,513 |
| node-store | stable | 100,000 | get-single | 1 / call | 1 | 196,293 | 110,440 | 196,293 | 110,440 |
| node-store | stable | 100,000 | ids-full | 100,000 / entry | 1 | 154,759,630 | 154,673,777 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | ids-try-next | 100,000 / entry | 1 | 153,759,105 | 153,673,252 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | insert-batch | 32 / call | 1 | 3,035,437 | 2,948,786 | 94,857.41 | 92,149.56 |
| node-store | stable | 100,000 | insert-single | 1 / call | 1 | 952,441 | 865,648 | 952,441 | 865,648 |
| node-store | stable | 100,000 | is-empty | 1 / call | 1 | 96,705 | 11,339 | 96,705 | 11,339 |
| node-store | stable | 100,000 | iter-from-after-last | 1 / call | 1 | 213,355 | 127,616 | 213,355 | 127,616 |
| node-store | stable | 100,000 | iter-from-middle | 32 / entry | 1 | 395,773 | 310,034 | 12,367.91 | 9,688.56 |
| node-store | stable | 100,000 | iter-full | 100,000 / entry | 1 | 101,729,420 | 101,643,567 | 1,017.29 | 1,016.44 |
| node-store | stable | 100,000 | iter-ids-full | 100,000 / entry | 1 | 154,759,691 | 154,673,838 | 1,547.60 | 1,546.74 |
| node-store | stable | 100,000 | iter-try-next | 100,000 / entry | 1 | 100,728,708 | 100,642,855 | 1,007.29 | 1,006.43 |
| node-store | stable | 100,000 | iter-try-next-id | 100,000 / entry | 1 | 153,759,079 | 153,673,226 | 1,537.59 | 1,536.73 |
| node-store | stable | 100,000 | len | 1 / call | 1 | 96,714 | 11,348 | 96,714 | 11,348 |
| node-store | stable | 100,000 | populate | 100,000 / entry | 196 | 6,559,805,109 | 6,542,925,919 | 65,598.05 | 65,429.26 |
| node-store | stable | 100,000 | remove-batch | 32 / call | 1 | 23,611,456 | 23,525,144 | 737,858 | 735,160.75 |
| node-store | stable | 100,000 | remove-missing | 1 / call | 1 | 223,101 | 136,661 | 223,101 | 136,661 |
| node-store | stable | 100,000 | remove-single | 1 / call | 1 | 1,867,863 | 1,781,427 | 1,867,863 | 1,781,427 |
| node-store | stable | 100,000 | scan-after-last | 1 / call | 1 | 212,515 | 126,662 | 212,515 | 126,662 |
| node-store | stable | 100,000 | scan-after-removed | 1 / call | 1 | 520,185 | 434,570 | 520,185 | 434,570 |
| node-store | stable | 100,000 | scan-middle | 1 / call | 1 | 508,653 | 423,057 | 508,653 | 423,057 |
| node-store | stable | 100,000 | scan-pages-256 | 100,000 / entry | 1 | 158,927,349 | 158,841,496 | 1,589.27 | 1,588.41 |
| node-store | stable | 100,000 | scan-pages-32 | 100,000 / entry | 1 | 227,025,752 | 226,939,899 | 2,270.26 | 2,269.40 |
| node-store | stable | 100,000 | scan-prefix | 1 / call | 1 | 342,748 | 257,152 | 342,748 | 257,152 |
| node-store | stable | 100,000 | scan-zero | 1 / call | 1 | 92,755 | 7,288 | 92,755 | 7,288 |
| radix-map | retained | 100 | clear_all_bounded | 100 / entries | 1 | 7,664,262 | 7,578,872 | 76,642.62 | 75,788.72 |
| radix-map | retained | 100 | clear_step32 | 32 / entries | 1 | 2,831,784 | 2,746,394 | 88,493.25 | 85,824.81 |
| radix-map | retained | 100 | contains_key_hit | 1 / calls | 1 | 177,208 | 92,318 | 177,208 | 92,318 |
| radix-map | retained | 100 | contains_key_miss | 1 / calls | 1 | 176,485 | 91,595 | 176,485 | 91,595 |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,089 | 97,199 | 60,696.33 | 32,399.67 |
| radix-map | retained | 100 | corpus32_longest_prefix | 1 / calls | 1 | 187,563 | 102,289 | 187,563 | 102,289 |
| radix-map | retained | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 422,992 | 337,638 | 16,268.92 | 12,986.08 |
| radix-map | retained | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 396,923 | 311,470 | 19,846.15 | 15,573.50 |
| radix-map | retained | 100 | corpus32_range | 15 / auxiliary entries | 1 | 342,518 | 257,029 | 22,834.53 | 17,135.27 |
| radix-map | retained | 100 | cursor_keys_full | 100 / entries | 1 | 433,126 | 348,236 | 4,331.26 | 3,482.36 |
| radix-map | retained | 100 | cursor_values_full | 100 / entries | 1 | 481,945 | 397,055 | 4,819.45 | 3,970.55 |
| radix-map | retained | 100 | edit_hit_single | 1 / calls | 1 | 381,995 | 296,605 | 381,995 | 296,605 |
| radix-map | retained | 100 | first | 1 / calls | 1 | 199,235 | 114,345 | 199,235 | 114,345 |
| radix-map | retained | 100 | get_hit_batch32 | 32 / keys | 1 | 269,251 | 184,361 | 8,414.09 | 5,761.28 |
| radix-map | retained | 100 | get_hit_single | 1 / calls | 1 | 177,695 | 92,805 | 177,695 | 92,805 |
| radix-map | retained | 100 | get_miss_batch32 | 32 / keys | 1 | 230,595 | 145,705 | 7,206.09 | 4,553.28 |
| radix-map | retained | 100 | get_miss_single | 1 / calls | 1 | 176,487 | 91,597 | 176,487 | 91,597 |
| radix-map | retained | 100 | insert_existing_single | 1 / calls | 1 | 379,461 | 294,071 | 379,461 | 294,071 |
| radix-map | retained | 100 | insert_new_batch32 | 32 / entries | 1 | 1,644,261 | 1,558,871 | 51,383.16 | 48,714.72 |
| radix-map | retained | 100 | insert_new_single | 1 / calls | 1 | 388,359 | 302,969 | 388,359 | 302,969 |
| radix-map | retained | 100 | is_empty | 1 / calls | 1 | 95,336 | 10,446 | 95,336 | 10,446 |
| radix-map | retained | 100 | iter_full | 100 / entries | 1 | 483,793 | 398,903 | 4,837.93 | 3,989.03 |
| radix-map | retained | 100 | iter_prefix32 | 32 / entries | 1 | 287,613 | 202,723 | 8,987.91 | 6,335.09 |
| radix-map | retained | 100 | keys_full | 100 / entries | 1 | 433,410 | 348,520 | 4,334.10 | 3,485.20 |
| radix-map | retained | 100 | keys_try_next_full | 100 / entries | 1 | 430,885 | 345,995 | 4,308.85 | 3,459.95 |
| radix-map | retained | 100 | last | 1 / calls | 1 | 195,485 | 110,595 | 195,485 | 110,595 |
| radix-map | retained | 100 | len | 1 / calls | 1 | 95,323 | 10,433 | 95,323 | 10,433 |
| radix-map | retained | 100 | longest_prefix_hit | 1 / calls | 1 | 179,208 | 94,318 | 179,208 | 94,318 |
| radix-map | retained | 100 | longest_prefix_miss | 1 / calls | 1 | 176,063 | 91,173 | 176,063 | 91,173 |
| radix-map | retained | 100 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 100 | page_first32 | 32 / entries | 1 | 295,445 | 210,555 | 9,232.66 | 6,579.84 |
| radix-map | retained | 100 | page_seek75_next32 | 24 / entries | 1 | 332,488 | 247,598 | 13,853.67 | 10,316.58 |
| radix-map | retained | 100 | populate | 100 / entry | 1 | 3,387,623 | 3,302,010 | 33,876.23 | 33,020.10 |
| radix-map | retained | 100 | prefix_iter_group | 100 / entries | 1 | 600,414 | 515,524 | 6,004.14 | 5,155.24 |
| radix-map | retained | 100 | prefix_miss | 1 / calls | 1 | 214,631 | 129,741 | 214,631 | 129,741 |
| radix-map | retained | 100 | prefix_page32 | 32 / entries | 1 | 335,114 | 250,224 | 10,472.31 | 7,819.50 |
| radix-map | retained | 100 | put_existing_single | 1 / calls | 1 | 378,748 | 293,358 | 378,748 | 293,358 |
| radix-map | retained | 100 | put_new_single | 1 / calls | 1 | 387,646 | 302,256 | 387,646 | 302,256 |
| radix-map | retained | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 368,762 | 283,872 | 14,750.48 | 11,354.88 |
| radix-map | retained | 100 | range_seek75_page32 | 25 / entries | 1 | 372,003 | 287,113 | 14,880.12 | 11,484.52 |
| radix-map | retained | 100 | remove_hit_single | 1 / calls | 1 | 391,810 | 306,420 | 391,810 | 306,420 |
| radix-map | retained | 100 | remove_miss_single | 1 / calls | 1 | 192,812 | 107,422 | 192,812 | 107,422 |
| radix-map | retained | 100 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100 | swap_existing_single | 1 / calls | 1 | 381,982 | 296,592 | 381,982 | 296,592 |
| radix-map | retained | 100 | swap_new_single | 1 / calls | 1 | 389,709 | 304,319 | 389,709 | 304,319 |
| radix-map | retained | 100 | take_hit_single | 1 / calls | 1 | 394,334 | 308,944 | 394,334 | 308,944 |
| radix-map | retained | 100 | take_miss_single | 1 / calls | 1 | 176,221 | 90,831 | 176,221 | 90,831 |
| radix-map | retained | 100 | try_next_full | 100 / entries | 1 | 480,760 | 395,870 | 4,807.60 | 3,958.70 |
| radix-map | retained | 100 | try_next_key_full | 100 / entries | 1 | 430,569 | 345,679 | 4,305.69 | 3,456.79 |
| radix-map | retained | 100 | values_full | 100 / entries | 1 | 482,311 | 397,421 | 4,823.11 | 3,974.21 |
| radix-map | retained | 100 | values_try_next_full | 100 / entries | 1 | 480,669 | 395,779 | 4,806.69 | 3,957.79 |
| radix-map | retained | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 17,884,190,808 | 17,875,822,588 | 178,841.91 | 178,758.23 |
| radix-map | retained | 100,000 | clear_step32 | 32 / entries | 1 | 10,449,572 | 10,364,182 | 326,549.12 | 323,880.69 |
| radix-map | retained | 100,000 | contains_key_hit | 1 / calls | 1 | 338,770 | 253,880 | 338,770 | 253,880 |
| radix-map | retained | 100,000 | contains_key_miss | 1 / calls | 1 | 258,047 | 173,157 | 258,047 | 173,157 |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 182,089 | 97,199 | 60,696.33 | 32,399.67 |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 187,380 | 102,127 | 187,380 | 102,127 |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 423,867 | 338,359 | 16,302.58 | 13,013.81 |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 396,735 | 311,227 | 19,836.75 | 15,561.35 |
| radix-map | retained | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 342,083 | 256,954 | 22,805.53 | 17,130.27 |
| radix-map | retained | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 286,588,111 | 286,503,221 | 2,865.88 | 2,865.03 |
| radix-map | retained | 100,000 | cursor_values_full | 100,000 / entries | 1 | 335,488,030 | 335,403,140 | 3,354.88 | 3,354.03 |
| radix-map | retained | 100,000 | edit_hit_single | 1 / calls | 1 | 730,496 | 645,106 | 730,496 | 645,106 |
| radix-map | retained | 100,000 | first | 1 / calls | 1 | 385,836 | 300,946 | 385,836 | 300,946 |
| radix-map | retained | 100,000 | get_hit_batch32 | 32 / keys | 1 | 4,640,116 | 4,555,226 | 145,003.62 | 142,350.81 |
| radix-map | retained | 100,000 | get_hit_single | 1 / calls | 1 | 339,257 | 254,367 | 339,257 | 254,367 |
| radix-map | retained | 100,000 | get_miss_batch32 | 32 / keys | 1 | 361,460 | 276,570 | 11,295.62 | 8,642.81 |
| radix-map | retained | 100,000 | get_miss_single | 1 / calls | 1 | 258,049 | 173,159 | 258,049 | 173,159 |
| radix-map | retained | 100,000 | insert_existing_single | 1 / calls | 1 | 726,400 | 641,010 | 726,400 | 641,010 |
| radix-map | retained | 100,000 | insert_new_batch32 | 32 / entries | 1 | 3,741,479 | 3,656,089 | 116,921.22 | 114,252.78 |
| radix-map | retained | 100,000 | insert_new_single | 1 / calls | 1 | 754,930 | 669,540 | 754,930 | 669,540 |
| radix-map | retained | 100,000 | is_empty | 1 / calls | 1 | 95,456 | 10,566 | 95,456 | 10,566 |
| radix-map | retained | 100,000 | iter_full | 100,000 / entries | 1 | 337,287,872 | 337,202,982 | 3,372.88 | 3,372.03 |
| radix-map | retained | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,561,192 | 2,476,302 | 80,037.25 | 77,384.44 |
| radix-map | retained | 100,000 | keys_full | 100,000 / entries | 1 | 286,588,189 | 286,503,299 | 2,865.88 | 2,865.03 |
| radix-map | retained | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 284,487,970 | 284,403,080 | 2,844.88 | 2,844.03 |
| radix-map | retained | 100,000 | last | 1 / calls | 1 | 375,034 | 290,144 | 375,034 | 290,144 |
| radix-map | retained | 100,000 | len | 1 / calls | 1 | 95,443 | 10,553 | 95,443 | 10,553 |
| radix-map | retained | 100,000 | longest_prefix_hit | 1 / calls | 1 | 340,663 | 255,773 | 340,663 | 255,773 |
| radix-map | retained | 100,000 | longest_prefix_miss | 1 / calls | 1 | 257,629 | 172,739 | 257,629 | 172,739 |
| radix-map | retained | 100,000 | new_empty | 1 / calls | 1 | 245,140 | 157,865 | 245,140 | 157,865 |
| radix-map | retained | 100,000 | page_first32 | 32 / entries | 1 | 2,562,844 | 2,477,824 | 80,088.88 | 77,432 |
| radix-map | retained | 100,000 | page_seek75_next32 | 32 / entries | 1 | 3,088,677 | 3,003,657 | 96,521.16 | 93,864.28 |
| radix-map | retained | 100,000 | populate | 100,000 / entry | 196 | 11,432,487,335 | 11,415,723,825 | 114,324.87 | 114,157.24 |
| radix-map | retained | 100,000 | prefix_iter_group | 256 / entries | 1 | 13,799,637 | 13,714,747 | 53,904.83 | 53,573.23 |
| radix-map | retained | 100,000 | prefix_miss | 1 / calls | 1 | 103,510 | 18,620 | 103,510 | 18,620 |
| radix-map | retained | 100,000 | prefix_page32 | 32 / entries | 1 | 2,908,045 | 2,823,025 | 90,876.41 | 88,219.53 |
| radix-map | retained | 100,000 | put_existing_single | 1 / calls | 1 | 725,687 | 640,297 | 725,687 | 640,297 |
| radix-map | retained | 100,000 | put_new_single | 1 / calls | 1 | 754,217 | 668,827 | 754,217 | 668,827 |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 3,090,573 | 3,005,683 | 96,580.41 | 93,927.59 |
| radix-map | retained | 100,000 | range_seek75_page32 | 32 / entries | 1 | 3,091,652 | 3,006,632 | 96,614.12 | 93,957.25 |
| radix-map | retained | 100,000 | remove_hit_single | 1 / calls | 1 | 782,274 | 696,884 | 782,274 | 696,884 |
| radix-map | retained | 100,000 | remove_miss_single | 1 / calls | 1 | 293,497 | 208,107 | 293,497 | 208,107 |
| radix-map | retained | 100,000 | storage | 1 / calls | 1 | 94,514 | 9,624 | 94,514 | 9,624 |
| radix-map | retained | 100,000 | swap_existing_single | 1 / calls | 1 | 730,483 | 645,093 | 730,483 | 645,093 |
| radix-map | retained | 100,000 | swap_new_single | 1 / calls | 1 | 757,842 | 672,452 | 757,842 | 672,452 |
| radix-map | retained | 100,000 | take_hit_single | 1 / calls | 1 | 786,360 | 700,970 | 786,360 | 700,970 |
| radix-map | retained | 100,000 | take_miss_single | 1 / calls | 1 | 257,783 | 172,393 | 257,783 | 172,393 |
| radix-map | retained | 100,000 | try_next_full | 100,000 / entries | 1 | 334,687,439 | 334,602,549 | 3,346.87 | 3,346.03 |
| radix-map | retained | 100,000 | try_next_key_full | 100,000 / entries | 1 | 284,487,654 | 284,402,764 | 2,844.88 | 2,844.03 |
| radix-map | retained | 100,000 | values_full | 100,000 / entries | 1 | 335,488,190 | 335,403,300 | 3,354.88 | 3,354.03 |
| radix-map | retained | 100,000 | values_try_next_full | 100,000 / entries | 1 | 334,687,554 | 334,602,664 | 3,346.88 | 3,346.03 |
| radix-map | stable | 100 | clear_all_bounded | 100 / entries | 1 | 8,690,481 | 8,604,741 | 86,904.81 | 86,047.41 |
| radix-map | stable | 100 | clear_step32 | 32 / entries | 1 | 3,168,368 | 3,082,628 | 99,011.50 | 96,332.12 |
| radix-map | stable | 100 | contains_key_hit | 1 / calls | 1 | 103,868 | 18,628 | 103,868 | 18,628 |
| radix-map | stable | 100 | contains_key_miss | 1 / calls | 1 | 102,985 | 17,745 | 102,985 | 17,745 |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 184,492 | 99,380 | 61,497.33 | 33,126.67 |
| radix-map | stable | 100 | corpus32_longest_prefix | 1 / calls | 1 | 272,436 | 186,940 | 272,436 | 186,940 |
| radix-map | stable | 100 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 526,976 | 441,079 | 20,268.31 | 16,964.58 |
| radix-map | stable | 100 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 496,176 | 410,606 | 24,808.80 | 20,530.30 |
| radix-map | stable | 100 | corpus32_range | 15 / auxiliary entries | 1 | 438,708 | 352,951 | 29,247.20 | 23,530.07 |
| radix-map | stable | 100 | cursor_keys_full | 100 / entries | 1 | 455,630 | 370,390 | 4,556.30 | 3,703.90 |
| radix-map | stable | 100 | cursor_values_full | 100 / entries | 1 | 534,459 | 449,219 | 5,344.59 | 4,492.19 |
| radix-map | stable | 100 | edit_hit_single | 1 / calls | 1 | 391,139 | 305,399 | 391,139 | 305,399 |
| radix-map | stable | 100 | first | 1 / calls | 1 | 206,011 | 120,771 | 206,011 | 120,771 |
| radix-map | stable | 100 | get_hit_batch32 | 32 / keys | 1 | 422,313 | 337,073 | 13,197.28 | 10,533.53 |
| radix-map | stable | 100 | get_hit_single | 1 / calls | 1 | 184,471 | 99,231 | 184,471 | 99,231 |
| radix-map | stable | 100 | get_miss_batch32 | 32 / keys | 1 | 305,575 | 220,335 | 9,549.22 | 6,885.47 |
| radix-map | stable | 100 | get_miss_single | 1 / calls | 1 | 102,991 | 17,751 | 102,991 | 17,751 |
| radix-map | stable | 100 | insert_existing_single | 1 / calls | 1 | 384,116 | 298,376 | 384,116 | 298,376 |
| radix-map | stable | 100 | insert_new_batch32 | 32 / entries | 1 | 1,682,904 | 1,597,164 | 52,590.75 | 49,911.38 |
| radix-map | stable | 100 | insert_new_single | 1 / calls | 1 | 392,809 | 307,069 | 392,809 | 307,069 |
| radix-map | stable | 100 | is_empty | 1 / calls | 1 | 96,320 | 11,094 | 96,320 | 11,094 |
| radix-map | stable | 100 | iter_full | 100 / entries | 1 | 536,307 | 451,067 | 5,363.07 | 4,510.67 |
| radix-map | stable | 100 | iter_prefix32 | 32 / entries | 1 | 308,711 | 223,471 | 9,647.22 | 6,983.47 |
| radix-map | stable | 100 | keys_full | 100 / entries | 1 | 455,914 | 370,674 | 4,559.14 | 3,706.74 |
| radix-map | stable | 100 | keys_try_next_full | 100 / entries | 1 | 453,389 | 368,149 | 4,533.89 | 3,681.49 |
| radix-map | stable | 100 | last | 1 / calls | 1 | 202,261 | 117,021 | 202,261 | 117,021 |
| radix-map | stable | 100 | len | 1 / calls | 1 | 96,307 | 11,081 | 96,307 | 11,081 |
| radix-map | stable | 100 | longest_prefix_hit | 1 / calls | 1 | 185,984 | 100,744 | 185,984 | 100,744 |
| radix-map | stable | 100 | longest_prefix_miss | 1 / calls | 1 | 102,567 | 17,327 | 102,567 | 17,327 |
| radix-map | stable | 100 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 100 | page_first32 | 32 / entries | 1 | 316,554 | 231,303 | 9,892.31 | 7,228.22 |
| radix-map | stable | 100 | page_seek75_next32 | 24 / entries | 1 | 349,595 | 264,344 | 14,566.46 | 11,014.33 |
| radix-map | stable | 100 | populate | 100 / entry | 1 | 3,535,243 | 3,449,172 | 35,352.43 | 34,491.72 |
| radix-map | stable | 100 | prefix_iter_group | 100 / entries | 1 | 674,784 | 589,544 | 6,747.84 | 5,895.44 |
| radix-map | stable | 100 | prefix_miss | 1 / calls | 1 | 140,664 | 55,424 | 140,664 | 55,424 |
| radix-map | stable | 100 | prefix_page32 | 32 / entries | 1 | 355,783 | 270,532 | 11,118.22 | 8,454.12 |
| radix-map | stable | 100 | put_existing_single | 1 / calls | 1 | 383,403 | 297,663 | 383,403 | 297,663 |
| radix-map | stable | 100 | put_new_single | 1 / calls | 1 | 392,096 | 306,356 | 392,096 | 306,356 |
| radix-map | stable | 100 | range_iter_seek75_page32 | 25 / entries | 1 | 386,498 | 301,258 | 15,459.92 | 12,050.32 |
| radix-map | stable | 100 | range_seek75_page32 | 25 / entries | 1 | 389,553 | 304,302 | 15,582.12 | 12,172.08 |
| radix-map | stable | 100 | remove_hit_single | 1 / calls | 1 | 401,919 | 316,179 | 401,919 | 316,179 |
| radix-map | stable | 100 | remove_miss_single | 1 / calls | 1 | 199,266 | 113,526 | 199,266 | 113,526 |
| radix-map | stable | 100 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100 | swap_existing_single | 1 / calls | 1 | 391,126 | 305,386 | 391,126 | 305,386 |
| radix-map | stable | 100 | swap_new_single | 1 / calls | 1 | 396,142 | 310,402 | 396,142 | 310,402 |
| radix-map | stable | 100 | take_hit_single | 1 / calls | 1 | 409,161 | 323,421 | 409,161 | 323,421 |
| radix-map | stable | 100 | take_miss_single | 1 / calls | 1 | 182,675 | 96,935 | 182,675 | 96,935 |
| radix-map | stable | 100 | try_next_full | 100 / entries | 1 | 533,274 | 448,034 | 5,332.74 | 4,480.34 |
| radix-map | stable | 100 | try_next_key_full | 100 / entries | 1 | 453,073 | 367,833 | 4,530.73 | 3,678.33 |
| radix-map | stable | 100 | values_full | 100 / entries | 1 | 534,825 | 449,585 | 5,348.25 | 4,495.85 |
| radix-map | stable | 100 | values_try_next_full | 100 / entries | 1 | 533,183 | 447,943 | 5,331.83 | 4,479.43 |
| radix-map | stable | 100,000 | clear_all_bounded | 100,000 / entries | 98 | 19,758,161,806 | 19,749,759,286 | 197,581.62 | 197,497.59 |
| radix-map | stable | 100,000 | clear_step32 | 32 / entries | 1 | 11,389,345 | 11,303,605 | 355,917.03 | 353,237.66 |
| radix-map | stable | 100,000 | contains_key_hit | 1 / calls | 1 | 108,109 | 22,886 | 108,109 | 22,886 |
| radix-map | stable | 100,000 | contains_key_miss | 1 / calls | 1 | 107,226 | 22,003 | 107,226 | 22,003 |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 3 / keys | 1 | 184,698 | 99,500 | 61,566 | 33,166.67 |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 1 / calls | 1 | 272,249 | 186,774 | 272,249 | 186,774 |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 26 / auxiliary entries | 1 | 532,090 | 446,388 | 20,465 | 17,168.77 |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 20 / auxiliary entries | 1 | 498,308 | 412,827 | 24,915.40 | 20,641.35 |
| radix-map | stable | 100,000 | corpus32_range | 15 / auxiliary entries | 1 | 440,194 | 354,594 | 29,346.27 | 23,639.60 |
| radix-map | stable | 100,000 | cursor_keys_full | 100,000 / entries | 1 | 304,314,483 | 304,229,243 | 3,043.14 | 3,042.29 |
| radix-map | stable | 100,000 | cursor_values_full | 100,000 / entries | 1 | 383,358,832 | 383,273,592 | 3,833.59 | 3,832.74 |
| radix-map | stable | 100,000 | edit_hit_single | 1 / calls | 1 | 825,753 | 740,013 | 825,753 | 740,013 |
| radix-map | stable | 100,000 | first | 1 / calls | 1 | 235,052 | 149,812 | 235,052 | 149,812 |
| radix-map | stable | 100,000 | get_hit_batch32 | 32 / keys | 1 | 3,034,698 | 2,949,576 | 94,834.31 | 92,174.25 |
| radix-map | stable | 100,000 | get_hit_single | 1 / calls | 1 | 188,473 | 103,233 | 188,473 | 103,233 |
| radix-map | stable | 100,000 | get_miss_batch32 | 32 / keys | 1 | 660,208 | 575,086 | 20,631.50 | 17,971.44 |
| radix-map | stable | 100,000 | get_miss_single | 1 / calls | 1 | 106,993 | 21,753 | 106,993 | 21,753 |
| radix-map | stable | 100,000 | insert_existing_single | 1 / calls | 1 | 734,393 | 648,653 | 734,393 | 648,653 |
| radix-map | stable | 100,000 | insert_new_batch32 | 32 / entries | 1 | 4,208,704 | 4,123,082 | 131,522 | 128,846.31 |
| radix-map | stable | 100,000 | insert_new_single | 1 / calls | 1 | 845,163 | 759,423 | 845,163 | 759,423 |
| radix-map | stable | 100,000 | is_empty | 1 / calls | 1 | 96,440 | 11,214 | 96,440 | 11,214 |
| radix-map | stable | 100,000 | iter_full | 100,000 / entries | 1 | 385,158,674 | 385,073,434 | 3,851.59 | 3,850.73 |
| radix-map | stable | 100,000 | iter_prefix32 | 32 / entries | 1 | 2,584,730 | 2,499,490 | 80,772.81 | 78,109.06 |
| radix-map | stable | 100,000 | keys_full | 100,000 / entries | 1 | 304,314,561 | 304,229,321 | 3,043.15 | 3,042.29 |
| radix-map | stable | 100,000 | keys_try_next_full | 100,000 / entries | 1 | 302,214,342 | 302,129,102 | 3,022.14 | 3,021.29 |
| radix-map | stable | 100,000 | last | 1 / calls | 1 | 224,250 | 139,010 | 224,250 | 139,010 |
| radix-map | stable | 100,000 | len | 1 / calls | 1 | 96,427 | 11,201 | 96,427 | 11,201 |
| radix-map | stable | 100,000 | longest_prefix_hit | 1 / calls | 1 | 190,114 | 104,878 | 190,114 | 104,878 |
| radix-map | stable | 100,000 | longest_prefix_miss | 1 / calls | 1 | 106,808 | 21,572 | 106,808 | 21,572 |
| radix-map | stable | 100,000 | new_empty | 1 / calls | 1 | 407,481 | 319,984 | 407,481 | 319,984 |
| radix-map | stable | 100,000 | page_first32 | 32 / entries | 1 | 2,586,382 | 2,501,012 | 80,824.44 | 78,156.62 |
| radix-map | stable | 100,000 | page_seek75_next32 | 32 / entries | 1 | 2,716,430 | 2,631,060 | 84,888.44 | 82,220.62 |
| radix-map | stable | 100,000 | populate | 100,000 / entry | 196 | 12,219,367,522 | 12,202,560,692 | 122,193.68 | 122,025.61 |
| radix-map | stable | 100,000 | prefix_iter_group | 256 / entries | 1 | 13,286,425 | 13,201,185 | 51,900.10 | 51,567.13 |
| radix-map | stable | 100,000 | prefix_miss | 1 / calls | 1 | 104,694 | 19,468 | 104,694 | 19,468 |
| radix-map | stable | 100,000 | prefix_page32 | 32 / entries | 1 | 3,011,349 | 2,925,979 | 94,104.66 | 91,436.84 |
| radix-map | stable | 100,000 | put_existing_single | 1 / calls | 1 | 733,680 | 647,940 | 733,680 | 647,940 |
| radix-map | stable | 100,000 | put_new_single | 1 / calls | 1 | 844,450 | 758,710 | 844,450 | 758,710 |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 32 / entries | 1 | 2,791,146 | 2,705,906 | 87,223.31 | 84,559.56 |
| radix-map | stable | 100,000 | range_seek75_page32 | 32 / entries | 1 | 2,799,446 | 2,714,076 | 87,482.69 | 84,814.88 |
| radix-map | stable | 100,000 | remove_hit_single | 1 / calls | 1 | 798,063 | 712,323 | 798,063 | 712,323 |
| radix-map | stable | 100,000 | remove_miss_single | 1 / calls | 1 | 223,838 | 138,098 | 223,838 | 138,098 |
| radix-map | stable | 100,000 | storage | 1 / calls | 1 | 95,498 | 10,272 | 95,498 | 10,272 |
| radix-map | stable | 100,000 | swap_existing_single | 1 / calls | 1 | 825,740 | 740,000 | 825,740 | 740,000 |
| radix-map | stable | 100,000 | swap_new_single | 1 / calls | 1 | 854,837 | 769,097 | 854,837 | 769,097 |
| radix-map | stable | 100,000 | take_hit_single | 1 / calls | 1 | 809,417 | 723,677 | 809,417 | 723,677 |
| radix-map | stable | 100,000 | take_miss_single | 1 / calls | 1 | 188,124 | 102,384 | 188,124 | 102,384 |
| radix-map | stable | 100,000 | try_next_full | 100,000 / entries | 1 | 382,558,241 | 382,473,001 | 3,825.58 | 3,824.73 |
| radix-map | stable | 100,000 | try_next_key_full | 100,000 / entries | 1 | 302,214,026 | 302,128,786 | 3,022.14 | 3,021.29 |
| radix-map | stable | 100,000 | values_full | 100,000 / entries | 1 | 383,358,992 | 383,273,752 | 3,833.59 | 3,832.74 |
| radix-map | stable | 100,000 | values_try_next_full | 100,000 / entries | 1 | 382,558,356 | 382,473,116 | 3,825.58 | 3,824.73 |
| rtree | retained | 100 | insert-batch | 32 / call | 1 | 1,555,158 | 1,469,293 | 48,598.69 | 45,915.41 |
| rtree | retained | 100 | insert-duplicate | 1 / call | 1 | 312,086 | 226,190 | 312,086 | 226,190 |
| rtree | retained | 100 | insert-single | 1 / call | 1 | 199,342 | 113,446 | 199,342 | 113,446 |
| rtree | retained | 100 | is-empty | 1 / call | 1 | 95,311 | 10,421 | 95,311 | 10,421 |
| rtree | retained | 100 | len | 1 / call | 1 | 95,317 | 10,427 | 95,317 | 10,427 |
| rtree | retained | 100 | populate | 100 / entry | 1 | 3,020,943 | 2,935,307 | 30,209.43 | 29,353.07 |
| rtree | retained | 100 | remove-batch | 32 / call | 1 | 1,099,229 | 1,013,364 | 34,350.91 | 31,667.62 |
| rtree | retained | 100 | remove-budget-4096 | 1 / call | 1 | 197,226 | 111,330 | 197,226 | 111,330 |
| rtree | retained | 100 | remove-budget-65536 | 1 / call | 1 | 197,226 | 111,330 | 197,226 | 111,330 |
| rtree | retained | 100 | remove-missing | 1 / call | 1 | 99,855 | 13,959 | 99,855 | 13,959 |
| rtree | retained | 100 | remove-missing-budget-1 | 1 / call | 1 | 99,609 | 13,713 | 99,609 | 13,713 |
| rtree | retained | 100 | remove-single | 1 / call | 1 | 197,461 | 111,565 | 197,461 | 111,565 |
| rtree | retained | 100 | search-boundary | 1 / call | 1 | 107,359 | 22,085 | 107,359 | 22,085 |
| rtree | retained | 100 | search-page-node-budget | 1 / call | 1 | 101,823 | 16,549 | 101,823 | 16,549 |
| rtree | retained | 100 | search-pages-budget-1 | 100 / entry | 1 | 273,240 | 187,966 | 2,732.40 | 1,879.66 |
| rtree | retained | 100 | search-pages-budget-128 | 100 / entry | 1 | 216,385 | 131,111 | 2,163.85 | 1,311.11 |
| rtree | retained | 100 | search-pages-budget-8 | 100 / entry | 1 | 211,310 | 126,036 | 2,113.10 | 1,260.36 |
| rtree | retained | 100 | search-pages-result-1 | 100 / entry | 1 | 635,831 | 550,557 | 6,358.31 | 5,505.57 |
| rtree | retained | 100 | search-pages-result-256 | 100 / entry | 1 | 195,606 | 110,332 | 1,956.06 | 1,103.32 |
| rtree | retained | 100 | search-point-hit | 1 / call | 1 | 111,615 | 26,341 | 111,615 | 26,341 |
| rtree | retained | 100 | search-point-miss | 1 / call | 1 | 100,298 | 15,024 | 100,298 | 15,024 |
| rtree | retained | 100 | search-window | 1 / call | 1 | 140,995 | 55,866 | 140,995 | 55,866 |
| rtree | retained | 100,000 | insert-batch | 32 / call | 1 | 3,682,686 | 3,596,935 | 115,083.94 | 112,404.22 |
| rtree | retained | 100,000 | insert-duplicate | 1 / call | 1 | 1,568,991 | 1,483,095 | 1,568,991 | 1,483,095 |
| rtree | retained | 100,000 | insert-single | 1 / call | 1 | 1,191,615 | 1,105,719 | 1,191,615 | 1,105,719 |
| rtree | retained | 100,000 | is-empty | 1 / call | 1 | 95,431 | 10,541 | 95,431 | 10,541 |
| rtree | retained | 100,000 | len | 1 / call | 1 | 95,437 | 10,547 | 95,437 | 10,547 |
| rtree | retained | 100,000 | populate | 100,000 / entry | 196 | 8,960,130,060 | 8,943,319,488 | 89,601.30 | 89,433.19 |
| rtree | retained | 100,000 | remove-batch | 32 / call | 1 | 22,431,055 | 22,345,304 | 700,970.47 | 698,290.75 |
| rtree | retained | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,710,696 | 2,624,800 | 2,710,696 | 2,624,800 |
| rtree | retained | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,710,696 | 2,624,800 | 2,710,696 | 2,624,800 |
| rtree | retained | 100,000 | remove-missing | 1 / call | 1 | 180,033 | 94,137 | 180,033 | 94,137 |
| rtree | retained | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 180,008 | 94,112 | 180,008 | 94,112 |
| rtree | retained | 100,000 | remove-single | 1 / call | 1 | 2,709,392 | 2,623,496 | 2,709,392 | 2,623,496 |
| rtree | retained | 100,000 | search-boundary | 1 / call | 1 | 788,540 | 703,266 | 788,540 | 703,266 |
| rtree | retained | 100,000 | search-page-node-budget | 1 / call | 1 | 181,929 | 96,655 | 181,929 | 96,655 |
| rtree | retained | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 214,793,333 | 214,708,059 | 2,147.93 | 2,147.08 |
| rtree | retained | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 137,220,944 | 137,135,670 | 1,372.21 | 1,371.36 |
| rtree | retained | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 140,708,530 | 140,623,256 | 1,407.09 | 1,406.23 |
| rtree | retained | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 557,556,552 | 557,471,278 | 5,575.57 | 5,574.71 |
| rtree | retained | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 119,686,054 | 119,600,780 | 1,196.86 | 1,196.01 |
| rtree | retained | 100,000 | search-point-hit | 1 / call | 1 | 2,148,881 | 2,063,607 | 2,148,881 | 2,063,607 |
| rtree | retained | 100,000 | search-point-miss | 1 / call | 1 | 180,435 | 95,161 | 180,435 | 95,161 |
| rtree | retained | 100,000 | search-window | 1 / call | 1 | 980,770 | 895,641 | 980,770 | 895,641 |
| rtree | stable | 100 | insert-batch | 32 / call | 1 | 1,573,229 | 1,487,028 | 49,163.41 | 46,469.62 |
| rtree | stable | 100 | insert-duplicate | 1 / call | 1 | 473,671 | 387,467 | 473,671 | 387,467 |
| rtree | stable | 100 | insert-single | 1 / call | 1 | 363,164 | 276,960 | 363,164 | 276,960 |
| rtree | stable | 100 | is-empty | 1 / call | 1 | 96,101 | 10,989 | 96,101 | 10,989 |
| rtree | stable | 100 | len | 1 / call | 1 | 96,107 | 10,995 | 96,107 | 10,995 |
| rtree | stable | 100 | populate | 100 / entry | 1 | 3,231,741 | 3,145,764 | 32,317.41 | 31,457.64 |
| rtree | stable | 100 | remove-batch | 32 / call | 1 | 1,301,732 | 1,215,531 | 40,679.12 | 37,985.34 |
| rtree | stable | 100 | remove-budget-4096 | 1 / call | 1 | 361,420 | 275,167 | 361,420 | 275,167 |
| rtree | stable | 100 | remove-budget-65536 | 1 / call | 1 | 361,420 | 275,167 | 361,420 | 275,167 |
| rtree | stable | 100 | remove-missing | 1 / call | 1 | 182,927 | 96,723 | 182,927 | 96,723 |
| rtree | stable | 100 | remove-missing-budget-1 | 1 / call | 1 | 182,731 | 96,478 | 182,731 | 96,478 |
| rtree | stable | 100 | remove-single | 1 / call | 1 | 361,697 | 275,493 | 361,697 | 275,493 |
| rtree | stable | 100 | search-boundary | 1 / call | 1 | 191,435 | 105,804 | 191,435 | 105,804 |
| rtree | stable | 100 | search-page-node-budget | 1 / call | 1 | 184,938 | 99,307 | 184,938 | 99,307 |
| rtree | stable | 100 | search-pages-budget-1 | 100 / entry | 1 | 370,441 | 284,810 | 3,704.41 | 2,848.10 |
| rtree | stable | 100 | search-pages-budget-128 | 100 / entry | 1 | 310,748 | 225,117 | 3,107.48 | 2,251.17 |
| rtree | stable | 100 | search-pages-budget-8 | 100 / entry | 1 | 306,381 | 220,750 | 3,063.81 | 2,207.50 |
| rtree | stable | 100 | search-pages-result-1 | 100 / entry | 1 | 773,906 | 688,275 | 7,739.06 | 6,882.75 |
| rtree | stable | 100 | search-pages-result-256 | 100 / entry | 1 | 292,104 | 206,473 | 2,921.04 | 2,064.73 |
| rtree | stable | 100 | search-point-hit | 1 / call | 1 | 196,125 | 110,494 | 196,125 | 110,494 |
| rtree | stable | 100 | search-point-miss | 1 / call | 1 | 183,413 | 97,782 | 183,413 | 97,782 |
| rtree | stable | 100 | search-window | 1 / call | 1 | 228,806 | 143,320 | 228,806 | 143,320 |
| rtree | stable | 100,000 | insert-batch | 32 / call | 1 | 3,898,093 | 3,811,996 | 121,815.41 | 119,124.88 |
| rtree | stable | 100,000 | insert-duplicate | 1 / call | 1 | 1,731,018 | 1,644,900 | 1,731,018 | 1,644,900 |
| rtree | stable | 100,000 | insert-single | 1 / call | 1 | 1,276,383 | 1,190,265 | 1,276,383 | 1,190,265 |
| rtree | stable | 100,000 | is-empty | 1 / call | 1 | 96,335 | 11,109 | 96,335 | 11,109 |
| rtree | stable | 100,000 | len | 1 / call | 1 | 96,341 | 11,115 | 96,341 | 11,115 |
| rtree | stable | 100,000 | populate | 100,000 / entry | 196 | 9,233,433,428 | 9,216,541,498 | 92,334.33 | 92,165.41 |
| rtree | stable | 100,000 | remove-batch | 32 / call | 1 | 19,873,553 | 19,787,456 | 621,048.53 | 618,358 |
| rtree | stable | 100,000 | remove-budget-4096 | 1 / call | 1 | 2,248,599 | 2,162,336 | 2,248,599 | 2,162,336 |
| rtree | stable | 100,000 | remove-budget-65536 | 1 / call | 1 | 2,248,599 | 2,162,336 | 2,248,599 | 2,162,336 |
| rtree | stable | 100,000 | remove-missing | 1 / call | 1 | 182,905 | 96,787 | 182,905 | 96,787 |
| rtree | stable | 100,000 | remove-missing-budget-1 | 1 / call | 1 | 183,156 | 96,893 | 183,156 | 96,893 |
| rtree | stable | 100,000 | remove-single | 1 / call | 1 | 2,249,730 | 2,163,612 | 2,249,730 | 2,163,612 |
| rtree | stable | 100,000 | search-boundary | 1 / call | 1 | 561,081 | 475,440 | 561,081 | 475,440 |
| rtree | stable | 100,000 | search-page-node-budget | 1 / call | 1 | 185,066 | 99,425 | 185,066 | 99,425 |
| rtree | stable | 100,000 | search-pages-budget-1 | 100,000 / entry | 1 | 233,737,586 | 233,651,945 | 2,337.38 | 2,336.52 |
| rtree | stable | 100,000 | search-pages-budget-128 | 100,000 / entry | 1 | 159,848,308 | 159,762,667 | 1,598.48 | 1,597.63 |
| rtree | stable | 100,000 | search-pages-budget-8 | 100,000 / entry | 1 | 160,506,985 | 160,421,344 | 1,605.07 | 1,604.21 |
| rtree | stable | 100,000 | search-pages-result-1 | 100,000 / entry | 1 | 617,728,601 | 617,642,960 | 6,177.29 | 6,176.43 |
| rtree | stable | 100,000 | search-pages-result-256 | 100,000 / entry | 1 | 139,452,386 | 139,366,745 | 1,394.52 | 1,393.67 |
| rtree | stable | 100,000 | search-point-hit | 1 / call | 1 | 1,617,314 | 1,531,673 | 1,617,314 | 1,531,673 |
| rtree | stable | 100,000 | search-point-miss | 1 / call | 1 | 183,572 | 97,931 | 183,572 | 97,931 |
| rtree | stable | 100,000 | search-window | 1 / call | 1 | 677,205 | 591,730 | 677,205 | 591,730 |

## Bloom filter observations

The fixture uses 12 bits per configured item and seed 0. Each row queries 4,096 deterministic keys absent from the inserted set. An independent hash/bit model verifies the membership outputs and reported filter information. Raw 0/1 observations remain in `steps.csv` and `api.json.gz`. This is an observed rate for this fixture, not a false-positive guarantee for other distributions or an exact set size. Repeated deterministic trials are not independent random samples.

| Placement | Configured capacity | Trial | Absent probes | False positives | Observed rate |
|---|---:|---:|---:|---:|---:|
| retained | 100 | 1 | 4,096 | 12 | 0.2930% |
| retained | 100,000 | 1 | 4,096 | 26 | 0.6348% |
| stable | 100 | 1 | 4,096 | 12 | 0.2930% |
| stable | 100,000 | 1 | 4,096 | 26 | 0.6348% |

## Committed memory

Median before → after (net change) for each case. Full counters, all IC capacities and the median of each trial's maximum observed committed snapshot are in the memory CSVs. Missing counters remain unavailable.

| Collection | Placement | Size | Case | Wasm capacity bytes | Stable capacity bytes | Allocated block bytes |
|---|---|---:|---|---:|---:|---:|
| blob | retained | 100 | append_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | append_chunk16000 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 54,528 (16,384) |
| blob | retained | 100 | append_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | builder_stats | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_full_chunk16000 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_full_chunk4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_prefix64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_middle128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | cursor_seek_past_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | finish | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | finish_idempotent | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 38,144 (18,432) |
| blob | retained | 100 | read_range_chunk_boundary128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_first64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_middle128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | read_range_past_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100 | stats | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 38,144 → 38,144 (0) |
| blob | retained | 100,000 | append_byte | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | append_chunk16000 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 152,832 (16,384) |
| blob | retained | 100,000 | append_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | builder_stats | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_full_chunk16000 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_full_chunk4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_prefix64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_middle128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | cursor_seek_past_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | finish | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | finish_idempotent | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 136,448 (116,736) |
| blob | retained | 100,000 | read_range_chunk_boundary128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_first64 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_middle128 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | read_range_past_eof | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | retained | 100,000 | stats | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100 | append_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | append_chunk16000 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 54,528 (16,384) |
| blob | stable | 100 | append_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | builder_stats | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_full_chunk16000 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_full_chunk4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_prefix64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_middle128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | cursor_seek_past_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | finish | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | finish_idempotent | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 38,144 (18,432) |
| blob | stable | 100 | read_range_chunk_boundary128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_first64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_middle128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | read_range_past_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100 | stats | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 38,144 → 38,144 (0) |
| blob | stable | 100,000 | append_byte | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | append_chunk16000 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 152,832 (16,384) |
| blob | stable | 100,000 | append_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | builder_stats | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_full_chunk16000 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_full_chunk4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_prefix64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_middle128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | cursor_seek_past_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | finish | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | finish_idempotent | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 136,448 (116,736) |
| blob | stable | 100,000 | read_range_chunk_boundary128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_first64 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_middle128 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | read_range_past_eof | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| blob | stable | 100,000 | stats | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 136,448 → 136,448 (0) |
| bloom-filter | retained | 100 | capacity | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | clear | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_miss_batch4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | extend_duplicates32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | info | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | insert_after_clear | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | insert_duplicate_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | is_empty_cleared | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | is_empty_populated | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 24,576 (0) |
| bloom-filter | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 25,088 (512) |
| bloom-filter | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 24,576 (4,864) |
| bloom-filter | retained | 100 | with_config | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,576 → 25,088 (512) |
| bloom-filter | retained | 100,000 | capacity | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | clear | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | contains_miss_batch4096 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | extend_duplicates32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | info | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | insert_after_clear | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | insert_duplicate_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | is_empty_cleared | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | is_empty_populated | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 225,536 (0) |
| bloom-filter | retained | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 226,048 (512) |
| bloom-filter | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 225,536 (205,824) |
| bloom-filter | retained | 100,000 | with_config | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 225,536 → 226,048 (512) |
| bloom-filter | stable | 100 | capacity | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | clear | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_miss_batch4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | extend_duplicates32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | info | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | insert_after_clear | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | insert_duplicate_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | is_empty_cleared | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | is_empty_populated | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 24,576 (0) |
| bloom-filter | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 25,088 (512) |
| bloom-filter | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 24,576 (4,864) |
| bloom-filter | stable | 100 | with_config | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,576 → 25,088 (512) |
| bloom-filter | stable | 100,000 | capacity | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | clear | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | contains_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | contains_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | contains_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | contains_miss_batch4096 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | contains_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | extend_duplicates32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | info | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | insert_after_clear | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | insert_duplicate_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | is_empty_cleared | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | is_empty_populated | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 225,536 (0) |
| bloom-filter | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 226,048 (512) |
| bloom-filter | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 225,536 (205,824) |
| bloom-filter | stable | 100,000 | with_config | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 225,536 → 226,048 (512) |
| deque | retained | 100 | back | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | front | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | pop_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 24,320 (4,352) |
| deque | retained | 100 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | push_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 24,320 → 24,320 (0) |
| deque | retained | 100,000 | back | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | front | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | pop_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,968 → 966,400 (946,432) |
| deque | retained | 100,000 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_back_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | push_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | retained | 100,000 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100 | back | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | front | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | pop_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 24,320 (4,352) |
| deque | stable | 100 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | push_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 24,320 → 24,320 (0) |
| deque | stable | 100,000 | back | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | front | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_any_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_any_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_from_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_from_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_read_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_remaining | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_size_hint | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | iter_try_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | pop_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,968 → 966,400 (946,432) |
| deque | stable | 100,000 | push_back_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_back_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_front_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | push_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_end | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_middle32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | read_page_tail32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_budget256 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| deque | stable | 100,000 | truncate_front_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 966,400 → 966,400 (0) |
| hash-map | retained | 100 | all_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | all_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | any_false | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | any_true | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 27,904 (-8,704) |
| hash-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 40,704 (4,096) |
| hash-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 37,120 (512) |
| hash-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,200 → 36,608 (17,408) |
| hash-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 36,608 → 36,608 (0) |
| hash-map | retained | 100,000 | all_false | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | all_true | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | any_false | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | any_true | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | clear_all_bounded | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 27,904 (-28,623,360) |
| hash-map | retained | 100,000 | clear_step32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | contains_key_hit | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | contains_key_miss | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | cursor_keys_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | cursor_values_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | edit_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | edit_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | extend_mixed32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | retained | 100,000 | find_hit | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | find_miss | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | fold_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | for_each_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_hit_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_key_value_hit | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_key_value_miss | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_miss_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | get_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | insert_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | insert_new_batch32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,659,456 (8,192) |
| hash-map | retained | 100,000 | insert_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | insert_partition_boundary_probe | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | retained | 100,000 | is_empty | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | iter_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | iter_prefix32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | keys_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | keys_try_next_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | len | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | new_empty | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,776 (512) |
| hash-map | retained | 100,000 | populate | 18,153,472 → 46,465,024 (28,311,552) | 65,536 → 65,536 (0) | 19,200 → 28,651,264 (28,632,064) |
| hash-map | retained | 100,000 | put_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | put_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | remove_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | remove_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | replace_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | replace_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | storage | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | swap_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | swap_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | take_hit_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | take_miss_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | try_extend_mixed32 | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | retained | 100,000 | try_next_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | try_next_key_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | upsert_existing_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | upsert_new_single | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | values_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | retained | 100,000 | values_try_next_full | 46,465,024 → 46,465,024 (0) | 65,536 → 65,536 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100 | all_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | all_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | any_false | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | any_true | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 27,904 (-8,704) |
| hash-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | find_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | find_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | for_each_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 40,704 (4,096) |
| hash-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 37,120 (512) |
| hash-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,200 → 36,608 (17,408) |
| hash-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 36,608 → 36,608 (0) |
| hash-map | stable | 100,000 | all_false | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | all_true | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | any_false | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | any_true | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 27,904 (-28,623,360) |
| hash-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | stable | 100,000 | find_hit | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | find_miss | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | fold_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | for_each_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,659,456 (8,192) |
| hash-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | insert_partition_boundary_probe | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,776 (512) |
| hash-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 29,687,808 (28,311,552) | 19,200 → 28,651,264 (28,632,064) |
| hash-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | try_extend_mixed32 | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,655,360 (4,096) |
| hash-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| hash-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 29,687,808 → 29,687,808 (0) | 28,651,264 → 28,651,264 (0) |
| map | retained | 100 | all_false_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | all_true_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | any_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | any_miss_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | clear_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 20,224 (-11,776) |
| map | retained | 100 | clear_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 28,928 (-3,072) |
| map | retained | 100 | collect_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | copied | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 46,336 (14,336) |
| map | retained | 100 | copy_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 46,336 (13,824) |
| map | retained | 100 | cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_existing32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 35,072 (3,072) |
| map | retained | 100 | filter_map_half | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 41,728 (9,728) |
| map | retained | 100 | filter_map_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,512 → 41,728 (9,216) |
| map | retained | 100 | find_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_middle | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | find_miss_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | fold | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | for_each | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | from_iter | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 44,800 (12,800) |
| map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | iter_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_rev_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | new | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,512 (512) |
| map | retained | 100 | pop_first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | pop_last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 32,000 (12,288) |
| map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_keys_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_page_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | read_page_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | retain_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 28,928 (-3,072) |
| map | retained | 100 | retain_budget32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 30,464 (-1,536) |
| map | retained | 100 | reverse_cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | reverse_values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_entry_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_entry_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_extend_new32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 35,072 (3,072) |
| map | retained | 100 | try_fold_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_fold_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100 | values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 32,000 → 32,000 (0) |
| map | retained | 100,000 | all_false_first | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | all_true_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | any_first | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | any_miss_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | clear_all_bounded1024 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 20,224 (-7,088,640) |
| map | retained | 100,000 | clear_budget32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,105,792 (-3,072) |
| map | retained | 100,000 | collect_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | contains_key_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | contains_key_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | copied | 24,444,928 → 34,930,688 (10,485,760) | 65,536 → 65,536 (0) | 7,108,864 → 17,105,664 (9,996,800) |
| map | retained | 100,000 | copy_into_all_bounded1024 | 24,444,928 → 34,930,688 (10,485,760) | 65,536 → 65,536 (0) | 7,109,376 → 17,105,664 (9,996,288) |
| map | retained | 100,000 | cursor_keys_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | cursor_values_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | edit_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | edit_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | extend_existing32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | extend_mixed32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | extend_new32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | retained | 100,000 | filter_map_half | 24,444,928 → 29,687,808 (5,242,880) | 65,536 → 65,536 (0) | 7,108,864 → 12,109,056 (5,000,192) |
| map | retained | 100,000 | filter_map_into_all_bounded1024 | 24,444,928 → 29,687,808 (5,242,880) | 65,536 → 65,536 (0) | 7,109,376 → 12,109,056 (4,999,680) |
| map | retained | 100,000 | find_first | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | find_last | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | find_middle | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | find_miss_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | first | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | fold | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | for_each | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | from_iter | 24,444,928 → 34,930,688 (10,485,760) | 65,536 → 65,536 (0) | 7,108,864 → 17,105,664 (9,996,800) |
| map | retained | 100,000 | get_hit_batch32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_key_value_hit | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_key_value_miss | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | get_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | insert_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | insert_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | is_empty | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_from_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_rev_from_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_rev_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | iter_rev_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_range_rev_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_range_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_rev_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_rev_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | keys_try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | last | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | len | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | new | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,109,376 (512) |
| map | retained | 100,000 | pop_first | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | pop_last | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | populate | 18,153,472 → 24,444,928 (6,291,456) | 65,536 → 65,536 (0) | 19,712 → 7,108,864 (7,089,152) |
| map | retained | 100,000 | put_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | put_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | range_rev_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | range_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_keys_rev_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_keys_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_page_rev_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | read_page_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | remove_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | remove_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | replace_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | replace_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | retain_all_bounded1024 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 4,246,272 (-2,862,592) |
| map | retained | 100,000 | retain_budget32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,107,328 (-1,536) |
| map | retained | 100,000 | reverse_cursor_keys_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_cursor_values_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_keys_try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_try_next_key_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | reverse_values_try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | storage | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | swap_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | swap_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_entry_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_entry_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_hit_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | take_miss_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_extend_new32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | retained | 100,000 | try_fold_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_fold_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_next_key_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | upsert_existing_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | upsert_new_single | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | values_full | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | values_prefix32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | retained | 100,000 | values_try_next_seek75_page32 | 24,444,928 → 24,444,928 (0) | 65,536 → 65,536 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100 | all_false_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | all_true_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | any_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | any_miss_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | clear_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 20,224 (-11,776) |
| map | stable | 100 | clear_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 28,928 (-3,072) |
| map | stable | 100 | collect_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | copied | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 46,336 (14,336) |
| map | stable | 100 | copy_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 46,336 (13,824) |
| map | stable | 100 | cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_existing32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 35,072 (3,072) |
| map | stable | 100 | filter_map_half | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 41,728 (9,728) |
| map | stable | 100 | filter_map_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,512 → 41,728 (9,216) |
| map | stable | 100 | find_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_middle | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | find_miss_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | fold | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | for_each | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | from_iter | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 44,800 (12,800) |
| map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | iter_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_rev_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | new | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,512 (512) |
| map | stable | 100 | pop_first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | pop_last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 32,000 (12,288) |
| map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_keys_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_page_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | read_page_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | retain_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 28,928 (-3,072) |
| map | stable | 100 | retain_budget32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 30,464 (-1,536) |
| map | stable | 100 | reverse_cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | reverse_values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_entry_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_entry_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_extend_new32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 35,072 (3,072) |
| map | stable | 100 | try_fold_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_fold_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100 | values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 32,000 → 32,000 (0) |
| map | stable | 100,000 | all_false_first | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | all_true_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | any_first | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | any_miss_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | clear_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 20,224 (-7,088,640) |
| map | stable | 100,000 | clear_budget32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,105,792 (-3,072) |
| map | stable | 100,000 | collect_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | copied | 18,153,472 → 18,153,472 (0) | 7,667,712 → 18,153,472 (10,485,760) | 7,108,864 → 17,105,664 (9,996,800) |
| map | stable | 100,000 | copy_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 18,153,472 (10,485,760) | 7,109,376 → 17,105,664 (9,996,288) |
| map | stable | 100,000 | cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | edit_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | extend_existing32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | extend_mixed32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | extend_new32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | stable | 100,000 | filter_map_half | 18,153,472 → 18,153,472 (0) | 7,667,712 → 12,910,592 (5,242,880) | 7,108,864 → 12,109,056 (5,000,192) |
| map | stable | 100,000 | filter_map_into_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 12,910,592 (5,242,880) | 7,109,376 → 12,109,056 (4,999,680) |
| map | stable | 100,000 | find_first | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | find_last | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | find_middle | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | find_miss_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | first | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | fold | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | for_each | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | from_iter | 18,153,472 → 18,153,472 (0) | 7,667,712 → 18,153,472 (10,485,760) | 7,108,864 → 17,105,664 (9,996,800) |
| map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_key_value_hit | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_key_value_miss | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_rev_from_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_rev_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | iter_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_rev_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_rev_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | last | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | new | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,109,376 (512) |
| map | stable | 100,000 | pop_first | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | pop_last | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 7,667,712 (6,291,456) | 19,712 → 7,108,864 (7,089,152) |
| map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | range_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_keys_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_page_rev_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | read_page_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | replace_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | replace_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | retain_all_bounded1024 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 4,246,272 (-2,862,592) |
| map | stable | 100,000 | retain_budget32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,107,328 (-1,536) |
| map | stable | 100,000 | reverse_cursor_keys_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_cursor_values_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_keys_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | reverse_values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_entry_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_entry_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_extend_new32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,110,400 (1,536) |
| map | stable | 100,000 | try_fold_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_fold_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_next_key_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | upsert_existing_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | upsert_new_single | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | values_prefix32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
| map | stable | 100,000 | values_try_next_seek75_page32 | 18,153,472 → 18,153,472 (0) | 7,667,712 → 7,667,712 (0) | 7,108,864 → 7,108,864 (0) |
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
| radix-map | retained | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 41,472 (-12,288) |
| radix-map | retained | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 69,376 → 69,376 (0) |
| radix-map | retained | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | first | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 57,856 (4,096) |
| radix-map | retained | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | last | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | len | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 54,272 (512) |
| radix-map | retained | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | populate | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 19,712 → 53,760 (34,048) |
| radix-map | retained | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | storage | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | values_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 65,536 → 65,536 (0) | 53,760 → 53,760 (0) |
| radix-map | retained | 100,000 | clear_all_bounded | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 41,472 (-14,819,328) |
| radix-map | retained | 100,000 | clear_step32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | contains_key_hit | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | contains_key_miss | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | corpus32_binary_and_empty_keys | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_longest_prefix | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_branching | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_prefix_continuation | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | corpus32_range | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | retained | 100,000 | cursor_keys_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | cursor_values_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | edit_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | first | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_hit_batch32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_miss_batch32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | get_miss_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | insert_existing_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | insert_new_batch32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,864,896 (4,096) |
| radix-map | retained | 100,000 | insert_new_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | is_empty | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | iter_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | iter_prefix32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | keys_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | keys_try_next_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | last | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | len | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | longest_prefix_hit | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | longest_prefix_miss | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | new_empty | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,861,312 (512) |
| radix-map | retained | 100,000 | page_first32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | page_seek75_next32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | populate | 18,153,472 → 32,833,536 (14,680,064) | 65,536 → 65,536 (0) | 19,712 → 14,860,800 (14,841,088) |
| radix-map | retained | 100,000 | prefix_iter_group | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | prefix_miss | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | prefix_page32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | put_existing_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | put_new_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | range_iter_seek75_page32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | range_seek75_page32 | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | remove_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | remove_miss_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | storage | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | swap_existing_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | swap_new_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | take_hit_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | take_miss_single | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | try_next_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | try_next_key_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | values_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | retained | 100,000 | values_try_next_full | 32,833,536 → 32,833,536 (0) | 65,536 → 65,536 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 41,472 (-12,288) |
| radix-map | stable | 100 | clear_step32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | corpus32_range | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 69,376 → 69,376 (0) |
| radix-map | stable | 100 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | first | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | get_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 57,856 (4,096) |
| radix-map | stable | 100 | insert_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | is_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | iter_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | keys_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | last | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | len | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | new_empty | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 54,272 (512) |
| radix-map | stable | 100 | page_first32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 19,712 → 53,760 (34,048) |
| radix-map | stable | 100 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | prefix_miss | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | put_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | put_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | storage | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | swap_new_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | take_hit_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | take_miss_single | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | values_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 1,376,256 → 1,376,256 (0) | 53,760 → 53,760 (0) |
| radix-map | stable | 100,000 | clear_all_bounded | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 41,472 (-14,819,328) |
| radix-map | stable | 100,000 | clear_step32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | contains_key_hit | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | contains_key_miss | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | corpus32_binary_and_empty_keys | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_longest_prefix | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_branching | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_prefix_continuation | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | corpus32_range | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,876,416 → 14,876,416 (0) |
| radix-map | stable | 100,000 | cursor_keys_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | cursor_values_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | edit_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | first | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_hit_batch32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_miss_batch32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | get_miss_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | insert_existing_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | insert_new_batch32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,864,896 (4,096) |
| radix-map | stable | 100,000 | insert_new_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | is_empty | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | iter_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | iter_prefix32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | keys_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | keys_try_next_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | last | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | len | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | longest_prefix_hit | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | longest_prefix_miss | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | new_empty | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,861,312 (512) |
| radix-map | stable | 100,000 | page_first32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | page_seek75_next32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | populate | 18,153,472 → 18,153,472 (0) | 1,376,256 → 16,056,320 (14,680,064) | 19,712 → 14,860,800 (14,841,088) |
| radix-map | stable | 100,000 | prefix_iter_group | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | prefix_miss | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | prefix_page32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | put_existing_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | put_new_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | range_iter_seek75_page32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | range_seek75_page32 | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | remove_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | remove_miss_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | storage | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | swap_existing_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | swap_new_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | take_hit_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | take_miss_single | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | try_next_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | try_next_key_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | values_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
| radix-map | stable | 100,000 | values_try_next_full | 18,153,472 → 18,153,472 (0) | 16,056,320 → 16,056,320 (0) | 14,860,800 → 14,860,800 (0) |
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
| `Blob::cursor` | blob/cursor_full_chunk16000, blob/cursor_full_chunk4096, blob/cursor_prefix64, blob/cursor_seek_eof, blob/cursor_seek_middle128, blob/cursor_seek_past_eof |
| `Blob::is_empty` | blob/is_empty |
| `Blob::len` | blob/len |
| `Blob::read_range` | blob/read_range_chunk_boundary128, blob/read_range_eof, blob/read_range_first64, blob/read_range_full, blob/read_range_middle128, blob/read_range_past_eof |
| `Blob::stats` | blob/stats |
| `BlobBuilder::append` | blob/append_byte, blob/append_chunk16000, blob/append_empty |
| `BlobBuilder::finish` | blob/finish, blob/finish_idempotent |
| `BlobBuilder::stats` | blob/builder_stats |
| `BlobCursor::position` | blob/cursor_full_chunk16000, blob/cursor_full_chunk4096, blob/cursor_prefix64, blob/cursor_seek_eof, blob/cursor_seek_middle128, blob/cursor_seek_past_eof |
| `BlobCursor::read` | blob/cursor_full_chunk16000, blob/cursor_full_chunk4096, blob/cursor_prefix64, blob/cursor_seek_eof, blob/cursor_seek_middle128 |
| `BlobCursor::seek` | blob/cursor_seek_eof, blob/cursor_seek_middle128, blob/cursor_seek_past_eof |
| `BloomConfig::new` | bloom-filter/with_config |
| `BloomFilter::capacity` | bloom-filter/capacity |
| `BloomFilter::clear` | bloom-filter/clear |
| `BloomFilter::contains` | bloom-filter/contains_hit_batch32, bloom-filter/contains_hit_single, bloom-filter/contains_miss_batch32, bloom-filter/contains_miss_batch4096, bloom-filter/contains_miss_single |
| `BloomFilter::extend` | bloom-filter/extend_duplicates32, bloom-filter/extend_new32 |
| `BloomFilter::info` | bloom-filter/info |
| `BloomFilter::insert` | bloom-filter/insert_after_clear, bloom-filter/insert_duplicate_single, bloom-filter/insert_new_single |
| `BloomFilter::is_empty` | bloom-filter/is_empty_cleared, bloom-filter/is_empty_populated |
| `BloomFilter::new` | bloom-filter/new_empty |
| `BloomFilter::with_config` | bloom-filter/with_config |
| `Deque::back` | deque/back |
| `Deque::front` | deque/front |
| `Deque::get` | deque/get_hit_batch32, deque/get_hit_single, deque/get_miss_single |
| `Deque::is_empty` | deque/is_empty |
| `Deque::iter` | deque/iter_full, deque/iter_prefix32 |
| `Deque::iter_from` | deque/iter_all_false, deque/iter_all_true, deque/iter_any_hit, deque/iter_any_miss, deque/iter_find_middle, deque/iter_find_miss, deque/iter_from_end, deque/iter_from_middle32, deque/iter_read_page32, deque/iter_remaining, deque/iter_size_hint, deque/iter_try_fold_full, deque/iter_try_next32 |
| `Deque::len` | deque/len |
| `Deque::pop_back` | deque/pop_back_batch32, deque/pop_back_single |
| `Deque::pop_front` | deque/pop_front_batch32, deque/pop_front_single |
| `Deque::push_back` | deque/push_back_batch32, deque/push_back_single |
| `Deque::push_front` | deque/push_front_batch32, deque/push_front_single |
| `Deque::read_page` | deque/read_page_end, deque/read_page_middle32, deque/read_page_tail32 |
| `Deque::truncate_front` | deque/truncate_front_budget256, deque/truncate_front_budget32, deque/truncate_front_single |
| `HashMap::all` | hash-map/all_false, hash-map/all_true |
| `HashMap::any` | hash-map/any_false, hash-map/any_true |
| `HashMap::clear` | hash-map/clear_all_bounded, hash-map/clear_step32 |
| `HashMap::contains_key` | hash-map/contains_key_hit, hash-map/contains_key_miss |
| `HashMap::edit` | hash-map/edit_hit_single, hash-map/edit_miss_single |
| `HashMap::extend` | hash-map/extend_mixed32 |
| `HashMap::find` | hash-map/find_hit, hash-map/find_miss |
| `HashMap::fold` | hash-map/fold_full |
| `HashMap::for_each` | hash-map/for_each_full |
| `HashMap::get` | hash-map/get_hit_batch32, hash-map/get_hit_single, hash-map/get_miss_batch32, hash-map/get_miss_single |
| `HashMap::get_key_value` | hash-map/get_key_value_hit, hash-map/get_key_value_miss |
| `HashMap::insert` | hash-map/insert_existing_single, hash-map/insert_new_batch32, hash-map/insert_new_single, hash-map/insert_partition_boundary_probe |
| `HashMap::is_empty` | hash-map/is_empty |
| `HashMap::iter` | hash-map/cursor_keys_full, hash-map/cursor_values_full, hash-map/iter_full, hash-map/iter_prefix32, hash-map/try_next_full, hash-map/try_next_key_full |
| `HashMap::keys` | hash-map/keys_full, hash-map/keys_try_next_full |
| `HashMap::len` | hash-map/len |
| `HashMap::new` | hash-map/new_empty |
| `HashMap::put` | hash-map/put_existing_single, hash-map/put_new_single |
| `HashMap::remove` | hash-map/remove_hit_single, hash-map/remove_miss_single |
| `HashMap::replace` | hash-map/replace_hit_single, hash-map/replace_miss_single |
| `HashMap::storage` | hash-map/storage |
| `HashMap::swap` | hash-map/swap_existing_single, hash-map/swap_new_single |
| `HashMap::take` | hash-map/take_hit_single, hash-map/take_miss_single |
| `HashMap::try_extend` | hash-map/try_extend_mixed32 |
| `HashMap::upsert` | hash-map/upsert_existing_single, hash-map/upsert_new_single |
| `HashMap::values` | hash-map/values_full, hash-map/values_try_next_full |
| `HashMapCursor::keys` | hash-map/cursor_keys_full |
| `HashMapCursor::next` | hash-map/iter_full, hash-map/iter_prefix32 |
| `HashMapCursor::try_next` | hash-map/try_next_full |
| `HashMapCursor::try_next_key` | hash-map/try_next_key_full |
| `HashMapCursor::values` | hash-map/cursor_values_full |
| `HashMapKeys::next` | hash-map/cursor_keys_full, hash-map/keys_full |
| `HashMapKeys::try_next` | hash-map/keys_try_next_full |
| `HashMapValues::next` | hash-map/cursor_values_full, hash-map/values_full |
| `HashMapValues::try_next` | hash-map/values_try_next_full |
| `Iterator::collect` | map/collect_seek75_page32 |
| `Iterator::next` | map/iter_from_seek75_page32, map/iter_full, map/iter_prefix32, map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32, map/keys_full, map/keys_prefix32, map/keys_rev_full, map/keys_rev_prefix32, map/values_full, map/values_prefix32 |
| `Iterator::try_fold` | deque/iter_try_fold_full, map/try_fold_full, map/try_fold_prefix32 |
| `Map::all` | map/all_false_first, map/all_true_full |
| `Map::any` | map/any_first, map/any_miss_full |
| `Map::clear` | map/clear_all_bounded1024, map/clear_budget32 |
| `Map::contains_key` | map/contains_key_hit, map/contains_key_miss |
| `Map::copied` | map/copied |
| `Map::copy_into` | map/copy_into_all_bounded1024 |
| `Map::edit` | map/edit_hit_single, map/edit_miss_single |
| `Map::extend` | map/extend_existing32, map/extend_mixed32, map/extend_new32 |
| `Map::filter_map` | map/filter_map_half |
| `Map::filter_map_into` | map/filter_map_into_all_bounded1024 |
| `Map::find` | map/find_first, map/find_last, map/find_middle, map/find_miss_full |
| `Map::first` | map/first |
| `Map::fold` | map/fold |
| `Map::for_each` | map/for_each |
| `Map::from_iter` | map/from_iter |
| `Map::get` | map/get_hit_batch32, map/get_hit_single, map/get_miss_single |
| `Map::get_key_value` | map/get_key_value_hit, map/get_key_value_miss |
| `Map::insert` | map/insert_existing_single, map/insert_new_single |
| `Map::is_empty` | map/is_empty |
| `Map::iter` | map/iter_full, map/iter_prefix32, map/try_fold_full, map/try_fold_prefix32 |
| `Map::iter_from` | map/collect_seek75_page32, map/cursor_keys_seek75_page32, map/cursor_values_seek75_page32, map/iter_from_seek75_page32, map/try_next_key_seek75_page32, map/try_next_seek75_page32 |
| `Map::iter_rev` | map/iter_rev_full, map/iter_rev_prefix32 |
| `Map::iter_rev_from` | map/iter_rev_from_seek75_page32, map/reverse_cursor_keys_seek75_page32, map/reverse_cursor_values_seek75_page32, map/reverse_try_next_key_seek75_page32, map/reverse_try_next_seek75_page32 |
| `Map::keys` | map/keys_full, map/keys_prefix32 |
| `Map::keys_range` | map/keys_range_seek75_page32, map/keys_try_next_seek75_page32 |
| `Map::keys_range_rev` | map/keys_range_rev_seek75_page32, map/reverse_keys_try_next_seek75_page32 |
| `Map::keys_rev` | map/keys_rev_full, map/keys_rev_prefix32 |
| `Map::last` | map/last |
| `Map::len` | map/len |
| `Map::new` | map/new |
| `Map::pop_first` | map/pop_first |
| `Map::pop_last` | map/pop_last |
| `Map::put` | map/put_existing_single, map/put_new_single |
| `Map::range` | map/range_seek75_page32 |
| `Map::range_rev` | map/range_rev_seek75_page32 |
| `Map::read_keys` | map/read_keys_seek75_page32 |
| `Map::read_keys_rev` | map/read_keys_rev_seek75_page32 |
| `Map::read_page` | map/read_page_seek75_page32 |
| `Map::read_page_rev` | map/read_page_rev_seek75_page32 |
| `Map::remove` | map/remove_hit_single, map/remove_miss_single |
| `Map::replace` | map/replace_hit_single, map/replace_miss_single |
| `Map::retain` | map/retain_all_bounded1024, map/retain_budget32 |
| `Map::storage` | map/storage |
| `Map::swap` | map/swap_existing_single, map/swap_new_single |
| `Map::take` | map/take_hit_single, map/take_miss_single |
| `Map::take_entry` | map/take_entry_hit_single, map/take_entry_miss_single |
| `Map::try_extend` | map/try_extend_new32 |
| `Map::upsert` | map/upsert_existing_single, map/upsert_new_single |
| `Map::values` | map/values_full, map/values_prefix32 |
| `MapCursor::keys` | map/cursor_keys_seek75_page32 |
| `MapCursor::next` | map/iter_from_seek75_page32, map/iter_full, map/iter_prefix32 |
| `MapCursor::try_next` | map/try_next_seek75_page32 |
| `MapCursor::try_next_key` | map/try_next_key_seek75_page32 |
| `MapCursor::values` | map/cursor_values_seek75_page32, map/values_try_next_seek75_page32 |
| `MapKeys::next` | map/keys_full, map/keys_prefix32 |
| `MapKeys::try_next` | map/keys_try_next_seek75_page32 |
| `MapReverseCursor::keys` | map/reverse_cursor_keys_seek75_page32 |
| `MapReverseCursor::next` | map/iter_rev_from_seek75_page32, map/iter_rev_full, map/iter_rev_prefix32 |
| `MapReverseCursor::try_next` | map/reverse_try_next_seek75_page32 |
| `MapReverseCursor::try_next_key` | map/reverse_try_next_key_seek75_page32 |
| `MapReverseCursor::values` | map/reverse_cursor_values_seek75_page32, map/reverse_values_try_next_seek75_page32 |
| `MapReverseKeys::next` | map/keys_rev_full, map/keys_rev_prefix32 |
| `MapReverseKeys::try_next` | map/reverse_keys_try_next_seek75_page32 |
| `MapValues::next` | map/values_full, map/values_prefix32 |
| `MapValues::try_next` | map/reverse_values_try_next_seek75_page32, map/values_try_next_seek75_page32 |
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
| `RTree::insert` | rtree/insert-batch, rtree/insert-duplicate, rtree/insert-single |
| `RTree::is_empty` | rtree/is-empty |
| `RTree::len` | rtree/len |
| `RTree::remove` | rtree/remove-batch, rtree/remove-missing, rtree/remove-single |
| `RTree::remove_with_budget` | rtree/remove-budget-4096, rtree/remove-budget-65536, rtree/remove-missing-budget-1 |
| `RTree::search_page` | rtree/search-boundary, rtree/search-page-node-budget, rtree/search-pages-budget-1, rtree/search-pages-budget-128, rtree/search-pages-budget-8, rtree/search-pages-result-1, rtree/search-pages-result-256, rtree/search-point-hit, rtree/search-point-miss, rtree/search-window |
| `RadixIter::keys` | radix-map/cursor_keys_full |
| `RadixIter::next` | radix-map/iter_full, radix-map/iter_prefix32, radix-map/prefix_iter_group, radix-map/range_iter_seek75_page32 |
| `RadixIter::try_next` | radix-map/try_next_full |
| `RadixIter::try_next_key` | radix-map/try_next_key_full |
| `RadixIter::values` | radix-map/cursor_values_full |
| `RadixKeys::next` | radix-map/cursor_keys_full, radix-map/keys_full |
| `RadixKeys::try_next` | radix-map/keys_try_next_full |
| `RadixMap::clear` | radix-map/clear_all_bounded, radix-map/clear_step32 |
| `RadixMap::contains_key` | radix-map/contains_key_hit, radix-map/contains_key_miss |
| `RadixMap::edit` | radix-map/edit_hit_single |
| `RadixMap::first` | radix-map/first |
| `RadixMap::get` | radix-map/corpus32_binary_and_empty_keys, radix-map/get_hit_batch32, radix-map/get_hit_single, radix-map/get_miss_batch32, radix-map/get_miss_single |
| `RadixMap::insert` | radix-map/insert_existing_single, radix-map/insert_new_batch32, radix-map/insert_new_single |
| `RadixMap::is_empty` | radix-map/is_empty |
| `RadixMap::iter` | radix-map/cursor_keys_full, radix-map/cursor_values_full, radix-map/iter_full, radix-map/iter_prefix32, radix-map/try_next_full, radix-map/try_next_key_full |
| `RadixMap::keys` | radix-map/keys_full, radix-map/keys_try_next_full |
| `RadixMap::last` | radix-map/last |
| `RadixMap::len` | radix-map/len |
| `RadixMap::longest_prefix` | radix-map/corpus32_longest_prefix, radix-map/longest_prefix_hit, radix-map/longest_prefix_miss |
| `RadixMap::new` | radix-map/new_empty |
| `RadixMap::page` | radix-map/page_first32, radix-map/page_seek75_next32 |
| `RadixMap::prefix` | radix-map/corpus32_prefix_branching, radix-map/corpus32_prefix_continuation, radix-map/prefix_miss, radix-map/prefix_page32 |
| `RadixMap::prefix_iter` | radix-map/prefix_iter_group |
| `RadixMap::put` | radix-map/put_existing_single, radix-map/put_new_single |
| `RadixMap::range` | radix-map/corpus32_range, radix-map/range_seek75_page32 |
| `RadixMap::range_iter` | radix-map/range_iter_seek75_page32 |
| `RadixMap::remove` | radix-map/remove_hit_single, radix-map/remove_miss_single |
| `RadixMap::storage` | radix-map/storage |
| `RadixMap::swap` | radix-map/swap_existing_single, radix-map/swap_new_single |
| `RadixMap::take` | radix-map/take_hit_single, radix-map/take_miss_single |
| `RadixMap::values` | radix-map/values_full, radix-map/values_try_next_full |
| `RadixValues::next` | radix-map/cursor_values_full, radix-map/values_full |
| `RadixValues::try_next` | radix-map/values_try_next_full |
| `SequenceIter::next` | deque/iter_all_false, deque/iter_all_true, deque/iter_any_hit, deque/iter_any_miss, deque/iter_find_middle, deque/iter_find_miss, deque/iter_from_end, deque/iter_from_middle32, deque/iter_full, deque/iter_prefix32, deque/iter_try_fold_full |
| `SequenceIter::read_page` | deque/iter_read_page32 |
| `SequenceIter::remaining` | deque/iter_read_page32, deque/iter_remaining |
| `SequenceIter::size_hint` | deque/iter_size_hint |
| `SequenceIter::try_next` | deque/iter_try_next32 |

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
- Archived raw-file SHA-256: `15981eef6601ba85d2de0c6d31e30dcc2fb6171e1985f6760c1bfda457ac6cf3` (the stored gzip bytes); generator SHA-256: `ec15e21db73668b52a57f87ae168e629854009901a250d8892f8797aef0c172f`.
- Exact source/tool manifest, build provenance and artifacts: [provenance.json](provenance.json); generator: [report-api.py](report-api.py); JSON/gzip reader: [json_io.py](json_io.py). The raw JSON retains the complete source manifest. Its hashes identify the measured revision, even if the working tree later changes.

| Wasm artifact | Bytes | SHA-256 |
|---|---:|---|
| [blob-retained](artifacts/blob-retained.wasm) | 982,345 | `0416bfb45242e64364c4c561e0890820520c4edcff20867d9a192871d44a329d` |
| [blob-stable](artifacts/blob-stable.wasm) | 982,369 | `e417e6b73dc0fb777e68d96ed01b901c7cdcd018040290058073b85bc42b8f7d` |
| [bloom-filter-retained](artifacts/bloom-filter-retained.wasm) | 1,027,280 | `dc026e5858742f3019b860481719dff09727a80d129fc8bd110f16fc00b76b7f` |
| [bloom-filter-stable](artifacts/bloom-filter-stable.wasm) | 1,027,333 | `ac290d170ee94992d09f6972c4c776f229a815e23d4c20feb6739441f5fde163` |
| [deque-retained](artifacts/deque-retained.wasm) | 1,028,550 | `98506c27bab4aa867c76683ca3939868a34a740af23d9ff250702eb47cc11aaa` |
| [deque-stable](artifacts/deque-stable.wasm) | 1,028,595 | `1b1f5df1288ca95ba95520ae6d86103b532cc48e5ca46c14ee7a104442050a26` |
| [hash-map-retained](artifacts/hash-map-retained.wasm) | 1,084,446 | `ea4a258c8dd4cf1ec064bd2739eadd4c3f8e8fa9f48192e238004775320ea739` |
| [hash-map-stable](artifacts/hash-map-stable.wasm) | 1,084,499 | `c0ed1b24fa7bbd25dc3968ba2f2818f08e762a34e429dde458ac3fa8eb788359` |
| [map-retained](artifacts/map-retained.wasm) | 1,246,359 | `b001e3884ee34a86acc70ea35934ca613353ad8b8c805460d3ff642471c9a899` |
| [map-stable](artifacts/map-stable.wasm) | 1,245,367 | `17e2a9a867d6fcc89e00af9c63515dc478f4166df7e21e8a6ef03dca955a85bc` |
| [node-store-retained](artifacts/node-store-retained.wasm) | 1,084,474 | `6d6bcff203efb8782784b66e8237917f56f43cb27adcde8ea32f06ee2f26925d` |
| [node-store-stable](artifacts/node-store-stable.wasm) | 1,084,529 | `0b24981c55d59557aef8e101e28641c498d859ec87ccdf61ed2fa922f7cf2fdc` |
| [radix-map-retained](artifacts/radix-map-retained.wasm) | 1,081,238 | `7c9d6697ef17ae6efdb875c11a465dbe961c78ee4f5ca561eb960bf0b3d01dc0` |
| [radix-map-stable](artifacts/radix-map-stable.wasm) | 1,081,291 | `7ae7c07f7635cd738495f6173e6d6cfa9b62e2fb14805962db2ad4bc680101fd` |
| [rtree-retained](artifacts/rtree-retained.wasm) | 1,008,032 | `0f63b4c1be291ea53dd491a0e9640673b14d7031fa223db4394332bba3ec33d0` |
| [rtree-stable](artifacts/rtree-stable.wasm) | 1,008,056 | `dac29f048ae5ddba5188bfc9b66bd0207c9d81eb66584a841459776b418d4d34` |
