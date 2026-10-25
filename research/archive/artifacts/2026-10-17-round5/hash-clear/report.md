# Hash structural clear: standalone exploratory screen

This shortlisted candidate reduces bounded HashMap/HashSet clear costs. Against the accepted `041451` control, **16 cases improve, 320 are unchanged and 12 regress**, in both body and inner instructions. At 100,000 entries, full HashMap clearing improves **37.73% retained / 41.41% stable** in body instructions. All observed committed memory metrics are unchanged. Selection is provisional pending the measured final combination.

The change drains the existing cursor-order prefix structurally, releasing entry payloads/references and empty directory nodes without decoding keys or restarting a keyed removal from the root for every entry. It preserves the collection identity and bounded clear API. Coverage is the complete HashMap and HashSet catalogs at sizes 100 and 100,000, both placements: **8 cohorts / 348 cases**. One candidate trial is compared with the median of three control trials; candidate repeatability remains unestablished/null.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 16 | 320 | 12 |
| Inner | 16 | 320 | 12 |

Absolute instructions follow. Full clear processes all entries across **98 separate bounded updates** at 100,000 entries, or one update at 100 entries. `clear_step32` removes exactly 32 entries in one update. These totals are not a single time-sliced update. Negative changes are improvements.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| hash-map | retained | 100 | `clear_all_bounded` | 1 | 2,843,291 → 701,736 (-75.3196%) | 2,757,191 → 615,636 (-77.6716%) |
| hash-map | stable | 100 | `clear_all_bounded` | 1 | 3,276,051 → 852,834 (-73.9676%) | 3,189,481 → 766,398 (-75.9711%) |
| hash-map | retained | 100,000 | `clear_all_bounded` | 98 | 10,907,924,178 → 6,792,595,617 (-37.7279%) | 10,899,482,278 → 6,784,157,817 (-37.7571%) |
| hash-map | stable | 100,000 | `clear_all_bounded` | 98 | 11,599,232,340 → 6,795,638,421 (-41.4130%) | 11,590,767,479 → 6,787,177,792 (-41.4432%) |
| hash-set | retained | 100 | `clear_all_bounded` | 1 | 2,809,353 → 689,386 (-75.4610%) | 2,723,253 → 603,286 (-77.8469%) |
| hash-set | stable | 100 | `clear_all_bounded` | 1 | 3,242,124 → 840,495 (-74.0758%) | 3,155,554 → 754,059 (-76.1038%) |
| hash-set | retained | 100,000 | `clear_all_bounded` | 98 | 10,874,818,078 → 6,780,200,517 (-37.6523%) | 10,866,376,178 → 6,771,762,717 (-37.6815%) |
| hash-set | stable | 100,000 | `clear_all_bounded` | 98 | 11,566,127,318 → 6,783,244,399 (-41.3525%) | 11,557,662,457 → 6,774,783,770 (-41.3828%) |
| hash-map | retained | 100,000 | `clear_step32` | 1 | 6,783,694 → 5,404,750 (-20.3273%) | 6,697,594 → 5,318,650 (-20.5886%) |
| hash-map | stable | 100,000 | `clear_step32` | 1 | 7,271,435 → 5,717,323 (-21.3728%) | 7,185,102 → 5,630,990 (-21.6296%) |
| hash-set | retained | 100,000 | `clear_step32` | 1 | 6,773,122 → 5,400,832 (-20.2608%) | 6,687,022 → 5,314,732 (-20.5217%) |
| hash-set | stable | 100,000 | `clear_step32` | 1 | 7,260,874 → 5,713,416 (-21.3123%) | 7,174,541 → 5,627,083 (-21.5687%) |
| hash-set | retained | 100 | `remove_hit_single` | 1 | 191,034 → 191,174 (+0.0733%) | 105,260 → 105,400 (+0.1330%) |
| hash-set | retained | 100 | `take_hit_single` | 1 | 194,029 → 194,170 (+0.0727%) | 108,255 → 108,396 (+0.1302%) |
| hash-map | retained | 100,000 | `get_hit_single` | 1 | 421,353 → 421,353 (+0.0000%) | 336,079 → 336,079 (+0.0000%) |
| hash-map | stable | 100,000 | `get_hit_single` | 1 | 186,388 → 186,388 (+0.0000%) | 100,892 → 100,892 (+0.0000%) |

All improvements are clear operations. All 12 residuals are HashSet `remove_hit_single`, `remove_miss_single` or `take_hit_single`: respectively +140, +11 and +141 instructions in each interval, in both sizes and placements. The worst percentage is retained 100-entry removal, **+0.0733% body / +0.1330% inner**. Population, insertion, ordinary lookup and scan cases are unchanged in both intervals. [All 12 residuals](comparison/regressions.csv) and [all 348 instruction rows](comparison/instructions.csv) retain every absolute count and operation.

A separate native diagnostic uses a 4,096-entry HashMap and the **same diagnostic source** on baseline and candidate. Counters reset after population and order capture; they include one Store write scope and its finalization, and are captured before survivor verification. Read/write counts below sum successful requests to both retained and stable backing objects; they are software memory-interface requests/bytes, not IC calls, instructions, physical page accesses, traffic on a particular IC syscall, or latency. The final survivor check verifies the exact prior cursor suffix.

| Placement | Clear budget | Key hash/decode/equality control → candidate | Read requests control → candidate | Read bytes control → candidate | Write requests control → candidate | Write bytes control → candidate |
|---|---:|---|---:|---:|---:|---:|
| retained | 1 | 1/2/1 → 0/0/0 | 19 → 14 | 2,971 → 1,747 | 9 → 9 | 504 → 504 |
| retained | 32 | 32/64/32 → 0/0/0 | 466 → 209 | 85,805 → 8,613 | 316 → 221 | 17,136 → 2,848 |
| retained | 1,024 | 1,024/2,048/1,024 → 0/0/0 | 17,554 → 7,294 | 3,657,460 → 389,204 | 8,705 → 4,944 | 649,375 → 52,671 |
| stable | 1 | 1/2/1 → 0/0/0 | 18 → 13 | 2,971 → 1,747 | 9 → 9 | 504 → 504 |
| stable | 32 | 32/64/32 → 0/0/0 | 465 → 208 | 85,805 → 8,613 | 316 → 221 | 17,136 → 2,848 |
| stable | 1,024 | 1,024/2,048/1,024 → 0/0/0 | 17,553 → 7,293 | 3,657,460 → 389,204 | 8,705 → 4,944 | 649,375 → 52,671 |

All six native runs report zero backing growth. These measurements demonstrate removed key-level work and fewer backing requests in this native fixture; they do not apportion the IC instruction savings or establish peak/dirty-page behavior. [Baseline diagnostic receipt](../hash-clear-diagnostic/baseline-execution.json), [baseline log](../hash-clear-diagnostic/baseline.log), [candidate native receipt](native-execution.json), [candidate log](native.log), and [identical diagnostic source](../../../experiments/2026-10-17-round5/hash-clear/diagnostic/hash_clear_diagnostic.rs) preserve the scope and exact counters.

All **20,880 operation-memory rows** and **160 population-memory rows** are unchanged, with no unavailable, added or removed metrics. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters. Overlapping allocation views must not be summed; before/after and maximum-observed message-boundary snapshots do not measure allocation traffic, transient peaks or dirty pages.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual queries. Standalone gains are not additive with other candidates.

This report uses the already-published comparison; no benchmark or comparison was rerun to generate it. The strict receipt binds unchanged runner/protocol/fixture/catalog/runtime inputs to **415 archived source inputs**, four actual Wasms, compiler closure, eight shards and cleanup evidence. The source guard closed before restoration. Native validation records **52 passing executions**, including six structural-clear correctness tests. The independent numerical/provenance screen audit passed; final-combination qualification remains separate.

Evidence: [candidate patch](candidate.patch), [candidate identity](candidate.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-044543/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-041451/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round5-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `8003f39865cafd2ae2f45aeee2846f538bee6fc6f199a70e5b74e3dcec5a260f` |
| [api.json.gz](../../../../bench/results/2026-10-17-041451/merged/api.json.gz) | `f8f708c6f8cffeb11e4f711f2158a68cc119b31a8c576c08aa2b670728e6abc1` |
| [api.json.gz](../../../../bench/results/2026-10-17-044543/merged/api.json.gz) | `1fc2dee837057ef4f4fa6e7571959fe5643482ab63b12b2a5388c18a5f510ecb` |
| [candidate.json](candidate.json) | `1cc2efc14e3f6ec995f3be58cbe96d596d5a0160287a2ce12baec9cb34c984cc` |
| [summary.json](comparison/summary.json) | `4d387a2054a03c9e622628559a8bba0eade8eb2fc5ca527823bc5b67bbc05b0f` |
| [instructions.csv](comparison/instructions.csv) | `b98f244c2f6795fa8cbaa1c9264c4c7da17bd9d170c3afa5d20c14b6b440f722` |
| [regressions.csv](comparison/regressions.csv) | `57ab367260d82f0c882aaf0d278caabc4140b709b5c1b3889933349b99a9c122` |
| [population-memory.csv](comparison/population-memory.csv) | `796fe8dc1763d5a4e7fe2ccd3e922280df03d746c8783299d1aeb28654c9fbbc` |
| [operation-memory.csv](comparison/operation-memory.csv) | `8944c44f0127edc24da6348ae7d5d23fd7e49228120e104e198e3b1c03630d42` |
| [native.log](native.log) | `af5be6d5de5cbd8752e1aebc3244f820e8036a0f460971b63b99d47e0c2962b7` |
| [baseline.log](../hash-clear-diagnostic/baseline.log) | `f42aa7e83cb6cfe8893807bd808824768f990a1bd40b36a4c4a9deb1ca16fbee` |
| [hash_clear_diagnostic.rs](../../../experiments/2026-10-17-round5/hash-clear/diagnostic/hash_clear_diagnostic.rs) | `0b59817da49e2489abb3015935668df0e01db543505a0ae2de1a55cab2b2c99e` |
