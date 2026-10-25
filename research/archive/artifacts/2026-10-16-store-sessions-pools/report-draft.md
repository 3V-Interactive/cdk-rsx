# Store windows, private pools and mixed records — 16 October 2026

Draft for the qualified current candidate; publication waits for the bounded sequence-affinity experiment decision.

The largest gains are in full Map traversal and fixed fields beside variable data. A 100,000-entry predicate scan uses **2.39–2.46× fewer instructions**; a batch of **2,048 scalar writes beside an 8 KiB payload is 17.79–21.01× faster**. Sequence allocation falls **42.26% at 100,000 entries**. Point Map calls stay close to baseline, and several sequence operations regress materially. The tables preserve those costs.

The implementation keeps the ordinary root-bound module API. It adds immutable-scope admission reuse, bounded read windows, reusable private sequence slabs, and compiled fixed-field prefixes for mixed records. Map's B+ tree algorithm is unchanged. Current Store format 8/object ABI 2 is a prototype format change; baseline and final are installed separately, with no format-7 compatibility reader or migration.

## Measurement scope

Each ordinary cohort uses three trials per case, with exact frozen baseline source captured before implementation. The final code and actual wasm64 applications passed native, build-time and PocketIC qualification. Each measured operation verifies its result; mutation workloads restore their prepared snapshots. Full source, Wasm, runner and server hashes are in the [evidence index](research/artifacts/2026-10-16-store-sessions-pools/EVIDENCE.md).

| Cohort | Baseline observations | Final observations | Scope |
| --- | ---: | ---: | --- |
| Populated Map | 552 | 552 | 100,000 existing records, sampled hits/misses/inserts, seeking and predicate find |
| Other collections | 846 | 846 | Eight structures, retained/stable, sizes 100/10,000/100,000 |
| Matched mo:fast | 432 | 432 | Map/Queue with fresh same-server controls |
| Mixed records | 36 | 36 | 100/2,048 operations; six additional lifecycle checks per side |
| Mutation gates | 48 | 48 | Eight shared logical cases, both placements |

These are **3,828 observations**, including comparator observations. Build observations aggregate multiple update messages, so this is not an IC-message count. The separate 128-observation read-position diagnostic has one trial per position. Native backing-access diagnostics use another measurement domain.

All instruction figures use source-level `performance_counter(0)` intervals. Body includes root access and scope finalization; request/reply encoding, verification and execution outside the counters are excluded. Inner-loop counters have their own boundaries. Neither interval measures complete charged message cost, elapsed time or cold host pages. Build rows sum message counters; point calls restore the same populated snapshot without per-index warmup.

The [complete tables](research/artifacts/2026-10-16-store-sessions-pools/tables.md), [622-case CSV](research/artifacts/2026-10-16-store-sessions-pools/all-cases.csv) and [comparison JSON](research/artifacts/2026-10-16-store-sessions-pools/comparison.json) preserve body/inner medians, ranges, memory and every regression. Negative percentages mean fewer instructions.

## Map: 100,000 existing entries

Each point call restores the populated snapshot. The following values are the median across the three-trial median for each sampled position. Insertion ends at 100,001 entries. The RSX/Motoko controls use wasm64; upstream controls retain their archived wasm32 artifacts.

| Operation | Retained before → after | Stable before → after | mo:fast final | Upstream raw final | Upstream managed final |
| --- | --- | --- | --- | --- | --- |
| Single exact hit; 8 positions | 653,485.5 → 653,817.5 (+0.05%) | 611,765.5 → 612,067.5 (+0.05%) | 1,446,026.5 | 467,497.0 | 474,822.0 |
| Single absent key; 4 positions | 645,694.5 → 646,092.5 (+0.06%) | 533,045.0 → 533,415.0 (+0.07%) | 1,523,383.0 | 506,283.0 | 513,460.0 |
| Single insertion; 8 positions | 1,028,878.0 → 1,031,473.5 (+0.25%) | 941,307.0 → 942,675.0 (+0.15%) | 1,566,117.5 | 721,299.5 | 732,455.5 |

Search counters include descent, result collection and ordered checksum consumption of every returned key/value. Predicate find inspects keys in ascending order and consumes only its matching pair. Upstream's archived benchmark ABI does not expose these searches.

| Search | Retained before → after | Stable before → after | mo:fast final | Examined / returned |
| --- | --- | --- | --- | --- |
| Seek quarter + consume 32 entries | 1,301,325 → 1,195,969 (-8.10%) | 1,152,875 → 1,042,196 (-9.60%) | 3,263,630 | 32 / 32 |
| Seek three-quarter + consume 128 entries | 2,354,200 → 1,973,843 (-16.16%) | 2,379,382 → 1,979,989 (-16.79%) | 9,823,193 | 128 / 128 |
| Seek three-quarter + consume 128 keys | 1,472,450 → 1,328,295 (-9.79%) | 1,480,380 → 1,335,757 (-9.77%) | 9,780,041 | 128 / 128 |
| Seek near end + consume available entries | 856,871 → 814,583 (-4.94%) | 703,632 → 659,241 (-6.31%) | 2,365,428 | 17 / 17 |
| Seek past end; empty result | 730,384 → 723,457 (-0.95%) | 575,436 → 568,359 (-1.23%) | 1,458,122 | 0 / 0 |
| Predicate find: first | 417,803 → 409,758 (-1.93%) | 422,620 → 414,880 (-1.83%) | 243,493 | 1 / 1 |
| Predicate find: middle | 216,703,213 → 91,818,543 (-57.63%) | 225,303,494 → 92,932,215 (-58.75%) | 46,476,490 | 50,001 / 1 |
| Predicate find: last | 413,400,580 → 172,616,043 (-58.24%) | 430,552,027 → 174,746,943 (-59.41%) | 65,049,982 | 100,000 / 1 |
| Predicate find: absent; full traversal | 413,401,274 → 172,616,123 (-58.24%) | 430,552,721 → 174,747,023 (-59.41%) | 64,849,571 | 100,000 / 0 |

The full missing-predicate scan remains **2.66–2.69× slower than mo:fast**, despite this pass's improvement. Seeking and consuming 128 entries at the three-quarter position is about **5× faster than mo:fast** in the matched interval. Median exact hits and new-key inserts change by only +0.05% and +0.15–0.25%; this pass does not improve those point paths. The upstream point controls remain faster than RSX in the displayed medians.

## Mixed records with an 8 KiB dynamic neighbor

Body instructions for the complete batch. The same ordinary bound-module app builds against both Stores. Fixed scalar reads/writes and duplicate child-handle assignment preserve the neighboring payload and sentinel. Separate lifecycle checks verify retaining a duplicated child and retirement after its last saved edge is removed.

| Operation | Batch | Retained before → after | Stable before → after |
| --- | --- | --- | --- |
| DuplicateHandleWrite | 100 | 16,229,586 → 12,536,075 (-22.76%) | 16,753,703 → 12,395,394 (-26.01%) |
| DuplicateHandleWrite | 2,048 | 325,646,010 → 253,143,295 (-22.26%) | 335,843,895 → 247,072,902 (-26.43%) |
| ScalarRead | 100 | 346,491 → 240,651 (-30.55%) | 1,289,654 → 334,175 (-74.09%) |
| ScalarRead | 2,048 | 5,191,167 → 3,016,551 (-41.89%) | 22,744,926 → 3,330,199 (-85.36%) |
| ScalarWrite | 100 | 4,963,374 → 433,091 (-91.27%) | 5,782,037 → 584,842 (-89.89%) |
| ScalarWrite | 2,048 | 95,007,726 → 5,340,103 (-94.38%) | 111,570,125 → 5,310,690 (-95.24%) |

The 2,048-write batch improves 17.79× retained and 21.01× stable; scalar reads improve 1.72× and 6.83×. Duplicate child-handle assignments improve 1.29× and 1.36×. These are batched operations sharing one scope, **not a measured speedup for a single ordinary setter call**. The fixture has no one-operation case. All 8,192 payload bytes and neighboring fields remain correct. Initial allocated space remains 36,352 bytes in this fixture, with 16 physical allocations and five live resources; the optimization primarily changes access work. Variable-field replacement still repacks the full object.

## All collection builds

Body instructions per reported unit. Size means entries except Cell and Blob, where it means payload bytes. Cell build is one complete `set`, so its denominator is one; Blob build is divided by bytes written. Map rows come from the matched dense-key construction cohort.

| Structure | Size | Retained before → after / unit | Stable before → after / unit | Unit |
| --- | --- | --- | --- | --- |
| append-log | 100 | 7,277.4 → 7,437.9 (+2.21%) | 8,524.0 → 8,673.7 (+1.76%) | entry |
| append-log | 10,000 | 6,023.2 → 5,763.2 (-4.32%) | 5,977.1 → 5,703.3 (-4.58%) | entry |
| append-log | 100,000 | 6,439.5 → 6,240.9 (-3.08%) | 6,440.7 → 6,235.5 (-3.19%) | entry |
| blob | 100 | 5,708.4 → 5,720.0 (+0.20%) | 12,501.3 → 12,512.7 (+0.09%) | byte |
| blob | 10,000 | 58.1 → 58.3 (+0.20%) | 126.1 → 126.2 (+0.09%) | byte |
| blob | 100,000 | 34.2 → 34.3 (+0.18%) | 48.9 → 49.0 (+0.13%) | byte |
| cell | 100 | 192,987.0 → 193,297.0 (+0.16%) | 1,045,021.0 → 1,045,331.0 (+0.03%) | set |
| cell | 10,000 | 380,290.0 → 380,600.0 (+0.08%) | 1,057,489.0 → 1,057,799.0 (+0.03%) | set |
| cell | 100,000 | 909,520.0 → 909,830.0 (+0.03%) | 1,258,580.0 → 1,258,890.0 (+0.02%) | set |
| deque | 100 | 7,115.6 → 7,265.8 (+2.11%) | 8,363.2 → 8,505.3 (+1.70%) | entry |
| deque | 10,000 | 5,909.7 → 5,650.2 (-4.39%) | 5,860.3 → 5,587.0 (-4.66%) | entry |
| deque | 100,000 | 6,325.4 → 6,128.8 (-3.11%) | 6,324.2 → 6,119.7 (-3.23%) | entry |
| history-ring | 100 | 6,354.4 → 6,738.9 (+6.05%) | 7,601.0 → 7,974.7 (+4.92%) | entry |
| history-ring | 10,000 | 5,098.9 → 5,062.9 (-0.71%) | 5,052.8 → 5,003.0 (-0.99%) | entry |
| history-ring | 100,000 | 5,515.2 → 5,540.6 (+0.46%) | 5,516.4 → 5,535.2 (+0.34%) | entry |
| map | 100 | 76,526.9 → 77,137.9 (+0.80%) | 84,359.2 → 84,948.9 (+0.70%) | entry |
| map | 10,000 | 129,258.1 → 130,265.5 (+0.78%) | 131,150.3 → 131,658.2 (+0.39%) | entry |
| map | 100,000 | 161,797.7 → 162,481.7 (+0.42%) | 164,571.9 → 165,031.0 (+0.28%) | entry |
| node-store | 100 | 82,196.9 → 82,824.7 (+0.76%) | 90,880.9 → 91,487.3 (+0.67%) | entry |
| node-store | 10,000 | 132,383.9 → 133,045.5 (+0.50%) | 134,828.2 → 135,795.2 (+0.72%) | entry |
| node-store | 100,000 | 148,664.4 → 149,375.0 (+0.48%) | 152,024.7 → 152,649.3 (+0.41%) | entry |
| rtree | 100 | 37,288.5 → 37,997.3 (+1.90%) | 46,185.4 → 46,870.0 (+1.48%) | entry |
| rtree | 10,000 | 93,387.4 → 94,802.6 (+1.52%) | 94,963.9 → 96,169.8 (+1.27%) | entry |
| rtree | 100,000 | 150,783.8 → 152,625.6 (+1.22%) | 152,356.1 → 154,040.7 (+1.11%) | entry |
| set | 100 | 50,475.7 → 50,793.3 (+0.63%) | 60,501.2 → 60,807.9 (+0.51%) | entry |
| set | 10,000 | 91,833.4 → 91,950.7 (+0.13%) | 94,592.9 → 94,835.4 (+0.26%) | entry |
| set | 100,000 | 123,439.4 → 123,681.6 (+0.20%) | 127,129.7 → 127,352.6 (+0.18%) | entry |

Deque and AppendLog construction improve about 3% at 100,000 values. Ring construction at that size is roughly unchanged. NodeStore scans benefit from the read path—10.10% retained and 8.49% stable at 100,000 entries—but its build and point operations generally do not improve. The full operation table also retains Set, RTree, Blob and variable-byte Cell results; they have no broad speedup in this pass.

## Committed memory after construction

All values are bytes. Allocated space includes physical headers and rounding. Capacity includes runtime and reservation. Neither is a transient peak or a measure of physical page faults. Full before/after capacity and resource counters remain in `comparison.json`.

| Structure | Size | Retained allocated before → after | Stable allocated before → after | Final retained Wasm / stable capacity | Final stable Wasm / stable capacity |
| --- | --- | --- | --- | --- | --- |
| append-log | 100 | 22,016 → 28,160 | 22,016 → 28,160 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| append-log | 10,000 | 185,856 → 118,272 | 185,856 → 118,272 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| append-log | 100,000 | 1,673,216 → 966,144 | 1,673,216 → 966,144 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| blob | 100 | 37,632 → 37,632 | 37,632 → 37,632 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| blob | 10,000 | 37,632 → 37,632 | 37,632 → 37,632 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| blob | 100,000 | 135,936 → 135,936 | 135,936 → 135,936 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| cell | 100 | 18,944 → 18,944 | 18,944 → 18,944 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| cell | 10,000 | 51,456 → 51,456 | 51,456 → 51,456 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| cell | 100,000 | 280,832 → 280,832 | 280,832 → 280,832 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| deque | 100 | 22,016 → 28,160 | 22,016 → 28,160 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| deque | 10,000 | 185,856 → 118,272 | 185,856 → 118,272 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| deque | 100,000 | 1,673,216 → 966,144 | 1,673,216 → 966,144 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| history-ring | 100 | 22,016 → 28,160 | 22,016 → 28,160 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| history-ring | 10,000 | 185,856 → 118,272 | 185,856 → 118,272 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| history-ring | 100,000 | 1,673,216 → 966,144 | 1,673,216 → 966,144 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| map | 100 | 27,904 → 27,904 | 27,904 → 27,904 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| map | 10,000 | 720,384 → 720,384 | 720,384 → 720,384 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| map | 100,000 | 6,889,984 → 6,889,984 | 6,889,984 → 6,889,984 | 24,248,320 / 65,536 | 17,891,328 / 7,471,104 |
| node-store | 100 | 30,208 → 30,208 | 30,208 → 30,208 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| node-store | 10,000 | 1,018,624 → 1,018,624 | 1,018,624 → 1,018,624 | 18,939,904 / 65,536 | 17,891,328 / 2,162,688 |
| node-store | 100,000 | 10,017,024 → 10,017,024 | 10,017,024 → 10,017,024 | 27,459,584 / 65,536 | 17,891,328 / 10,682,368 |
| rtree | 100 | 28,416 → 28,416 | 28,416 → 28,416 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| rtree | 10,000 | 1,104,640 → 1,104,640 | 1,104,640 → 1,104,640 | 18,939,904 / 65,536 | 17,891,328 / 2,162,688 |
| rtree | 100,000 | 10,847,488 → 10,847,488 | 10,847,488 → 10,847,488 | 28,508,160 / 65,536 | 17,891,328 / 11,730,944 |
| set | 100 | 25,600 → 25,600 | 25,600 → 25,600 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| set | 10,000 | 487,424 → 487,424 | 487,424 → 487,424 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| set | 100,000 | 4,766,720 → 4,766,720 | 4,766,720 → 4,766,720 | 22,151,168 / 65,536 | 17,891,328 / 5,373,952 |

The three sequence families use 966,144 allocated bytes after 100,000 values versus 1,673,216 before. At 100 values they use 28,160 versus 22,016: **6,144 bytes / 27.91% more**, because small pools reserve spare slots. At most one empty slab per resource/size class is retained; removing a resource makes its slab/control allocations available to bounded retirement.

There are 246 physical blocks and 3,230 live private slots at 100,000 sequence values, with 876,896 live slot-capacity bytes and 946,176 reserved pool bytes. The block count now measures slab/control backing, not logical nodes. Slot capacity and pool reservation overlap physical allocated bytes and must not be added. Missing baseline pool counters mean N/A. Full pool rows remain in the complete tables.

## Fresh matched mo:fast Map and Queue

Body instructions per operation at 100,000 entries. Lower RSX/mo ratios are better. These fresh measurements use the same PocketIC server, persistent roots, deterministic traces and message boundaries. Repeated reads include their first access; snapshots do not promise cold host pages. Post-endpoint GC is outside the counters. This dense-key Map construction cohort differs from the focused spaced-key search cohort above.

| Structure | Workload | mo:fast / op | Retained before → after / op | RSX/mo | Stable before → after / op | RSX/mo |
| --- | --- | --- | --- | --- | --- | --- |
| map | append32 | 125,850.3 | 207,142.9 → 208,020.5 (+0.42%) | 1.65× | 207,234.8 → 207,480.6 (+0.12%) | 1.65× |
| map | build | 29,280.7 | 161,797.7 → 162,481.7 (+0.42%) | 5.55× | 164,571.9 → 165,031.0 (+0.28%) | 5.64× |
| map | get-distinct32 | 322,671.2 | 176,996.3 → 176,942.4 (-0.03%) | 0.55× | 184,130.1 → 184,074.3 (-0.03%) | 0.57× |
| map | get-distinct64 | 225,165.8 | 140,848.8 → 141,566.5 (+0.51%) | 0.63× | 146,728.4 → 147,444.0 (+0.49%) | 0.65× |
| map | get-repeated64 | 20,403.0 | 31,104.0 → 30,998.7 (-0.34%) | 1.52× | 33,545.4 → 33,438.2 (-0.32%) | 1.64× |
| map | get-single | 1,123,595.0 | 771,105.0 → 771,437.0 (+0.04%) | 0.69× | 616,857.0 → 617,159.0 (+0.05%) | 0.55× |
| map | miss32 | 87,784.5 | 54,538.0 → 54,524.7 (-0.02%) | 0.62× | 51,183.7 → 51,170.3 (-0.03%) | 0.58× |
| map | remove32 | 467,047.3 | 519,739.1 → 520,463.5 (+0.14%) | 1.11× | 530,499.0 → 531,642.7 (+0.22%) | 1.14× |
| map | replace32 | 393,502.5 | 365,654.0 → 366,284.9 (+0.17%) | 0.93× | 373,978.0 → 374,638.5 (+0.18%) | 0.95× |
| queue | build | 625.8 | 6,325.4 → 6,128.8 (-3.11%) | 9.79× | 6,324.2 → 6,119.7 (-3.23%) | 9.78× |
| queue | pop-single | 1,720.0 | 184,301.0 → 184,415.0 (+0.06%) | 107.22× | 345,192.0 → 345,297.0 (+0.03%) | 200.75× |
| queue | pop32 | 575.5 | 12,950.5 → 12,695.4 (-1.97%) | 22.06× | 22,919.4 → 17,652.8 (-22.98%) | 30.67× |
| queue | pop64 | 556.9 | 8,863.8 → 8,590.5 (-3.08%) | 15.43× | 13,791.6 → 11,014.8 (-20.13%) | 19.78× |
| queue | push-single | 3,609.0 | 344,277.0 → 344,464.0 (+0.05%) | 95.45× | 504,013.0 → 504,190.0 (+0.04%) | 139.70× |
| queue | push32 | 622.3 | 25,884.0 → 25,741.2 (-0.55%) | 41.36× | 25,424.3 → 25,461.9 (+0.15%) | 40.91× |
| queue | push64 | 606.2 | 15,485.0 → 15,328.8 (-1.01%) | 25.29× | 20,261.1 → 17,537.3 (-13.44%) | 28.93× |

Queue still has a large gap to mo:fast: about 9.8× on construction, 41× on the 32-push batch and 22–31× on the 32-pop batch. Single push/pop calls are especially expensive: roughly 95–201× in these endpoint intervals. Map construction remains 5.55–5.64× slower. These are the remaining costs of the complete current implementations; fixed-field improvements do not establish a win over mo:fast collections. There are no fresh matched mo:fast controls for Set, Ring, RTree, NodeStore, Cell or Blob in this cohort, and historical values are not substituted.

## Same logical mutation gates on both Stores

Six cases are the union of logical prefixes discovered within the bounded 128-step search across all four binaries; two additional cases explicitly test rotation and reuse after draining. Every binary replays every case. Body values are medians of three restored trials. Byte changes are net physical allocated-space changes, not allocator traffic or proof of a private B-tree split. A zero change may include slot allocation/reuse or equal allocation/free totals. Queue shares the Deque FIFO engine; roots contain both the Map and sequence.

The bounded sequence discovery found only unchanged net live allocation in the final Store. It did not observe new pool backing or high-water growth, so these single-operation cases do not qualify a fresh slab allocation or an IC `memory.grow` worst case. Large builds cross allocation boundaries in aggregate; native pool tests separately qualify allocator correctness.

| Structure | Logical case | Length before → after | Retained body before → after | Retained net bytes: before / after | Stable body before → after | Stable net bytes: before / after |
| --- | --- | --- | --- | --- | --- | --- |
| Map | map-insert-offset-0 | 100,000 → 100,001 | 1,214,082 → 1,216,036 (+0.16%) | +1,280 / +1,280 | 1,374,175 → 1,376,079 (+0.14%) | +1,280 / +1,280 |
| Map | map-insert-offset-1 | 100,001 → 100,002 | 790,640 → 791,571 (+0.12%) | +0 / +0 | 876,006 → 876,917 (+0.10%) | +0 / +0 |
| QueueDeque | sequence-drained-reuse | 0 → 1 | 198,228 → 361,259 (+82.24%) | +512 / +0 | 359,643 → 522,407 (+45.26%) | +512 / +0 |
| QueueDeque | sequence-pop-offset-0 | 256 → 255 | 190,554 → 270,815 (+42.12%) | +0 / +0 | 352,524 → 352,780 (+0.07%) | +0 / +0 |
| QueueDeque | sequence-pop-offset-15 | 241 → 240 | 367,344 → 361,783 (-1.51%) | -512 / +0 | 367,895 → 522,873 (+42.13%) | -512 / +0 |
| QueueDeque | sequence-push-offset-0 | 256 → 257 | 350,530 → 350,856 (+0.09%) | +0 / +0 | 512,422 → 512,738 (+0.06%) | +0 / +0 |
| QueueDeque | sequence-push-offset-16 | 272 → 273 | 360,862 → 364,217 (+0.93%) | +512 / +0 | 523,718 → 524,949 (+0.24%) | +512 / +0 |
| QueueDeque | sequence-rotate32 | 256 → 256 | 663,852 → 655,822 (-1.21%) | +0 / +0 | 812,868 → 804,823 (-0.99%) | +0 / +0 |

Reusing pool capacity is not automatically faster. The emptied-sequence single push has zero net physical allocation but regresses 82.24% retained and 45.26% stable. Selected single pops regress about 42%, while the 32-item rotation improves about 1%. These results are why physical allocation counts alone cannot select a memory design.

## Single indexed reads across 16 positions

This is a separate exploratory distribution: one call per position, restored from the same populated snapshot, with no per-index warmup. It does not establish repeat-trial variance or cold CPU/OS caches. The source file retains its pilot label, but its candidate Wasm hashes are checked against the accepted final collection cohort. Each complete returned value and unchanged length/allocation are verified. Means and absolute medians describe distributions; median paired changes describe matched locations and can hide redistribution when used alone.

| Placement | Size | Mean body before → after | Median body before → after | Median paired change | Paired change range | Worst sampled index: before → after |
| --- | --- | --- | --- | --- | --- | --- |
| retained | 10,000 | 159,214.1 → 139,509.1 (-12.38%) | 179,014.5 → 139,313.5 | +0.17% | -44.43% … +0.31% | 0: 98,594 → 98,901 |
| stable | 10,000 | 140,050.1 → 160,341.1 (+14.49%) | 139,886.0 → 180,497.0 | +0.23% | -44.38% … +80.12% | 2,500: 100,210 → 180,497 |
| retained | 100,000 | 239,565.2 → 239,852.7 (+0.12%) | 259,788.0 → 180,071.0 | +0.16% | -30.69% … +30.90% | 50,000: 259,788 → 340,071 |
| stable | 100,000 | 155,318.7 → 145,602.2 (-6.26%) | 180,492.0 → 180,771.0 | +0.15% | -44.38% … +79.89% | 4,095: 100,492 → 180,771 |

The stable 10,000-entry distribution is **14.49% slower by mean instructions across positions**, even though its median paired change is only +0.23%. The retained 100,000-entry mean is nearly unchanged, with individual sampled positions as much as 30.90% slower. Separate ordered backing traces support address-region locality as an explanation for the large fixed-cost changes; this is an inference, not a physical-page-fault measurement. See the [pool-region diagnostic](research/2026-10-16-pool-region-diagnostic.md).

## Regressions and remaining work

Among the 282 collection body cases, 78 improve and 204 regress; 60 regress by more than 0.5%. The largest measured costs are preserved in the full regression table and the distribution/gate tables above. Additional material cases are Ring's 100,000-value overwrite batch (**+24.83% retained / +22.36% stable**), Ring construction at 100 values (**+6.05% / +4.92%**), and RTree's 100,000-entry 32-read batch (**+3.32% / +3.25%**). Inner-loop percentages can be larger because their interval excludes the fixed scope cost.

The next shared-layer work should target single-call sequence access/publication and allocator metadata locality, preserving the measured memory reduction without these position and reuse penalties. Map full traversal still spends substantially more than mo:fast, while its exact-key path already compares favorably. Changes should be checked on both single operations and batches, including small collections and actual allocation boundaries.

## Native diagnostics and qualification

These native figures count logical backing requests and host allocation requests, **not IC instructions, physical page faults, peak live memory or bytes actually copied**. Both placements use native `VecMemory`; native allocator behavior is not the Wasm allocator. The same ordinary root-bound fixture produced 40 verified matched rows.

| Native workload | Metric | Before | After |
| --- | --- | ---: | ---: |
| Map consume 100,000 entries | Read requests | 122,418 | 26,898 |
| Map consume 100,000 entries | Allocation requests | 5,264 | 786 |
| Map consume 100,000 entries | Requested allocation bytes | 11,191,800 | 1,592,760 |
| Queue page across 128 values | Read requests | 142 | 19 |
| Queue push within an existing chunk | Reads / writes | 11 / 3 | 11 / 3 |
| Queue pop within an existing chunk | Reads / writes | 12 / 2 | 12 / 2 |
| First Queue chunk rollover | Written bytes | 1,464 | 1,500 |
| First Queue chunk rollover | Net physical allocated bytes | +1,024 | +4,352 |
| Log prune remaining 128 values | Written bytes | 2,531 | 448 |

The [native evidence](research/artifacts/2026-10-16-store-sessions-pools/diagnostics/README.md) explains counters and sequencing. Lower native read/allocation counts do not erase the IC regressions above.

All required qualification passed: 830 native test executions across overlapping workspace/feature configurations; 75 invalid static programs rejected and four valid controls accepted; three invalid Wasm programs rejected and one valid scoped program accepted. Three doctests remain intentionally ignored. Thirteen freshly built application/probe Wasms passed actual PocketIC installation, explicit root conversion, unchanged-contract upgrades, async/callback recovery, allocator reuse, large graphs/backlogs and sparse addresses above 4 GiB. DTS completed the tested conversion over three rounds while preserving queued-call isolation.

The new rollback probe covers mixed fixed/dynamic fields, duplicate child attachments and pooled sequences in both placements. Its byte comparison covers the entire exposed retained Store extent and full stable image, **not the complete Wasm runtime/capacity**. See [qualification](research/artifacts/2026-10-16-store-sessions-pools/qualification.md), [independent review](research/artifacts/2026-10-16-store-sessions-pools/review.md) and [source review](research/2026-10-16-store-next-optimization-review.md).

The accepted baseline was captured before edits. The final primary manifest's 355 source/config inputs match their frozen hashes, and three compiler-included README files are verified in the [supplemental source archive](research/artifacts/2026-10-16-store-sessions-pools/final-source-docs.json). Two generated qualification outputs were removed from an initially overbroad primary manifest, with the original preserved and all real input hashes unchanged. Per-cohort source and executed-Wasm guards also passed. The evidence index includes archive replay instructions. Pilots and rejected experiments remain separate research evidence. Mixed-record and mutation-gate apps are frozen optimization qualification fixtures, not additional canonical benchmark products; reproduction lives in their [mixed-record](research/artifacts/2026-10-16-store-sessions-pools/mixed-record/README.md) and [mutation-gate](research/artifacts/2026-10-16-store-sessions-pools/mutation-gates/README.md) READMEs.
