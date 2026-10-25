# Scratch high-water reuse: standalone exploratory screen

This candidate, selected for combined qualification, improves **408 cases**, leaves **147 unchanged** and regresses **2,385**, in both body and inner instructions, against the accepted `045958` control. All gains occur in stable placement, especially batched reads and some Set operations/clears; retained placement has 1,323 regressions and 147 unchanged cases. The largest relative regression is retained AppendLog full folding: **+100,001 instructions / +0.19801% body / +0.19834% inner**. Final acceptance still requires the combined measured result and qualification; this screen alone does not establish repeatability.

The [source patch](source.patch) changes generic copying-backend `Memory::with_bytes`: scratch grows only when needed, retains its initialized high-water length, and reads/lends exactly the requested prefix. It avoids shrinking and then reinitializing reused workspace. This is a transient copying-workspace change; the persisted format is unchanged. The measured retained instruction increases are reported below without attributing them to a compiler mechanism; Wasm code-generation analysis is separate.

Coverage is the complete 13-family catalog at **100 / 10,000 / 100,000**, both placements: **78 cohorts / 2,940 cases / one candidate trial**, each compared with the median of three control trials. The runner, timed fixtures, protocol, catalogs and PocketIC inputs are matched. Candidate repetition fields remain unavailable/null.

| Placement | Body improved / unchanged / regressed | Inner improved / unchanged / regressed |
|---|---:|---:|
| Retained | 0 / 147 / 1,323 | 0 / 147 / 1,323 |
| Stable | 408 / 0 / 1,062 | 408 / 0 / 1,062 |

Absolute instructions follow. A get32 batch processes 32 keys in one update. Full 100,000-entry clears and bounded difference totals span **98 separate updates**; the bounded union below processes 200,000 keys over **196 updates**. These are not single time-sliced updates. Negative changes are improvements; collection fixtures have different traces and are not directly ranked against each other.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| radix-map | stable | 100 | `get_hit_batch32` | 1 | 402,521 → 334,637 (-16.8647%) | 317,281 → 249,397 (-21.3955%) |
| map | stable | 100 | `get_hit_batch32` | 1 | 667,307 → 558,004 (-16.3797%) | 581,694 → 472,391 (-18.7905%) |
| node-store | stable | 100 | `get-batch` | 1 | 664,885 → 555,582 (-16.4394%) | 579,282 → 469,979 (-18.8687%) |
| radix-map | stable | 100,000 | `get_hit_batch32` | 1 | 614,714 → 542,396 (-11.7645%) | 529,592 → 457,274 (-13.6554%) |
| map | stable | 100,000 | `get_hit_batch32` | 1 | 1,624,236 → 1,514,933 (-6.7295%) | 1,538,746 → 1,429,443 (-7.1034%) |
| node-store | stable | 100,000 | `get-batch` | 1 | 889,548 → 780,245 (-12.2875%) | 803,822 → 694,519 (-13.5979%) |
| hash-map | stable | 100,000 | `get_hit_batch32` | 1 | 907,697 → 892,634 (-1.6595%) | 822,222 → 807,159 (-1.8320%) |
| set | stable | 100,000 | `get-hit-32` | 1 | 1,038,527 → 950,304 (-8.4950%) | 953,048 → 864,825 (-9.2569%) |
| set | stable | 100,000 | `difference-into-half-overlap-bounded` | 98 | 4,835,330,474 → 4,407,958,678 (-8.8385%) | 4,826,891,400 → 4,399,519,604 (-8.8540%) |
| set | stable | 100,000 | `union-half-overlap-bounded` | 196 | 11,711,792,041 → 11,141,641,565 (-4.8682%) | 11,694,913,893 → 11,124,763,417 (-4.8752%) |
| map | stable | 100,000 | `clear_all_bounded1024` | 98 | 2,951,750,741 → 2,902,119,641 (-1.6814%) | 2,943,311,667 → 2,893,680,567 (-1.6862%) |
| set | stable | 100,000 | `clear-full-bounded` | 98 | 2,230,499,902 → 2,181,335,546 (-2.2042%) | 2,222,060,828 → 2,172,896,472 (-2.2126%) |
| radix-map | stable | 100,000 | `clear_all_bounded` | 98 | 17,721,486,407 → 17,132,570,481 (-3.3232%) | 17,713,046,255 → 17,124,130,329 (-3.3248%) |
| map | stable | 100,000 | `get_hit_single` | 1 | 205,018 → 205,021 (+0.0015%) | 119,405 → 119,408 (+0.0025%) |
| map | stable | 100,000 | `put_new_single` | 1 | 624,912 → 624,915 (+0.0005%) | 538,799 → 538,802 (+0.0006%) |
| hash-map | stable | 100,000 | `get_hit_single` | 1 | 186,388 → 186,391 (+0.0016%) | 100,892 → 100,895 (+0.0030%) |
| hash-map | stable | 100,000 | `put_new_single` | 1 | 767,309 → 767,312 (+0.0004%) | 681,199 → 681,202 (+0.0004%) |
| node-store | stable | 100,000 | `insert-single` | 1 | 947,919 → 945,076 (-0.2999%) | 861,126 → 858,283 (-0.3301%) |
| node-store | stable | 10,000 | `get-batch` | 1 | 1,443,818 → 1,334,515 (-7.5704%) | 1,358,198 → 1,248,895 (-8.0476%) |
| node-store | stable | 10,000 | `insert-batch` | 1 | 2,999,283 → 2,911,060 (-2.9415%) | 2,912,842 → 2,824,619 (-3.0288%) |
| node-store | stable | 10,000 | `scan-after-removed` | 1 | 514,752 → 513,111 (-0.3188%) | 429,267 → 427,626 (-0.3823%) |
| node-store | stable | 10,000 | `scan-prefix` | 1 | 342,980 → 342,161 (-0.2388%) | 257,365 → 256,546 (-0.3182%) |
| map | retained | 100,000 | `get_hit_single` | 1 | 431,719 → 431,724 (+0.0012%) | 346,445 → 346,450 (+0.0014%) |
| append-log | retained | 100,000 | `len` | 1 | 95,351 → 95,352 (+0.0010%) | 10,461 → 10,462 (+0.0096%) |
| append-log | retained | 100,000 | `get_hit_batch32` | 1 | 1,398,733 → 1,398,766 (+0.0024%) | 1,313,843 → 1,313,876 (+0.0025%) |
| append-log | retained | 100,000 | `iter_try_fold_full` | 1 | 50,503,082 → 50,603,083 (+0.1980%) | 50,418,192 → 50,518,193 (+0.1983%) |
| radix-map | retained | 100,000 | `clear_all_bounded` | 98 | 15,807,158,317 → 15,808,087,971 (+0.0059%) | 15,798,752,465 → 15,799,682,119 (+0.0059%) |

The strongest relative gain is the 100-entry stable Radix get32 case, **−67,884 instructions / −16.8647% body / −21.3955% inner**. At 100,000 entries, stable Map single get/put and HashMap single get/put each add **three instructions**, so the batch gains do not establish faster single access. The 10,000-entry NodeStore controls are explicit above: get32 and insert32 improve, while the two previously costly scan controls improve modestly. Stable NodeStore single get at both 10,000 and 100,000 adds three instructions in each interval.

Retained increments include AppendLog `len` **+1**, get32 **+33**, and the 100,000-entry full fold **+100,001**, in both intervals. Those are observed instruction patterns, not proof of a particular compiler cause or a universal per-operation charge. Retained Radix full clearing has the largest absolute residual, **+929,654 instructions** in both intervals, despite its small percentage. [All 2,385 body-or-inner residuals](comparison/regressions.csv) and [all 2,940 instruction rows](comparison/instructions.csv) preserve absolute counts, operation sizes and calls. No residuals are omitted from the linked table.

All **177,696 available operation-memory rows** and **1,584 available population-memory rows** are unchanged. Another 324 operation rows and six population rows preserve unavailable BloomFilter cardinality rather than substituting zero. No metric was added or removed. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters; their overlapping allocation views must not be summed. Committed before/after and maximum-observed message-boundary snapshots do not establish scratch allocation traffic, intramessage peak memory or dirty-page counts.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification and neither is a complete billed IC call. Read workloads run inside updates with immutable Store access, not actual queries. RTree paged loops run within one update with an in-memory cursor, not decoded client pagination across messages. These standalone gains cannot be added to other candidates' gains.

This report uses the already-published comparison; it reruns neither measurements nor comparison. The strict receipt binds **416 archived source inputs**, 26 actual Wasms, compiler closure, 78 shard receipts and cleanup. The source guard closed before restoration. [Native validation](native.log) records **114 passing executions** across Store unit tests and six integration targets, including four scratch-window tests. Native correctness and this one-trial IC screen do not replace final-combination qualification.

Evidence: [candidate identity](candidate.json), [completed receipt](completed.json), [tests patch](tests.patch), [raw candidate](../../../../bench/results/2026-10-17-052712/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-045958/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round6-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `7058daefe3730893e638d62afee9e21b19a3f0ae3604f5a4f8a33cd7e33a4fa9` |
| [api.json.gz](../../../../bench/results/2026-10-17-045958/merged/api.json.gz) | `36c5737601b58cb4a3c3b773723c9018d09c69ef7205d0a5d95581f77ee4568e` |
| [api.json.gz](../../../../bench/results/2026-10-17-052712/merged/api.json.gz) | `4d558dda35437a42daf46fd2ad248748b180765a91d33aa2988c8b39f5fd2c7b` |
| [candidate.json](candidate.json) | `f7ddec4c1f19c092c525a3c059295d0598fb32dc748d6947cff5a2fa0bf6c643` |
| [completed.json](completed.json) | `77f3e78373bf70bdad7d8d92066885165d8b089cdbb0a18b95c18c9b513217d7` |
| [summary.json](comparison/summary.json) | `5986780aad177f84b9de2b38914247f4a2ab13b6948bd7c406d8d833d09f6ef4` |
| [instructions.csv](comparison/instructions.csv) | `42d1623cb71e41aa83e727db124dfbe1fa74d6ba0863a4bac5ece0bf1bac662d` |
| [regressions.csv](comparison/regressions.csv) | `4ffd6c3626bca709eaf505e725a2959c74808a9c585fcda54f148cc1186a62c5` |
| [population-memory.csv](comparison/population-memory.csv) | `b2e76a1320091b486b4a456bf9719496309045d5c1d904e644180bdd7338fb7a` |
| [operation-memory.csv](comparison/operation-memory.csv) | `d0800c1a4f3953973361725b504c52d844a57fcf04885a5a7541f5cd97a62b33` |
| [native.log](native.log) | `9d6313cc4dd7e158d2f36f217b02eac65d488da08a69e6aeff8e6268a598405a` |
