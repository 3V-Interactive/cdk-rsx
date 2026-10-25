# Radix pooled values: standalone exploratory screen

The pooled-value candidate materially improves full value scans, insertion and clearing in this scalar workload. Against the frozen 022339 control, **284 cases improve, 18 are unchanged, and four regress** in both measured instruction intervals. All four residuals are retained 100-entry replacement/edit cases. The candidate is provisionally shortlisted; combined and lifecycle qualification remain separate.

Coverage is RadixMap, retained and stable, at sizes **100, 10,000 and 100,000**: six complete cohorts and 306 cases. Each candidate case has **one trial**, compared with the median of three control trials. Candidate repeatability is unestablished and repetition fields remain null. This ordinary benchmark stores scalar `u64` values; it does **not** establish performance for variable-width encoded values at 2,048/2,049-byte boundaries.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 284 | 18 | 4 |
| Inner | 284 | 18 | 4 |

Representative absolute measurements include **all four residuals**. Values total the named workload, including all bounded calls where shown; negative changes are improvements. Scalar lookup gains are small: `contains_key_hit` saves 53 body instructions at 100,000 entries, and `get_hit_single` improves by less than 1% in either placement. Full value scans show a different result.

| Placement | Size | Operation | Calls | Body control → candidate | Body change | Inner control → candidate | Inner change |
|---|---:|---|---:|---:|---:|---:|---:|
| retained | 100,000 | `contains_key_hit` | 1 | 340,410 → 340,357 | -53 (-0.016%) | 254,967 → 254,914 | -53 (-0.021%) |
| stable | 100,000 | `contains_key_hit` | 1 | 191,142 → 191,089 | -53 (-0.028%) | 105,366 → 105,313 | -53 (-0.050%) |
| retained | 100,000 | `get_hit_single` | 1 | 343,249 → 340,844 | -2,405 (-0.701%) | 257,422 → 255,401 | -2,021 (-0.785%) |
| stable | 100,000 | `get_hit_single` | 1 | 273,696 → 271,457 | -2,239 (-0.818%) | 187,530 → 185,664 | -1,866 (-0.995%) |
| retained | 100,000 | `iter_full` | 1 | 946,239,817 → 337,289,459 | -608,950,358 (-64.355%) | 946,147,385 → 337,204,016 | -608,943,369 (-64.360%) |
| stable | 100,000 | `iter_full` | 1 | 978,656,944 → 385,161,658 | -593,495,286 (-60.644%) | 978,564,056 → 385,075,865 | -593,488,191 (-60.649%) |
| retained | 100,000 | `keys_full` | 1 | 311,494,504 → 286,589,776 | -24,904,728 (-7.995%) | 311,409,061 → 286,504,333 | -24,904,728 (-7.997%) |
| stable | 100,000 | `keys_full` | 1 | 329,222,273 → 304,317,545 | -24,904,728 (-7.565%) | 329,136,480 → 304,231,752 | -24,904,728 (-7.567%) |
| retained | 100,000 | `values_full` | 1 | 939,640,139 → 335,489,777 | -604,150,362 (-64.296%) | 939,547,707 → 335,404,334 | -604,143,373 (-64.302%) |
| stable | 100,000 | `values_full` | 1 | 972,057,266 → 383,361,976 | -588,695,290 (-60.562%) | 971,964,378 → 383,276,183 | -588,688,195 (-60.567%) |
| retained | 100,000 | `insert_new_single` | 1 | 1,160,918 → 755,488 | -405,430 (-34.923%) | 1,075,528 → 670,098 | -405,430 (-37.696%) |
| stable | 100,000 | `insert_new_single` | 1 | 1,088,846 → 845,721 | -243,125 (-22.329%) | 1,003,106 → 759,981 | -243,125 (-24.237%) |
| retained | 100,000 | `clear_all_bounded` | 98 | 23,168,183,983 → 17,944,733,622 | -5,223,450,361 (-22.546%) | 23,159,778,142 → 17,936,365,402 | -5,223,412,740 (-22.554%) |
| stable | 100,000 | `clear_all_bounded` | 98 | 24,899,206,059 → 19,818,704,620 | -5,080,501,439 (-20.404%) | 24,890,766,985 → 19,810,302,100 | -5,080,464,885 (-20.411%) |
| retained | 100 | `edit_hit_single` | 1 | 380,711 → 382,544 | +1,833 (+0.481%) | 294,937 → 297,154 | +2,217 (+0.752%) |
| retained | 100 | `insert_existing_single` | 1 | 378,087 → 380,010 | +1,923 (+0.509%) | 292,313 → 294,620 | +2,307 (+0.789%) |
| retained | 100 | `put_existing_single` | 1 | 377,374 → 379,297 | +1,923 (+0.510%) | 291,600 → 293,907 | +2,307 (+0.791%) |
| retained | 100 | `swap_existing_single` | 1 | 380,698 → 382,531 | +1,833 (+0.481%) | 294,924 → 297,141 | +2,217 (+0.752%) |

The worst relative residual is retained `put_existing_single` at size 100: +0.5096% body and +0.7912% inner. [All four residual rows](comparison/regressions.csv) and [all 306 instruction rows](comparison/instructions.csv) preserve exact absolute values, units and operation counts. At 100,000 entries, population body instructions fall from 13,417,064,300 to 11,490,119,941 retained and from 14,201,636,412 to 12,277,000,128 stable.

After populating 100,000 entries, allocated bytes decrease by 18,993,152 and total IC capacity by 19,136,512 bytes in each placement. Pool/private counters increase because small values move into pooled slots; those counters are not total additional memory. Exact bytes follow:

| Placement | Allocated bytes control → candidate | Pool-reserved bytes control → candidate | Private slot bytes control → candidate | Wasm capacity control → candidate | Stable capacity control → candidate | Total IC capacity control → candidate |
|---|---:|---:|---:|---:|---:|---:|
| retained | 33,853,952 → 14,860,800 | 8,232,960 → 14,839,808 | 7,230,120 → 13,630,120 | 51,970,048 → 32,833,536 | 65,536 → 65,536 | 52,035,584 → 32,899,072 |
| stable | 33,853,952 → 14,860,800 | 8,232,960 → 14,839,808 | 7,230,120 → 13,630,120 | 18,153,472 → 18,153,472 | 35,192,832 → 16,056,320 | 53,346,304 → 34,209,792 |

[All 120 population metrics](comparison/population-memory.csv) contain 36 decreases, 18 increases and 66 unchanged values. [All 18,360 operation-memory rows](comparison/operation-memory.csv) contain 5,460 decreases, 2,718 increases and 10,182 unchanged values; no metric is missing, added or removed. [Every changed memory row](comparison/memory-changes.csv) remains available.

Store allocation figures overlap IC Wasm/stable capacities and must not be added to them. Total IC capacity here sums only the distinct Wasm and stable capacities. Memory records committed before/after and maximum observed message-boundary snapshots, not allocation traffic, an intra-call peak, or dirty-page work. Body includes scoped access entry/exit; inner excludes them. Both exclude Candid/host-oracle work and are not the complete billed IC call. Read workloads run inside updates with immutable Store access, not actual query execution.

The matched validator checked the frozen runner, protocol, timed fixture, catalog, PocketIC and source/build/archive receipts, complete selected catalogs, actual Wasms and worker cleanup. Production source may now contain another candidate; this report uses the archived build and measurements.

Evidence: [candidate identity](candidate.json), [source patch](candidate.patch), [40 native passing executions](native.log), [run](run.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-030155/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-022339/merged/api.json.gz), [matched validation receipt](comparison/summary.json), [independent review](../../../2026-10-17-round3-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `80d2de8e809043d1f5960d4051063d35227a9925d8a4eb7b951661b70d9ea914` |
| [api.json.gz](../../../../bench/results/2026-10-17-022339/merged/api.json.gz) | `5af6edcd490df6e8cfcde890573e8324f98213689f72e5ebfddf1997279fd9d1` |
| [api.json.gz](../../../../bench/results/2026-10-17-030155/merged/api.json.gz) | `342c9c9783cd0c5ab3c9b0f54add776e91ede0c808f6dcf21ee5ec1627c05db2` |
| [candidate.json](candidate.json) | `573a27cd413ddf0a756f50fb03da9b7bf6624ae127533feaf9067dea16f8af7c` |
| [summary.json](comparison/summary.json) | `c2438f72e0bd60432800ba8a0242c5d0e80c93e029f63f13ac2298c5d304d415` |
| [instructions.csv](comparison/instructions.csv) | `353d0c92948a6b3ef969074c573df6723dc74671c598845f7d9dd46781b90111` |
| [regressions.csv](comparison/regressions.csv) | `b6b84d29f7e3e78a4d6dd7ce2ed1341ae7675c9313b2a4aedc661523fdc25a4f` |
| [population-memory.csv](comparison/population-memory.csv) | `825a051e6618c5c439e5fbe826103545190dc4c900334ccfda38bf40d3bf2590` |
| [operation-memory.csv](comparison/operation-memory.csv) | `024afabbd289985f06148fc9fc0bfa8d41ee944ebf146c462708eb9f7ae16589` |
