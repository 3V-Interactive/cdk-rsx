# Store windows, private pools and mixed records — 16 October 2026

This pass cuts the instruction count of a full 100,000-entry Map predicate scan by **58–59%**, seeking and consuming 128 entries by **16–17%**, and **2,048 scalar writes sharing one scope beside an 8 KiB payload by 94–95%**. Deque/Queue construction uses **6.1% fewer instructions** and its 100,000-entry physical allocation falls **42.27%**. Exact-key Map hits and single inserts remain almost unchanged.

The results also expose substantial unfinished work. Queue still uses **9.49× mo:fast's construction instructions** and **95–201× for the measured single push/pop**. Reusing an emptied queue costs **80.57% more retained / 44.39% more stable** than the frozen baseline, despite allocating less physical space. Individual indexed reads can regress sharply even when their distribution mean improves. These cases remain in the tables.

The ordinary root-bound module API is unchanged. The implementation adds immutable-scope admission reuse, bounded read windows, reusable private sequence slabs, and compiled fixed-field prefixes for mixed records. Map's B+ tree algorithm is unchanged. Sequence index slots share a chunk allocation class only for compiled chunk sizes of 256–512 bytes; other profiles retain compact index slots. This bounded policy follows a rejected broad-affinity experiment that harmed wider values. Store format 8/object ABI 2 is a prototype format change: baseline and final are installed separately, without a compatibility reader or migration.

## Measurement scope

The baseline is a fresh build of source captured before implementation, not a historical substitute. Ordinary cases have three trials and verified outputs; mutations restore their prepared snapshots. The final accepted collection and matched mo:fast cohorts were executed afresh. Map and mixed-record measurements reuse previously executed results only after newly built final Wasms proved byte-identical; their original provenance remains unchanged in the [reuse proof](research/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/reuse-proof.json).

| Cohort | Baseline observations | Accepted observations | Scope |
| --- | ---: | ---: | --- |
| Populated Map | 552 | 552 | 100,000 existing records: sampled hits/misses/inserts, seeking and predicate find |
| Other collections | 846 | 846 | Eight structures, retained/stable, sizes 100/10,000/100,000 |
| Matched mo:fast | 432 | 432 | Rooted Map/Queue, same-server controls |
| Mixed records | 36 | 36 | 100/2,048 operations; six additional lifecycle checks per side |
| Expanded mutation gates | 60 | 60 | Ten shared logical cases, both placements |

These are **3,852 baseline/accepted observations**, including comparators. The expanded gate artifact also preserves 60 intermediate pre-affinity observations, making 3,912 if that phase is included. Build observations sum several update messages, so neither total is an IC-message count. A separate fresh 192-observation read-position diagnostic has one trial per position across three phases; 128 compare baseline with accepted production. Native diagnostics are a separate measurement domain.

Instruction figures use source-level `performance_counter(0)` intervals. Body includes scoped root access and finalization; request/reply encoding, verification and runtime work outside the counters are excluded. Inner-loop counters have separate boundaries. Neither interval measures complete charged message cost, elapsed time or cold host pages. Build rows sum message counters; point calls restore the same populated snapshot without per-index warmup.

The [complete tables](research/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/tables.md), [622-case CSV](research/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/all-cases.csv) and [comparison JSON](research/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/comparison.json) retain body/inner medians, ranges, memory and every measured regression. Negative percentages mean fewer instructions. Source archives, installed Wasms, runners and server hashes are in the [evidence index](research/artifacts/2026-10-16-store-sessions-pools/EVIDENCE.md).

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

The full missing-predicate scan still uses **2.66–2.69× mo:fast's instructions**. Seeking and consuming 128 entries at the three-quarter position uses about **one fifth** of mo:fast's matched interval. Median exact hits change by +0.05%; new-key inserts change by +0.15–0.25%. The upstream point controls remain lower than RSX in these medians. Their archived benchmark interface supplies point controls only; that is not a claim about the upstream library's range capabilities.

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

The 2,048-write batch uses 17.79× fewer retained and 21.01× fewer stable instructions. Scalar reads improve 1.72× and 6.83×; duplicate child-handle assignment improves 1.29× and 1.36×. These operations share one scope: **the fixture does not measure a single ordinary setter call**. All 8,192 payload bytes and neighboring fields are verified. Initial allocated space remains 36,352 bytes, with 16 physical allocations and five live resources. Variable-field replacement still repacks the full object.

## All collection builds

Body instructions per reported unit. Size means entries except Cell and Blob, where it means payload bytes. Cell build is one complete `set`, so its denominator is one; Blob build is divided by bytes written. Map rows come from the matched dense-key construction cohort.

| Structure | Size | Retained before → after / unit | Stable before → after / unit | Unit |
| --- | --- | --- | --- | --- |
| append-log | 100 | 7,277.4 → 7,167.1 (-1.52%) | 8,524.0 → 8,406.9 (-1.37%) | entry |
| append-log | 10,000 | 6,023.2 → 5,735.1 (-4.78%) | 5,977.1 → 5,691.6 (-4.78%) | entry |
| append-log | 100,000 | 6,439.5 → 6,048.3 (-6.08%) | 6,440.7 → 6,053.8 (-6.01%) | entry |
| blob | 100 | 5,708.4 → 5,720.0 (+0.20%) | 12,501.3 → 12,512.7 (+0.09%) | byte |
| blob | 10,000 | 58.1 → 58.3 (+0.20%) | 126.1 → 126.2 (+0.09%) | byte |
| blob | 100,000 | 34.2 → 34.3 (+0.18%) | 48.9 → 49.0 (+0.13%) | byte |
| cell | 100 | 192,987.0 → 193,297.0 (+0.16%) | 1,045,021.0 → 1,045,331.0 (+0.03%) | set |
| cell | 10,000 | 380,290.0 → 380,600.0 (+0.08%) | 1,057,489.0 → 1,057,799.0 (+0.03%) | set |
| cell | 100,000 | 909,520.0 → 909,830.0 (+0.03%) | 1,258,580.0 → 1,258,890.0 (+0.02%) | set |
| deque | 100 | 7,115.6 → 7,006.0 (-1.54%) | 8,363.2 → 8,246.8 (-1.39%) | entry |
| deque | 10,000 | 5,909.7 → 5,622.3 (-4.86%) | 5,860.3 → 5,575.5 (-4.86%) | entry |
| deque | 100,000 | 6,325.4 → 5,936.2 (-6.15%) | 6,324.2 → 5,938.0 (-6.11%) | entry |
| history-ring | 100 | 6,354.4 → 6,468.0 (+1.79%) | 7,601.0 → 7,707.8 (+1.40%) | entry |
| history-ring | 10,000 | 5,098.9 → 5,034.8 (-1.26%) | 5,052.8 → 4,991.3 (-1.22%) | entry |
| history-ring | 100,000 | 5,515.2 → 5,348.0 (-3.03%) | 5,516.4 → 5,353.5 (-2.95%) | entry |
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

## Committed memory after construction

All values are bytes. Allocated space includes physical headers and rounding. Capacity includes runtime and reservation. Neither is a transient peak or a measure of physical page faults. Full before/after capacity and resource counters remain in `comparison.json`.

| Structure | Size | Retained allocated before → after | Stable allocated before → after | Final retained Wasm / stable capacity | Final stable Wasm / stable capacity |
| --- | --- | --- | --- | --- | --- |
| append-log | 100 | 22,016 → 23,808 | 22,016 → 23,808 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| append-log | 10,000 | 185,856 → 118,016 | 185,856 → 118,016 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| append-log | 100,000 | 1,673,216 → 965,888 | 1,673,216 → 965,888 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| blob | 100 | 37,632 → 37,632 | 37,632 → 37,632 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| blob | 10,000 | 37,632 → 37,632 | 37,632 → 37,632 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| blob | 100,000 | 135,936 → 135,936 | 135,936 → 135,936 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| cell | 100 | 18,944 → 18,944 | 18,944 → 18,944 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| cell | 10,000 | 51,456 → 51,456 | 51,456 → 51,456 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| cell | 100,000 | 280,832 → 280,832 | 280,832 → 280,832 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| deque | 100 | 22,016 → 23,808 | 22,016 → 23,808 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| deque | 10,000 | 185,856 → 118,016 | 185,856 → 118,016 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| deque | 100,000 | 1,673,216 → 965,888 | 1,673,216 → 965,888 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| history-ring | 100 | 22,016 → 23,808 | 22,016 → 23,808 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| history-ring | 10,000 | 185,856 → 118,016 | 185,856 → 118,016 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
| history-ring | 100,000 | 1,673,216 → 965,888 | 1,673,216 → 965,888 | 17,891,328 / 65,536 | 17,891,328 / 1,114,112 |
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

Pool counters describe physical backing and logical live slots separately. Private-slot bytes are aligned live capacity; pool-reserved bytes include free capacity and overlap allocated bytes. Do not add these columns. The baseline did not expose pool counters; its missing values are N/A, not inferred zeroes.

| Structure | Size | Retained: physical blocks / live slots / slot bytes / pool reserved | Stable: physical blocks / live slots / slot bytes / pool reserved |
| --- | --- | --- | --- |
| append-log | 100 | 15 / 5 / 1,360 / 4,096 | 15 / 5 / 1,360 / 4,096 |
| append-log | 10,000 | 38 / 325 / 88,400 / 98,304 | 38 / 325 / 88,400 / 98,304 |
| append-log | 100,000 | 245 / 3,230 / 878,560 / 946,176 | 245 / 3,230 / 878,560 / 946,176 |
| deque | 100 | 15 / 5 / 1,360 / 4,096 | 15 / 5 / 1,360 / 4,096 |
| deque | 10,000 | 38 / 325 / 88,400 / 98,304 | 38 / 325 / 88,400 / 98,304 |
| deque | 100,000 | 245 / 3,230 / 878,560 / 946,176 | 245 / 3,230 / 878,560 / 946,176 |
| history-ring | 100 | 15 / 5 / 1,360 / 4,096 | 15 / 5 / 1,360 / 4,096 |
| history-ring | 10,000 | 38 / 325 / 88,400 / 98,304 | 38 / 325 / 88,400 / 98,304 |
| history-ring | 100,000 | 245 / 3,230 / 878,560 / 946,176 | 245 / 3,230 / 878,560 / 946,176 |

At 100,000 values the three sequence structures use **965,888 versus 1,673,216 physical allocated bytes (−42.27%)**. At 100 values they use **23,808 versus 22,016 bytes (+8.14%)**: the first slab still costs space. At 10,000 values they use 118,016 versus 185,856 bytes. The sequence's logical u64 payload is 800,000 bytes at the largest size; this is distinct from allocator and runtime reservations.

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
| queue | build | 625.8 | 6,325.4 → 5,936.2 (-6.15%) | 9.49× | 6,324.2 → 5,938.0 (-6.11%) | 9.49× |
| queue | pop-single | 1,720.0 | 184,301.0 → 184,415.0 (+0.06%) | 107.22× | 345,192.0 → 345,297.0 (+0.03%) | 200.75× |
| queue | pop32 | 575.5 | 12,950.5 → 12,695.4 (-1.97%) | 22.06× | 22,919.4 → 17,652.8 (-22.98%) | 30.67× |
| queue | pop64 | 556.9 | 8,863.8 → 8,590.5 (-3.08%) | 15.43× | 13,791.6 → 11,014.8 (-20.13%) | 19.78× |
| queue | push-single | 3,609.0 | 344,277.0 → 344,464.0 (+0.05%) | 95.45× | 504,013.0 → 504,190.0 (+0.04%) | 139.70× |
| queue | push32 | 622.3 | 25,884.0 → 20,637.5 (-20.27%) | 33.16× | 25,424.3 → 20,364.1 (-19.90%) | 32.72× |
| queue | push64 | 606.2 | 15,485.0 → 12,776.8 (-17.49%) | 21.08× | 20,261.1 → 14,988.3 (-26.02%) | 24.72× |

Committed capacity from those same 100,000-entry construction runs, in bytes. Empty capacity includes each runtime and its initial reservation; the delta is additional committed capacity. These counters do not expose Motoko live heap/GC occupancy or transient peaks and cannot establish live-memory efficiency.

| Structure | Implementation | Wasm empty → populated (increase) | Stable empty → populated (increase) |
| --- | --- | --- | --- |
| map | mofast | 5,308,416 → 28,311,552 (+23,003,136) | 0 → 0 (+0) |
| map | rsx-retained | 17,891,328 → 24,248,320 (+6,356,992) | 65,536 → 65,536 (+0) |
| map | rsx-stable | 17,891,328 → 17,891,328 (+0) | 65,536 → 7,471,104 (+7,405,568) |
| queue | mofast | 5,308,416 → 8,257,536 (+2,949,120) | 0 → 0 (+0) |
| queue | rsx-retained | 17,891,328 → 17,891,328 (+0) | 65,536 → 65,536 (+0) |
| queue | rsx-stable | 17,891,328 → 17,891,328 (+0) | 1,114,112 → 1,114,112 (+0) |

Queue construction improves 6.15% retained and 6.11% stable. Its 32-value push batch improves 20.27% and 19.90%, while single push/pop remains nearly flat. The substantial mo:fast gap therefore remains, especially when one operation pays an entire Store scope. These ratios compare actual public APIs and their different ownership guarantees, not isolated collection algorithms. Historical Set/Ring comparisons are not substituted for fresh matched measurements in this report.

## Same logical mutation gates on both Stores

Eight cases are the union of logical prefixes discovered within the bounded search (512 Map insertion probes, 512 sequence-push probes and 128 pop probes per binary; the 2,048-push ceiling was not reached) across the compared binaries; two additional cases explicitly test rotation and reuse after draining. Every binary replays every case. Body values are medians of three restored trials. Byte changes are net physical allocated-space changes, not allocator traffic or proof of a private B-tree split. A zero change may include slot allocation/reuse or equal allocation/free totals. Queue shares the Deque FIFO engine; roots contain both the Map and sequence.

The final sequence cases include positive net physical allocated-space growth. Net counters identify committed space changes, not the number of allocator actions or private structural events. Native pool tests separately qualify allocator correctness. No measured sequence case increased IC memory capacity; this does not qualify an IC `memory.grow` worst case.

| Structure | Logical case | Length before → after | Retained body before → after | Retained net bytes: before / after | Stable body before → after | Stable net bytes: before / after |
| --- | --- | --- | --- | --- | --- | --- |
| Map | map-insert-offset-0 | 100,000 → 100,001 | 1,214,082 → 1,216,036 (+0.16%) | +1,280 / +1,280 | 1,374,175 → 1,376,079 (+0.14%) | +1,280 / +1,280 |
| Map | map-insert-offset-1 | 100,001 → 100,002 | 790,640 → 791,571 (+0.12%) | +0 / +0 | 876,006 → 876,917 (+0.10%) | +0 / +0 |
| QueueDeque | sequence-drained-reuse | 0 → 1 | 198,228 → 357,941 (+80.57%) | +512 / +0 | 359,643 → 519,278 (+44.39%) | +512 / +0 |
| QueueDeque | sequence-pop-offset-0 | 256 → 255 | 190,554 → 270,815 (+42.12%) | +0 / +0 | 352,524 → 352,780 (+0.07%) | +0 / +0 |
| QueueDeque | sequence-pop-offset-15 | 241 → 240 | 367,344 → 361,773 (-1.52%) | -512 / +0 | 367,895 → 522,863 (+42.12%) | -512 / +0 |
| QueueDeque | sequence-push-offset-0 | 256 → 257 | 350,530 → 350,856 (+0.09%) | +0 / +0 | 512,422 → 512,738 (+0.06%) | +0 / +0 |
| QueueDeque | sequence-push-offset-144 | 400 → 401 | 360,862 → 369,770 (+2.47%) | +512 / +4,096 | 523,718 → 531,754 (+1.53%) | +512 / +4,096 |
| QueueDeque | sequence-push-offset-16 | 272 → 273 | 360,862 → 360,899 (+0.01%) | +512 / +0 | 523,718 → 521,820 (-0.36%) | +512 / +0 |
| QueueDeque | sequence-push-offset-176 | 432 → 433 | 363,092 → 360,899 (-0.60%) | +512 / +0 | 521,665 → 521,820 (+0.03%) | +512 / +0 |
| QueueDeque | sequence-rotate32 | 256 → 256 | 663,852 → 652,494 (-1.71%) | +0 / +0 | 812,868 → 801,684 (-1.38%) | +0 / +0 |

Expanded discovery now measures fresh sequence-slab allocation: accepted push 400→401 grows physical allocation by 4,096 bytes. The same logical union also includes the earlier pool's growth point at 432→433. Comparing each implementation's different growth position would not be a matched-workload speedup. The original eight-case/128-probe gate artifact remains historical evidence; this expanded ten-case cohort supersedes its coverage limitation.

The drained-reuse push regresses **198,228→357,941 retained (+80.57%)** and **359,643→519,278 stable (+44.39%)**, although net physical allocation changes from +512 bytes to zero. Specific single pops regress about **42.12%**. Allocator reuse and lower committed allocation therefore do not establish lower instruction cost. No measured gate increases committed Wasm or stable capacity, so an IC `memory.grow` worst case remains unmeasured.

## Single indexed reads across 16 positions

This is a separate exploratory distribution: one call per position, restored from the same populated snapshot, with no per-index warmup. It does not establish repeat-trial variance or cold CPU/OS caches. Original phase labels are preserved in the raw data; the selected candidate Wasm hashes are checked against the accepted final collection cohort. Each complete returned value and unchanged length/allocation are verified. Means and absolute medians describe distributions; median paired changes describe matched locations and can hide redistribution when used alone.

| Placement | Size | Mean body before → after | Median body before → after | Median paired change | Paired change range | Worst sampled index: before → after |
| --- | --- | --- | --- | --- | --- | --- |
| retained | 10,000 | 159,214.1 → 139,509.1 (-12.38%) | 179,014.5 → 139,313.5 | +0.17% | -44.43% … +0.31% | 0: 98,594 → 98,901 |
| stable | 10,000 | 140,050.1 → 140,341.1 (+0.21%) | 139,886.0 → 140,497.0 | +0.22% | -44.38% … +80.12% | 9,000: 100,210 → 180,497 |
| retained | 100,000 | 239,565.2 → 234,852.7 (-1.97%) | 259,788.0 → 220,071.0 | +0.13% | -30.69% … +23.63% | 99,000: 339,788 → 420,071 |
| stable | 100,000 | 155,318.7 → 140,602.2 (-9.48%) | 180,492.0 → 140,771.0 | +0.15% | -44.38% … +0.30% | 99,999: 99,579 → 99,882 |

Across the sampled positions, accepted mean instructions change by **−12.38% retained / +0.21% stable at 10,000 values**, and **−1.97% / −9.48% at 100,000**. Individual positions still regress: stable index 9,000 at size 10,000 rises 100,210→180,497 (+80.12%); retained index 99,000 at size 100,000 rises 339,788→420,071 (+23.63%). Affinity also redistributes cost relative to the intermediate implementation: retained 100k index 10,000 is +44.43% and stable 100k index 99,968 is +79.39%. Distribution means must not hide those individual costs.

Separate ordered native backing traces support address-region locality as an explanation, rather than measuring physical page faults. See the [pool-region diagnostic](research/2026-10-16-pool-region-diagnostic.md). This single-trial diagnostic qualifies locations, not variance or every possible access order.

## Regressions, profile limits and next work

Of the 282 standard collection body cases, **89 improve and 193 regress; 46 regress by more than 0.5%**. The largest standard-matrix regressions are RTree's 100,000-entry 32-read batch (**+3.32% retained / +3.25% stable**) and retained Cell replacement at 100 bytes (**+2.80%**). Ring's 100,000-value overwrite is now nearly flat (+0.10%/+0.04%), removing the intermediate candidate's 24.83%/22.36% regression. Small Ring construction still costs +1.79% retained. All 100,000-size operations and all >0.5% regression rows are in the complete tables; the mutation/rank diagnostics above deliberately expose larger cases outside that standard matrix.

The bounded allocation policy is not universally more local. Native six-profile checks cover 7/8/15/16-byte objects and fixed/variable-inline 64-byte values. Excluded 7/16/wide profiles preserve compact-policy allocation and ordered requests exactly. Eligible 8-byte objects save 4,352 bytes at 32,000 values; 15-byte objects cost 7,936 extra bytes (+1.28%). Their index-only 4 KiB region spread grows 3→30, while combined index/data 64 KiB unions stay unchanged. Those native tradeoffs remain explicit; u64 IC results do not establish performance for every value shape or wider/external payload.

Next work should reduce single-operation scope/publication and allocator metadata costs, including empty-queue reuse, while preserving the measured space reduction. Map full traversal remains a separate gap against mo:fast. Smaller/adaptive first slabs and actual memory-capacity growth need matched qualification before adopting another policy. The new mechanisms should remain shared Store/sequence machinery, with app composition unchanged.

## Native diagnostics and qualification

These native counts measure logical backing requests and host allocation requests, **not IC instructions, physical faults, peak live memory or bytes actually copied**. Both placements use `VecMemory`; the native System allocator is not the Wasm allocator. Store remains open between samples. The same ordinary root-bound fixture produced 40 verified matched rows.

| Native workload | Metric | Before | Accepted |
| --- | --- | ---: | ---: |
| Map consume 100,000 entries | Read requests | 122,418 | 26,898 |
| Map consume 100,000 entries | Allocation requests | 5,264 | 786 |
| Map consume 100,000 entries | Requested allocation bytes | 11,191,800 | 1,592,760 |
| Queue page across 128 values | Read requests | 142 | 19 |
| Queue push within an existing chunk | Reads / writes | 11 / 3 | 11 / 3 |
| Queue pop within an existing chunk | Reads / writes | 12 / 2 | 12 / 2 |
| First Queue chunk rollover | Read / write requests | 43 / 52 | 27 / 20 |
| First Queue chunk rollover | Written bytes | 1,464 | 776 |
| First Queue chunk rollover | Net physical allocated bytes | +1,024 | 0 |
| Log prune remaining 128 values | Written bytes | 2,531 | 440 |

The [accepted native evidence](research/artifacts/2026-10-16-store-sessions-pools/diagnostics/accepted-affinity/README.md) pins sources and explains sequencing. Zero physical net change can still allocate/reuse logical slots. Native access reductions do not erase the measured IC regressions.

All required qualification passed: **832 native test executions** across overlapping workspace/feature configurations (550 workspace, 278 no-derive, four Shop V1); 75 invalid static programs rejected and four valid controls accepted; three invalid Wasm programs rejected and one valid scoped program accepted. Three doctests remain intentionally ignored. Thirteen freshly built application/probe Wasms passed actual PocketIC installation, explicit root conversion, unchanged-contract upgrades, async/callback recovery, allocator reuse, large graphs/backlogs and sparse addresses above 4 GiB. The tested conversion completed with IC deterministic time slicing over three rounds, preserving queued-call isolation.

The new rollback probe covers mixed fixed/dynamic fields, duplicate child attachments and pooled sequences in both placements. Its byte comparison covers the entire exposed retained Store extent and full stable image, **not the complete Wasm runtime/capacity**. See [accepted qualification](research/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/qualification.md), [independent review](research/artifacts/2026-10-16-store-sessions-pools/review.md) and [source review](research/2026-10-16-store-next-optimization-review.md).

The accepted source archive pins 359 source/config/compiler inputs, including embedded README files; per-cohort source guards and installed-Wasm identities passed. Frozen baseline, intermediate candidates and rejected experiments remain separate immutable evidence. Mixed-record and mutation-gate applications are cohort-specific optimization qualification fixtures, not additional canonical benchmark products. Reproduction is documented in their [mixed-record](research/artifacts/2026-10-16-store-sessions-pools/mixed-record/README.md) and [accepted mutation-gate](research/artifacts/2026-10-16-store-sessions-pools/accepted-affinity/mutation-gates/README.md) READMEs and the evidence index.
