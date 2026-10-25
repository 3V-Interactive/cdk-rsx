# Accepted comparison tables

Generated from the exact baseline and accepted final three-trial cohorts. Negative changes mean fewer instructions. Body counters include the scoped application access boundary; Candid and execution outside the counters are excluded. These are not complete message charges or latency measurements. `comparison.json` and `all-cases.csv` retain both body and inner intervals.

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

Pool counters describe physical backing and logical live slots separately. Private-slot bytes are aligned live capacity; pool-reserved bytes include free capacity and overlap allocated bytes. Do not add these columns. The baseline did not expose pool counters; its missing values are N/A, not inferred zeroes.

| Structure | Size | Retained: physical blocks / live slots / slot bytes / pool reserved | Stable: physical blocks / live slots / slot bytes / pool reserved |
| --- | --- | --- | --- |
| append-log | 100 | 17 / 5 / 1,344 / 8,192 | 17 / 5 / 1,344 / 8,192 |
| append-log | 10,000 | 39 / 325 / 88,208 / 98,304 | 39 / 325 / 88,208 / 98,304 |
| append-log | 100,000 | 246 / 3,230 / 876,896 / 946,176 | 246 / 3,230 / 876,896 / 946,176 |
| deque | 100 | 17 / 5 / 1,344 / 8,192 | 17 / 5 / 1,344 / 8,192 |
| deque | 10,000 | 39 / 325 / 88,208 / 98,304 | 39 / 325 / 88,208 / 98,304 |
| deque | 100,000 | 246 / 3,230 / 876,896 / 946,176 | 246 / 3,230 / 876,896 / 946,176 |
| history-ring | 100 | 17 / 5 / 1,344 / 8,192 | 17 / 5 / 1,344 / 8,192 |
| history-ring | 10,000 | 39 / 325 / 88,208 / 98,304 | 39 / 325 / 88,208 / 98,304 |
| history-ring | 100,000 | 246 / 3,230 / 876,896 / 946,176 | 246 / 3,230 / 876,896 / 946,176 |

## Other operations at size 100,000

Body instructions per reported operation/unit. These batches restore the same populated snapshot; all smaller-size cases remain in the complete machine-readable comparison.

| Structure | Operation | Batch / unit | Retained before → after / unit | Stable before → after / unit |
| --- | --- | --- | --- | --- |
| append-log | append | 32 insert | 26,112.4 → 25,966.7 (-0.56%) | 25,652.7 → 25,689.4 (+0.14%) |
| append-log | miss | 32 get | 3,908.4 → 3,919.7 (+0.29%) | 3,908.4 → 3,919.7 (+0.29%) |
| append-log | read | 32 get | 71,251.3 → 43,690.1 (-38.68%) | 31,064.3 → 23,495.1 (-24.37%) |
| append-log | read-single | 1 get | 259,824.0 → 340,111.0 (+30.90%) | 180,532.0 → 180,811.0 (+0.15%) |
| append-log | remove | 32 remove | 8,909.1 → 8,707.8 (-2.26%) | 18,893.1 → 13,689.1 (-27.54%) |
| append-log | scan | 32 entry | 3,496.5 → 3,213.7 (-8.09%) | 6,139.7 → 5,763.0 (-6.14%) |
| blob | read-prefix | 16,000 byte | 14.7 → 14.7 (+0.16%) | 14.8 → 14.8 (+0.16%) |
| blob | read-range | 32 range | 18,009.4 → 18,024.3 (+0.08%) | 20,798.2 → 20,813.2 (+0.07%) |
| cell | grow | 1 set | 1,639,214.0 → 1,639,697.0 (+0.03%) | 1,716,542.0 → 1,717,025.0 (+0.03%) |
| cell | read | 32 get | 125,496.4 → 125,507.8 (+0.01%) | 238,765.3 → 238,776.8 (+0.00%) |
| cell | replace | 32 set | 219,965.1 → 220,243.5 (+0.13%) | 219,914.9 → 220,183.3 (+0.12%) |
| cell | shrink | 1 set | 606,765.0 → 607,270.0 (+0.08%) | 607,727.0 → 608,222.0 (+0.08%) |
| deque | append | 32 insert | 25,884.0 → 25,741.2 (-0.55%) | 25,424.3 → 25,461.9 (+0.15%) |
| deque | miss | 32 get | 3,864.6 → 3,875.5 (+0.28%) | 3,864.6 → 3,875.5 (+0.28%) |
| deque | read | 32 get | 71,209.5 → 43,655.9 (-38.69%) | 31,018.5 → 23,460.9 (-24.36%) |
| deque | read-single | 1 get | 259,788.0 → 340,071.0 (+30.90%) | 180,492.0 → 180,771.0 (+0.15%) |
| deque | remove | 32 remove | 12,950.5 → 12,695.4 (-1.97%) | 22,919.4 → 17,652.8 (-22.98%) |
| deque | scan | 32 entry | 3,480.5 → 3,250.2 (-6.62%) | 6,119.7 → 5,798.8 (-5.24%) |
| history-ring | miss | 32 get | 3,878.4 → 3,889.7 (+0.29%) | 3,878.4 → 3,889.7 (+0.29%) |
| history-ring | overwrite | 32 insert | 20,634.1 → 25,758.2 (+24.83%) | 22,832.7 → 27,938.5 (+22.36%) |
| history-ring | read | 32 get | 71,227.3 → 43,666.1 (-38.69%) | 31,040.3 → 23,471.1 (-24.39%) |
| history-ring | read-single | 1 get | 259,800.0 → 340,087.0 (+30.90%) | 180,508.0 → 180,787.0 (+0.15%) |
| history-ring | scan | 32 entry | 3,495.9 → 3,232.9 (-7.52%) | 6,139.1 → 5,782.2 (-5.81%) |
| node-store | append | 32 insert | 177,088.3 → 179,424.4 (+1.32%) | 185,287.0 → 188,270.6 (+1.61%) |
| node-store | read | 32 get | 263,974.1 → 264,020.0 (+0.02%) | 268,446.7 → 268,502.0 (+0.02%) |
| node-store | read-single | 1 get | 449,612.0 → 450,132.0 (+0.12%) | 455,443.0 → 455,532.0 (+0.02%) |
| node-store | remove | 32 remove | 1,114,170.3 → 1,119,860.2 (+0.51%) | 1,128,840.6 → 1,132,601.4 (+0.33%) |
| node-store | replace | 32 edit | 527,071.9 → 526,538.9 (-0.10%) | 537,512.4 → 537,578.3 (+0.01%) |
| node-store | scan | 32 entry | 17,447.6 → 15,685.2 (-10.10%) | 20,313.5 → 18,589.7 (-8.49%) |
| rtree | append | 32 insert | 148,314.2 → 150,334.8 (+1.36%) | 145,709.8 → 147,660.5 (+1.34%) |
| rtree | miss | 32 get | 44,536.5 → 44,549.9 (+0.03%) | 42,477.1 → 42,490.5 (+0.03%) |
| rtree | read | 32 get | 893,921.7 → 923,610.2 (+3.32%) | 914,632.2 → 944,320.8 (+3.25%) |
| rtree | read-single | 1 get | 3,007,458.0 → 3,008,272.0 (+0.03%) | 3,111,185.0 → 3,111,999.0 (+0.03%) |
| rtree | remove | 32 remove | 858,711.9 → 861,691.2 (+0.35%) | 864,889.7 → 867,769.7 (+0.33%) |
| set | append | 32 insert | 131,654.1 → 131,988.3 (+0.25%) | 136,288.8 → 136,611.8 (+0.24%) |
| set | miss | 32 get | 49,957.5 → 49,970.4 (+0.03%) | 46,643.4 → 46,656.3 (+0.03%) |
| set | read | 32 get | 144,652.3 → 144,699.7 (+0.03%) | 151,072.5 → 151,119.9 (+0.03%) |
| set | read-single | 1 get | 446,483.0 → 446,897.0 (+0.09%) | 532,284.0 → 532,698.0 (+0.08%) |
| set | remove | 32 remove | 443,645.8 → 444,772.3 (+0.25%) | 454,014.5 → 455,100.8 (+0.24%) |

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

## Every body regression above 0.5%

No regression is removed from the complete CSV/JSON. Inner-loop percentages use their own smaller intervals and can be larger than body percentages.

| Cohort | Case | Before body | After body | Body change | Inner change |
| --- | --- | --- | --- | --- | --- |
| collections | deque-stable / 10000 / read-single / 1 | 100,210 | 180,497 | +80.12% | +1102.73% |
| collections | history-ring-stable / 10000 / read-single / 1 | 100,226 | 180,513 | +80.11% | +1100.30% |
| collections | append-log-stable / 10000 / read-single / 1 | 100,250 | 180,537 | +80.09% | +1096.69% |
| collections | history-ring-retained / 100000 / read-single / 1 | 259,800 | 340,087 | +30.90% | +47.93% |
| collections | deque-retained / 100000 / read-single / 1 | 259,788 | 340,071 | +30.90% | +47.94% |
| collections | append-log-retained / 100000 / read-single / 1 | 259,824 | 340,111 | +30.90% | +47.93% |
| collections | history-ring-retained / 100000 / overwrite / 32 | 660,290 | 824,264 | +24.83% | +29.07% |
| collections | history-ring-stable / 100000 / overwrite / 32 | 730,645 | 894,032 | +22.36% | +25.76% |
| collections | history-ring-retained / 100 / build / 100 | 635,442 | 673,887 | +6.05% | +7.05% |
| collections | history-ring-stable / 100 / build / 100 | 760,103 | 797,469 | +4.92% | +5.55% |
| collections | rtree-retained / 100000 / read / 32 | 28,605,494 | 29,555,526 | +3.32% | +3.33% |
| collections | rtree-stable / 100000 / read / 32 | 29,268,232 | 30,218,264 | +3.25% | +3.26% |
| collections | cell-retained / 100 / replace / 32 | 317,935 | 326,843 | +2.80% | +3.97% |
| collections | rtree-retained / 100 / remove / 32 | 1,514,173 | 1,549,427 | +2.33% | +2.48% |
| collections | append-log-retained / 100 / build / 100 | 727,737 | 743,792 | +2.21% | +2.47% |
| collections | rtree-retained / 10000 / read / 32 | 7,252,666 | 7,406,078 | +2.12% | +2.14% |
| collections | deque-retained / 100 / build / 100 | 711,564 | 726,584 | +2.11% | +2.36% |
| matched | queue / rsx-retained / 100 / build / 100 | 711,564 | 726,584 | +2.11% | +2.36% |
| collections | rtree-stable / 10000 / read / 32 | 7,686,417 | 7,839,829 | +2.00% | +2.02% |
| collections | rtree-stable / 100 / remove / 32 | 1,730,074 | 1,764,137 | +1.97% | +2.08% |
| collections | rtree-retained / 100 / build / 100 | 3,728,849 | 3,799,734 | +1.90% | +1.95% |
| collections | cell-stable / 100 / replace / 32 | 475,874 | 484,462 | +1.80% | +2.23% |
| collections | append-log-stable / 100 / build / 100 | 852,398 | 867,374 | +1.76% | +1.90% |
| collections | deque-stable / 100 / build / 100 | 836,322 | 850,528 | +1.70% | +1.85% |
| matched | queue / rsx-stable / 100 / build / 100 | 836,322 | 850,528 | +1.70% | +1.85% |
| collections | rtree-retained / 100 / append / 32 | 1,713,304 | 1,741,596 | +1.65% | +1.74% |
| collections | node-store-stable / 100000 / append / 32 | 5,929,184 | 6,024,659 | +1.61% | +1.64% |
| collections | rtree-retained / 10000 / build / 10000 | 933,873,919 | 948,025,834 | +1.52% | +1.52% |
| collections | rtree-stable / 100 / build / 100 | 4,618,538 | 4,687,003 | +1.48% | +1.51% |
| collections | rtree-retained / 10000 / append / 32 | 3,856,310 | 3,911,878 | +1.44% | +1.48% |
| collections | rtree-stable / 100 / append / 32 | 1,915,656 | 1,942,988 | +1.43% | +1.50% |
| collections | rtree-retained / 100000 / append / 32 | 4,746,053 | 4,810,713 | +1.36% | +1.39% |
| collections | node-store-stable / 10000 / remove / 32 | 18,924,985 | 19,180,219 | +1.35% | +1.36% |
| collections | rtree-stable / 10000 / append / 32 | 3,995,826 | 4,049,474 | +1.34% | +1.37% |
| collections | rtree-stable / 100000 / append / 32 | 4,662,715 | 4,725,135 | +1.34% | +1.36% |
| collections | node-store-retained / 100000 / append / 32 | 5,666,826 | 5,741,580 | +1.32% | +1.34% |
| matched | map / rsx-retained / 10000 / append32 / 32 | 5,091,835 | 5,156,996 | +1.28% | +1.30% |
| collections | rtree-stable / 10000 / build / 10000 | 949,638,928 | 961,697,580 | +1.27% | +1.27% |
| collections | node-store-retained / 100 / append / 32 | 3,099,712 | 3,137,759 | +1.23% | +1.26% |
| collections | rtree-retained / 100000 / build / 100000 | 15,078,376,927 | 15,262,561,719 | +1.22% | +1.22% |
| collections | rtree-stable / 100000 / build / 100000 | 15,235,608,102 | 15,404,069,076 | +1.11% | +1.11% |
| collections | history-ring-retained / 100 / overwrite / 32 | 335,813 | 339,332 | +1.05% | +1.42% |
| collections | rtree-retained / 10000 / remove / 32 | 7,912,403 | 7,993,407 | +1.02% | +1.04% |
| collections | rtree-stable / 10000 / remove / 32 | 8,071,311 | 8,149,556 | +0.97% | +0.98% |
| collections | node-store-stable / 100 / append / 32 | 3,148,582 | 3,177,368 | +0.91% | +0.94% |
| matched | queue / rsx-retained / 10000 / push-single / 1 | 354,977 | 358,181 | +0.90% | +1.19% |
| collections | history-ring-retained / 10000 / overwrite / 32 | 499,220 | 503,442 | +0.85% | +1.02% |
| collections | node-store-retained / 100 / remove / 32 | 4,944,554 | 4,985,163 | +0.82% | +0.84% |
| collections | node-store-retained / 10000 / replace / 32 | 7,861,361 | 7,925,378 | +0.81% | +0.83% |
| matched | map / rsx-retained / 100 / build / 100 | 7,652,689 | 7,713,789 | +0.80% | +0.81% |
| collections | cell-retained / 10000 / replace / 32 | 1,117,297 | 1,126,205 | +0.80% | +0.86% |
| matched | map / rsx-retained / 100 / remove32 / 32 | 4,083,185 | 4,115,091 | +0.78% | +0.80% |
| matched | map / rsx-retained / 10000 / build / 10000 | 1,292,581,081 | 1,302,655,365 | +0.78% | +0.78% |
| collections | cell-stable / 10000 / replace / 32 | 1,115,692 | 1,124,280 | +0.77% | +0.83% |
| collections | node-store-retained / 100 / build / 100 | 8,219,685 | 8,282,471 | +0.76% | +0.77% |
| collections | set-retained / 100 / remove / 32 | 3,788,839 | 3,816,735 | +0.74% | +0.75% |
| collections | node-store-stable / 100 / remove / 32 | 5,152,835 | 5,190,088 | +0.72% | +0.73% |
| matched | map / rsx-retained / 100 / append32 / 32 | 2,824,976 | 2,845,292 | +0.72% | +0.74% |
| collections | node-store-stable / 10000 / build / 10000 | 1,348,281,536 | 1,357,952,132 | +0.72% | +0.72% |
| matched | map / rsx-stable / 100 / remove32 / 32 | 4,298,093 | 4,328,865 | +0.72% | +0.73% |
| matched | map / rsx-retained / 100 / replace32 / 32 | 2,500,890 | 2,518,766 | +0.71% | +0.74% |
| matched | map / rsx-stable / 100 / build / 100 | 8,435,919 | 8,494,891 | +0.70% | +0.71% |
| collections | node-store-retained / 100 / replace / 32 | 2,695,048 | 2,713,387 | +0.68% | +0.70% |
| collections | node-store-stable / 100 / build / 100 | 9,088,094 | 9,148,728 | +0.67% | +0.67% |
| matched | map / rsx-stable / 100 / append32 / 32 | 2,942,288 | 2,961,910 | +0.67% | +0.69% |
| collections | set-stable / 100 / remove / 32 | 4,089,667 | 4,116,589 | +0.66% | +0.67% |
| matched | map / rsx-stable / 100 / replace32 / 32 | 2,663,228 | 2,680,464 | +0.65% | +0.67% |
| collections | node-store-stable / 10000 / replace / 32 | 8,255,532 | 8,308,574 | +0.64% | +0.65% |
| collections | set-retained / 100 / build / 100 | 5,047,566 | 5,079,332 | +0.63% | +0.64% |
| collections | node-store-retained / 10000 / remove / 32 | 18,826,936 | 18,945,202 | +0.63% | +0.63% |
| collections | set-retained / 100 / append / 32 | 1,914,491 | 1,925,051 | +0.55% | +0.57% |
| matched | map / rsx-stable / 10000 / remove32 / 32 | 9,014,196 | 9,063,116 | +0.54% | +0.55% |
| collections | node-store-retained / 100000 / remove / 32 | 35,653,450 | 35,835,525 | +0.51% | +0.51% |
| matched | map / rsx-retained / 100000 / get-distinct64 / 64 | 9,014,324 | 9,060,255 | +0.51% | +0.51% |
| collections | set-stable / 100 / build / 100 | 6,050,115 | 6,080,791 | +0.51% | +0.51% |
