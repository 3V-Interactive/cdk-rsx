# Round 7 combined performance: 114639 versus 055802

**Accepted and qualified combination.** This measures Hash32 object storage, sequence cursor windows, caller-owned RTree working nodes, Radix object storage and compact immutable Read admission together against accepted `cf3cede` / `055802`. It does not add standalone gains. All **2,940 cases / 8,820 samples** cover 13 families, sizes 100/10,000/100,000 and both placements; body, inner, full steps and recorded memory repeat exactly across three trials.

Body: **2,011 improvements / 793 ties / 136 regressions**. Inner: **1,993 / 793 / 154**. [Every 154 body-or-inner residual](../../artifacts/2026-10-17-round7/combined/comparison/regressions.csv), including **18 inner-only losses**, and [all instruction rows](../../artifacts/2026-10-17-round7/combined/comparison/instructions.csv) remain available.

At 100k entries, cells show **control body/inner → combined body/inner instructions**. Every row is one update except full clear, which totals 98 separate bounded updates. Batch rows contain 32 operations.

| Hash workload | Retained | Stable |
|---|---:|---:|
| Map: single hit | 421,018/335,744 → 257,781/173,323 | 186,180/100,684 → 183,985/99,425 |
| Map: single miss | 340,209/254,935 → 258,394/173,936 | 185,228/99,732 → 184,598/100,038 |
| Map: single new put | 682,510/596,748 → 438,326/352,564 | 766,826/680,728 → 443,492/357,384 |
| Map: single existing put | 591,994/506,232 → 436,140/350,378 | 437,429/351,331 → 442,382/356,274 |
| Map: get 32 hits | 6,648,328/6,563,199 → 2,304,680/2,219,950 | 892,485/807,010 → 899,572/814,620 |
| Map: insert 32 new | 7,559,651/7,473,677 → 6,086,659/6,001,042 | 6,732,050/6,645,698 → 6,337,951/6,251,992 |
| Map: full iteration | 395,776,050/395,690,776 → 126,971,106/126,886,648 | 454,763,765/454,678,155 → 133,748,332/133,663,772 |
| Map: full clear | 6,611,587,802/6,603,151,178 → 586,872,431/578,467,766 | 6,589,490,110/6,581,030,536 → 597,362,057/588,923,504 |
| Set: single new insert | 682,643/596,881 → 438,556/352,794 | 766,745/680,761 → 443,733/357,625 |
| Set: contains 32 hits | 6,640,516/6,555,387 → 2,302,096/2,217,366 | 884,417/798,942 → 896,988/812,036 |
| Set: full clear | 6,599,192,702/6,590,756,078 → 586,877,527/578,472,862 | 6,577,096,088/6,568,636,514 → 597,368,231/588,929,678 |

These are HashMap/HashSet rows, not ordered BTree Map/Set. The immutable historical `insert_partition_boundary_probe` (`hash_split_probe`) targets a 16-entry leaf that becomes 17 entries in selected Hash32 at 100k: **no split occurs**. It must not be interpreted as current split performance. The [ordinary full report](bench-2026-10-17-114639.md) carries the same editorial clarification; archived requests and reports remain intact.

| Other 100k workloads | Retained | Stable |
|---|---:|---:|
| Deque: full iteration | 51,802,257/51,717,367 → 21,886,749/21,802,410 | 61,828,151/61,742,925 → 21,337,579/21,252,904 |
| Deque: prefix 32 | 112,170/27,280 → 102,837/18,498 | 196,272/111,046 → 183,491/98,816 |
| AppendLog: full iteration | 51,702,158/51,617,268 → 21,886,666/21,802,327 | 61,728,052/61,642,826 → 21,337,496/21,252,821 |
| AppendLog: prefix 32 | 112,039/27,149 → 102,754/18,415 | 196,141/110,915 → 183,408/98,733 |
| HistoryRing: full iteration | 51,702,121/51,617,231 → 21,886,629/21,802,290 | 61,728,015/61,642,789 → 21,337,459/21,252,784 |
| HistoryRing: prefix 32 | 112,002/27,112 → 102,717/18,378 | 196,104/110,878 → 183,371/98,696 |
| RTree: point hit | 2,148,610/2,063,336 → 2,087,908/2,003,178 | 1,537,120/1,451,479 → 1,475,924/1,391,092 |
| RTree: window | 980,475/895,346 → 947,730/863,011 | 597,011/511,536 → 565,246/480,171 |
| RTree: full scan, pages256 | 119,730,893/119,645,619 → 76,897,422/76,812,692 | 139,458,432/139,372,791 → 96,686,354/96,601,522 |
| RTree: remove 32 | 22,433,342/22,347,597 → 22,592,174/22,506,429 | 19,875,199/19,789,108 → 20,101,098/20,015,007 |
| Ordered Map: single hit | 421,745/336,471 → 419,399/334,917 | 115,179/29,566 → 112,618/28,034 |
| RadixMap: single hit | 338,625/253,735 → 336,830/252,491 | 107,733/22,493 → 105,712/21,271 |
| NodeStore: single hit | 422,344/336,857 → 420,066/335,351 | 115,956/30,112 → 113,710/28,619 |

The [separate sequence companion](../../artifacts/2026-10-17-round7/sequences-prefix/summary.json) compares frozen **standalone** sequence Wasms, not this combined source: all 18 one-item cases cost 1,015–1,716 more body/inner instructions (+0.57–1.51% body, +0.87–12.59% inner); all six cross-chunk 32-item cases improve. The logical sequence byte window is bounded at 2,304 bytes; this does **not** bound allocator capacity, temporary peak memory or reallocation overhead.

Representative residuals follow; the complete 154-row CSV includes all sizes and both intervals.

| Workload | Body: control → combined | Inner: control → combined | Body / inner change |
|---|---:|---:|---:|
| HashSet stable10k insert32 | 4,314,370 → 4,864,976 | 4,228,018 → 4,779,017 | +12.762% / +13.032% |
| HashMap stable10k insert32 | 4,333,928 → 4,881,291 | 4,247,576 → 4,795,332 | +12.630% / +12.896% |
| HashMap stable100 miss32 | 290,928 → 319,219 | 205,349 → 234,412 | +9.724% / +14.153% |
| RTree retained100 remove32 | 1,100,744 → 1,166,754 | 1,014,885 → 1,080,895 | +5.997% / +6.504% |
| RTree stable10k remove32 | 5,279,816 → 5,425,072 | 5,193,725 → 5,338,981 | +2.751% / +2.797% |
| NodeStore stable100k pages256 | 151,882,053 → 152,280,597 | 151,796,196 → 152,195,506 | +0.262% / +0.263% |
| Map stable100k reverse keys32 | 191,700 → 191,434 | 106,087 → 106,602 | -0.139% / +0.485% |

The largest body percentage and absolute loss is stable10k HashSet insert32: **+550,606 / +12.76% body**. The largest inner percentage is stable100 HashMap miss32: **+14.15% inner**, while body rises 9.72%. Small and medium Hash tables and RTree removal remain material tradeoffs.

| Family | Body improved / same / worse | Inner improved / same / worse |
|---|---:|---:|
| append-log | 150 / 42 / 0 | 150 / 42 / 0 |
| blob | 96 / 36 / 0 | 96 / 36 / 0 |
| bloom-filter | 54 / 54 / 0 | 54 / 54 / 0 |
| cell | 6 / 48 / 0 | 6 / 48 / 0 |
| deque | 150 / 72 / 0 | 150 / 72 / 0 |
| hash-map | 261 / 0 / 57 | 255 / 0 / 63 |
| hash-set | 175 / 1 / 28 | 171 / 1 / 32 |
| history-ring | 156 / 18 / 0 | 156 / 18 / 0 |
| map | 330 / 210 / 12 | 328 / 210 / 14 |
| node-store | 135 / 48 / 3 | 135 / 48 / 3 |
| radix-map | 206 / 96 / 4 | 202 / 96 / 8 |
| rtree | 100 / 0 / 32 | 100 / 0 / 32 |
| set | 192 / 168 / 0 | 190 / 168 / 2 |

Memory below is identical for HashMap and HashSet. All other 11 families’ available population metrics are unchanged. [All 78 population cohorts and 1,590 metrics](../../artifacts/2026-10-17-round7/combined/comparison/population-memory.csv) and [all operation-memory rows](../../artifacts/2026-10-17-round7/combined/comparison/operation-memory.csv) are linked.

| Hash size / placement | Allocated block bytes: control → combined | Wasm capacity: control → combined | Stable capacity: control → combined |
|---|---:|---:|---:|
| 100 / retained | 36,608 → 36,864 | 18,153,472 → 18,153,472 | 65,536 → 65,536 |
| 100 / stable | 36,608 → 36,864 | 18,153,472 → 18,153,472 | 1,376,256 → 1,376,256 |
| 10,000 / retained | 2,326,272 → 2,871,296 | 20,250,624 → 20,250,624 | 65,536 → 65,536 |
| 10,000 / stable | 2,326,272 → 2,871,296 | 18,153,472 → 18,153,472 | 3,473,408 → 3,473,408 |
| 100,000 / retained | 28,651,264 → 6,316,032 | 46,465,024 → 24,444,928 | 65,536 → 65,536 |
| 100,000 / stable | 28,651,264 → 6,316,032 | 18,153,472 → 18,153,472 | 29,687,808 → 7,667,712 |

Operation-memory metrics: **167,348 unchanged / 7,786 decreased / 2,562 increased / 324 unavailable**. Population metrics: **1,504 / 60 / 20 / 6** respectively. Unavailable values are Bloom cardinality, not zero. At 100k Hash allocated bytes fall from 28,651,264 to 6,316,032; at 10k they rise from 2,326,272 to 2,871,296. Counters overlap and must not be added. Committed capacities/snapshots are not live payload size, allocation traffic, intra-call peaks or dirty pages.

Hash and Radix now select eligible fixed reference-free **object** layouts statically, supporting derived/padded records. Native coverage and completed actual-canister conversion gates establish correctness; the scalar timings above do not measure derived-record performance.

Qualification passed: [1,234 overlapping native test executions, three ignored](../../artifacts/2026-10-17-round7/qualification/native-summary.json), with [format, static contracts, source policy and Wasm contracts passing](../../artifacts/2026-10-17-round7/qualification/build-execution.json). All **27 actual Wasm artifacts** passed: [13 application/lifecycle revisions](../../artifacts/2026-10-17-round7/qualification/qualification.md), [12 collection/conversion artifacts](../../artifacts/2026-10-17-round7/new-collection-qualification/qualification.md) and [two targeted clear/split artifacts](../../artifacts/2026-10-17-round7/clear-qualification/qualification.md). These are correctness campaigns, not additional operation timings; native executions overlap and are not unique tests. [Execution provenance](../../artifacts/2026-10-17-round7/qualification/execution-provenance.json) and the [accepted decision](../../../experiments/2026-10-17-collection-notes/2026-10-17-round7.md) preserve the qualified scope.

After all source guards closed, an approved [wording-only successor](../../artifacts/2026-10-17-round7/post-qualification-wording/applied.json) changed one Rust comment and one emitted workload-description string to clarify the sequence reservation and historical Hash probe. The measured source archives, manifests, Wasms and raw results remain frozen; current wording bytes are not represented as the measured bytes.

Read workloads execute as updates with immutable access, not query-cost measurements. Body includes scope admission/finalization; inner includes module projection, collection work and result/checksum handling. Both exclude Candid, preparation and host verification and are not whole billed-call costs. RTree full paged scans use an in-memory cursor within one update, not decoded client pagination across messages. Bounded clears are separate updates, not DTS. No instruction difference here identifies charged IC regions.

Exact frozen inputs:

| Input | SHA-256 |
|---|---|
| [control pin](../../artifacts/2026-10-17-round7/baseline.json) | `c7ccb5a7f52857894fe3d87de76c284c8bc92f424e87222b936c3ea08450e13e` |
| [control raw](../results/2026-10-17-055802/merged/api.json.gz) | `44421cb2cc889148c7a3f945b87dd838d7dff39b0820baa178835a4478918fca` |
| [combined raw](../results/2026-10-17-114639/merged/api.json.gz) | `7dd54516cca8e46ffc793101b7f180a8e3f268e22a04bd7364abf9675471efcd` |
| [comparison](../../artifacts/2026-10-17-round7/combined/comparison/summary.json) | `01ba00cbcb1ae8098f717bf3874cf1a0a285f34b206f321ca0ffb6f3ad3ee7c4` |
| [instructions](../../artifacts/2026-10-17-round7/combined/comparison/instructions.csv) | `942ba5cbd10ab6665522998ef734b14a38f8da8db9757126ee18fcd22facb008` |
| [all residuals](../../artifacts/2026-10-17-round7/combined/comparison/regressions.csv) | `1c2f6ba62480e407feac3ed15131cb1bbf7c45563fe0ab34d6e4a7e4e701be45` |
| [population memory](../../artifacts/2026-10-17-round7/combined/comparison/population-memory.csv) | `6ac6b96ff3f9f7a459ae1df2f0bf94347ce47152d44b761f8a5692a23c5ba656` |
| [composition](../../artifacts/2026-10-17-round7/combined/candidate.json) | `18de518086da40a5afa83dcadf030c819f127efedb9d17717f6cdc91730e61d8` |
| [completed run](../../artifacts/2026-10-17-round7/combined/completed.json) | `69385fd018b0531c830ea519cb9d0228e5fe5e307e4d68d8416c5e36986f1a21` |
| [native summary](../../artifacts/2026-10-17-round7/qualification/native-summary.json) | `b766e556c60f841fc2db116671298b0432b6671916b9d05e9a7ebaa4b888bc9b` |
| [sequence prefix companion](../../artifacts/2026-10-17-round7/sequences-prefix/summary.json) | `1d52195f2672174fac080d99f7a0b4d9c76e13a81695d29c497a326a9b008309` |
| [ordinary report](bench-2026-10-17-114639.md) | `1193c135c8c26e8294c45d90e248157372b5fba109b61dc2cfea98f66f1f1b06` |
| [ordinary editorial lineage](../../artifacts/2026-10-17-round7/combined/ordinary-report-note.json) | `e01a648f9c705172d6d888fe58d425851d7f62f76bc6f835968a1c56159d0cee` |
| [qualification build steps](../../artifacts/2026-10-17-round7/qualification/build-execution.json) | `274b3771e53f5798ca878b2eb6670d58c035a3ca910b83640ad2bbc0103cdf7d` |
| [existing lifecycle qualification](../../artifacts/2026-10-17-round7/qualification/qualification.md) | `7e3341b467d5a309d9091d06fd2bc1e05c89526860799d58506d4c72bf8c4fed` |
| [existing lifecycle execution](../../artifacts/2026-10-17-round7/qualification/execution.json) | `a071fd5592c334701b686ee7ca6cb6ad19f0aaf163982a0f3020ee680d46fc71` |
| [qualification provenance](../../artifacts/2026-10-17-round7/qualification/execution-provenance.json) | `ee453fe901043ee977648f81f4018ba24e1c9d0e13edce38f6987e4ba7e17851` |
| [collection/conversion qualification](../../artifacts/2026-10-17-round7/new-collection-qualification/summary.json) | `ec0743f9c13ae67135cbb92d77220dd1319cd925acad9acd33f69db68048bbab` |
| [targeted clear/split qualification](../../artifacts/2026-10-17-round7/clear-qualification/summary.json) | `4b6708c1ee7173eaabd2ff87d8fd235f2882ec5e3511073171b22bc521a51f74` |
| [post-qualification wording lineage](../../artifacts/2026-10-17-round7/post-qualification-wording/applied.json) | `79b7ffa63ec3ede704824966478641bd02af648a4a429d06331acc8136d9e462` |
| [accepted decision](../../../experiments/2026-10-17-collection-notes/2026-10-17-round7.md) | `d72c053abe6a0722996217265fa8e56fad94ee07fc01f91424f54bac421159de` |
