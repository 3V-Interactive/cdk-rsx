# Grouped allocator direct return: standalone exploratory screen

This shortlisted candidate reduces grouped-allocation release work. Against the accepted `041451` control, **132 cases improve, 1,796 are unchanged and 32 regress**, in both body and inner instructions. At 100,000 entries, NodeStore remove32 improves **1.50% retained / 1.30% stable** in body instructions, and full Map clearing improves **0.66% / 0.49%**. The measured Map and NodeStore insertion controls are unchanged. Selection is provisional pending the measured final combination and its IC qualification.

After coalescing, the change publishes the free extent directly to its final group/global list. Group fragments at or above the 64 KiB return threshold go directly to the global allocator, eliminating the old group-list publication, large-order search and removal. Smaller fragments remain local. The implementation also avoids repeating group-control admission already guaranteed by the freshly admitted live member. Shared allocator consumers remain in the control set.

Coverage includes all 13 collection families at sizes 100 and 100,000 in both placements: **52 cohorts / 1,960 cases**. This is a complete selected-size catalog, not the final three-size suite. One candidate trial is compared with the median of three control trials; candidate repeatability remains unestablished/null.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 132 | 1,796 | 32 |
| Inner | 132 | 1,796 | 32 |

Absolute instructions follow. NodeStore remove32 and Map budget32 each process 32 entries in one update. Full 100,000-entry clear totals span **98 separate bounded updates**; population spans 196 updates. These totals are not a single time-sliced update. Negative changes are improvements.

| Collection | Placement | Size | Operation | Calls | Body control → candidate (change) | Inner control → candidate (change) |
|---|---|---:|---|---:|---:|---:|
| node-store | retained | 100,000 | `remove-batch` | 1 | 24,944,928 → 24,570,758 (-1.5000%) | 24,858,844 → 24,484,674 (-1.5052%) |
| node-store | stable | 100,000 | `remove-batch` | 1 | 23,611,363 → 23,304,432 (-1.2999%) | 23,525,051 → 23,218,120 (-1.3047%) |
| map | retained | 100,000 | `clear_all_bounded1024` | 98 | 5,551,155,149 → 5,514,591,988 (-0.6587%) | 5,542,749,297 → 5,506,186,136 (-0.6597%) |
| map | stable | 100,000 | `clear_all_bounded1024` | 98 | 6,132,845,335 → 6,102,872,741 (-0.4887%) | 6,124,406,261 → 6,094,433,667 (-0.4894%) |
| map | retained | 100 | `clear_budget32` | 1 | 656,695 → 640,599 (-2.4511%) | 570,921 → 554,825 (-2.8193%) |
| map | stable | 100 | `clear_budget32` | 1 | 860,310 → 847,106 (-1.5348%) | 774,197 → 760,993 (-1.7055%) |
| node-store | retained | 100 | `remove-single` | 1 | 334,459 → 326,409 (-2.4069%) | 248,747 → 240,697 (-3.2362%) |
| cell | retained | 100 | `set_empty` | 1 | 181,880 → 181,937 (+0.0313%) | 96,430 → 96,487 (+0.0591%) |
| hash-map | stable | 100,000 | `clear_all_bounded` | 98 | 11,599,232,340 → 11,599,644,499 (+0.0036%) | 11,590,767,479 → 11,591,179,638 (+0.0036%) |
| radix-map | stable | 100,000 | `populate` | 196 | 11,055,129,024 → 11,055,133,755 (+0.0000%) | 11,038,322,194 → 11,038,326,925 (+0.0000%) |
| map | retained | 100,000 | `insert_new_single` | 1 | 692,686 → 692,686 (+0.0000%) | 606,912 → 606,912 (+0.0000%) |
| map | stable | 100,000 | `insert_new_single` | 1 | 625,396 → 625,396 (+0.0000%) | 539,283 → 539,283 (+0.0000%) |
| node-store | retained | 100,000 | `insert-single` | 1 | 854,920 → 854,920 (+0.0000%) | 768,487 → 768,487 (+0.0000%) |
| node-store | stable | 100,000 | `insert-single` | 1 | 952,807 → 952,807 (+0.0000%) | 866,014 → 866,014 (+0.0000%) |

The largest body percentage improvement is retained 100-entry Map clear32, −2.4511% body / −2.8193% inner. The largest inner percentage improvement is retained 100-entry NodeStore single removal, −8,050 instructions / −3.2362% inner. The worst percentage residual is retained 100-byte Cell `set_empty`, **+57 instructions / +0.03134% body / +0.05911% inner**. All residuals occur in Cell, HashMap, HashSet, RadixMap or RTree. Full 100,000-entry HashMap clearing adds 412,161 retained / 412,159 stable body instructions, despite its small percentage change. [All 32 body-or-inner residuals](comparison/regressions.csv) and [all 1,960 instruction rows](comparison/instructions.csv) retain absolute values, sizes, placements and call counts. The unchanged insertion controls do not support an insertion-speedup claim.

The identical native diagnostic, pinned by [tests.patch](tests.patch), measures separate allocation and release scopes for payloads around the group-return threshold. Each scope includes its Store finalization. The rows below sum successful software backing read/write requests across retained and stable memory. **The totals are identical for each placement separately**; neither placement is omitted from the logs. These are native interface counts/bytes, not IC instructions, physical pages, dirty regions or latency.

| Payload bytes | Phase | Read requests control → candidate | Read bytes control → candidate | Write requests control → candidate | Write bytes control → candidate |
|---:|---|---:|---:|---:|---:|
| 192 | allocate | 17 → 17 | 419 → 419 | 12 → 12 | 346 → 346 |
| 192 | release | 22 → 12 | 781 → 420 | 9 → 9 | 138 → 138 |
| 32,704 | allocate | 26 → 21 | 491 → 451 | 45 → 45 | 32,874 → 32,874 |
| 32,704 | release | 22 → 12 | 781 → 420 | 9 → 9 | 138 → 138 |
| 65,472 | release | 30 → 14 | 839 → 429 | 15 → 12 | 235 → 155 |
| 131,008 | release | 29 → 14 | 831 → 429 | 15 → 12 | 235 → 155 |

All diagnostic phases report zero backing growth and zero lending operations. The 192-byte allocation control is unchanged, while its release removes ten read requests / 361 read bytes. Larger returns also eliminate three write requests / 80 write bytes in this fixture. This demonstrates reduced allocator bookkeeping without attributing a fixed portion of the IC instruction result to those requests. [Baseline preflight](baseline-diagnostic-preflight.json), [baseline execution](baseline-execution.json), [baseline diagnostic log](baseline-diagnostic.log), [candidate execution](native-execution.json) and [candidate Store log](native-store.log) preserve exact source/counter evidence.

All **118,464 available operation-memory rows** and **1,056 available population-memory rows** are unchanged. Another 216 operation rows and four population rows have unavailable BloomFilter cardinality, preserved as unavailable rather than zero. No metric was added or removed. [Operation memory](comparison/operation-memory.csv) and [population memory](comparison/population-memory.csv) include IC capacities and Store counters. Overlapping allocation views must not be summed; before/after and maximum-observed message-boundary snapshots do not measure allocation traffic, transient peaks or dirty pages.

Body includes scoped access entry/finalization; inner excludes them. Both exclude Candid and host verification, and neither is a complete billed IC call. Read workloads execute inside updates with immutable Store access, not actual queries. RTree paged loops run within one update with an in-memory cursor, not decoded client pagination across messages. Standalone gains are not additive with other candidates.

This report uses the already-published comparison; no benchmark or comparison was rerun to generate it. The strict receipt binds unchanged runner/protocol/fixture/catalog/runtime inputs to **414 archived source inputs**, 26 actual Wasms, compiler closure, 52 shards and cleanup evidence. The source guard closed before restoration. Candidate native validation records **158 passing executions**: [110 Store](native-store.log) and [48 Collections](native-collections.log). The separate control diagnostic contributes one baseline execution and is not added to that candidate count. Final-combination qualification remains separate.

Evidence: [source patch](source.patch), [candidate identity](candidate.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-045349/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-041451/merged/api.json.gz), [matched receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round5-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `8003f39865cafd2ae2f45aeee2846f538bee6fc6f199a70e5b74e3dcec5a260f` |
| [api.json.gz](../../../../bench/results/2026-10-17-041451/merged/api.json.gz) | `f8f708c6f8cffeb11e4f711f2158a68cc119b31a8c576c08aa2b670728e6abc1` |
| [api.json.gz](../../../../bench/results/2026-10-17-045349/merged/api.json.gz) | `8c1a9d97b8120b2807a82dab35fb826e3fc89240f09d867dddc71f1735d3b81a` |
| [candidate.json](candidate.json) | `14f0a0b835ae9d7207552010c417a202ccc0c04bc89f3b528a8e081002a569b0` |
| [summary.json](comparison/summary.json) | `5be222d3b9c9901de4bb29732556eeffcf9e86a7615ca9c2c3f1d00dcf0c5266` |
| [instructions.csv](comparison/instructions.csv) | `51b5da9a66e63996eab3837f12e5258850dce36e9ce14a587cb7ec785d584a59` |
| [regressions.csv](comparison/regressions.csv) | `fb3f696ec23ee0de6d0ec6be534217dd24e99ec86cc967097eb9515380232f3e` |
| [population-memory.csv](comparison/population-memory.csv) | `0227068cd7b9b256005c230bfdf70e9b093b51232a4664a660e3a1c74aa036fc` |
| [operation-memory.csv](comparison/operation-memory.csv) | `c8cb16d4a308c7e0d3934e2ddf710cda367a9127a3053a1e2132cddef2dfc46b` |
| [tests.patch](tests.patch) | `1e82058587474bf753ad7a618c5a5b577e7fc0a73607e0bf9d974d4623c37f3e` |
| [baseline-diagnostic.log](baseline-diagnostic.log) | `4293472f6f23d15b0b617b3c396a486e26f41522df9dca96336336347daeb073` |
| [native-store.log](native-store.log) | `9a8ac06db3d3448152c16c8f70fc91e942714bf5b7ad06d86197cd1213d5525f` |
| [native-collections.log](native-collections.log) | `1a4a0b6ab102492689f8be4fd7558c089114650a6c916cb01c4ed048f37ce697` |
