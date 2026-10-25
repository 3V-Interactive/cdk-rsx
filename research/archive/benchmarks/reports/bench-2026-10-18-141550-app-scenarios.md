# Typed application endpoint instructions

Primary values are direct IC metered instruction totals after the original synchronous generated endpoint returns: decoding, business validation, collection work, reply and cleanup. The observer adds a small overhead/prepaid block tail; scheduler-only round overhead is outside the counter. These are not body timers or cycle conversions.

Controls use identical typed transfer, checkout and preview methods and shared business rules. Sizes: 100, 10,000, 100,000; 3 trial(s) per case. Each value below is the mean across those trials. A single trial supplies no repeatability evidence; raw per-trial totals and summary min/max are retained.

One no-op precedes each measured interval and is never subtracted. The mixed trace contains three separate updates with no intervening observer/state query. Each distributed row contains 32 different endpoint inputs; fixed cases contain one call. The three trials repeat the same 32-input trace for reproducibility: they are not 96 independent inputs. Success, duplicate and rejection paths are separate workloads; rejected calls still count as calls.

At the largest population, retained has the lowest instruction totals for the distributed transfer and checkout; RSX stable leads for preview. Ordinary heap leads at size 100. These are complete calls through the measured SDKs, so differences include each runtime and its allocation history; they do not isolate the collection algorithms.

## 100 accounts + 100 inventory + 10 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,394,669.66 | 1,084,125.75 | 666,539.44 | 1,088,405.53 |
| checkout-distributed32 | 1,685,051.06 | 1,159,685.06 | 685,708.88 | 1,350,503.41 |
| preview-distributed32 | 1,096,771.50 | 809,486.59 | 662,182.72 | 935,565.12 |

One fixed input-permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 1,267,454 | 1,060,962 | 653,562 | 1,067,839 |
| transfer-duplicate | 837,008 | 835,288 | 652,465 | 712,097 |
| transfer-rejected | 999,298 | 853,432 | 650,569 | 815,653 |
| checkout-success | 1,558,170 | 1,141,440 | 673,658 | 1,321,920 |
| checkout-duplicate | 854,235 | 850,204 | 667,387 | 722,182 |
| checkout-rejected | 1,189,337 | 894,625 | 669,343 | 934,267 |
| preview-available | 1,098,874 | 808,789 | 661,897 | 931,553 |
| preview-missing | 1,098,410 | 807,721 | 661,447 | 930,438 |
| mixed-sequence | 3,948,964 | 3,012,583 | 1,996,897 | 3,366,144 |
| transfer-distributed32 | 44,629,429 | 34,692,024 | 21,329,262 | 34,828,977 |
| checkout-distributed32 | 53,921,634 | 37,109,922 | 21,942,684 | 43,216,109 |
| preview-distributed32 | 35,096,688 | 25,903,571 | 21,189,847 | 29,938,084 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 1,316,321.33 | 1,004,194.33 | 665,632.33 | 1,122,048 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 9,078,908 | 8,665,924 | 7,851,124 | 7,611,839 |
| transfer-duplicate | 8,218,016 | 8,214,576 | 7,848,930 | 7,256,097 |
| transfer-rejected | 8,542,596 | 8,250,864 | 7,845,138 | 7,359,653 |
| checkout-success | 9,680,340 | 8,846,880 | 7,911,316 | 7,885,920 |
| checkout-duplicate | 8,272,470 | 8,264,408 | 7,898,774 | 7,286,182 |
| checkout-rejected | 8,942,674 | 8,353,250 | 7,902,686 | 7,498,267 |
| preview-available | 8,759,748 | 8,179,578 | 7,885,794 | 7,493,553 |
| preview-missing | 8,758,820 | 8,177,442 | 7,884,894 | 7,492,438 |
| mixed-sequence | 27,567,928 | 25,695,166 | 23,663,794 | 23,036,144 |
| transfer-distributed32 | 298,666,858 | 278,792,048 | 252,066,524 | 244,236,977 |
| checkout-distributed32 | 317,891,268 | 284,267,844 | 253,933,368 | 253,264,109 |
| preview-distributed32 | 280,177,376 | 261,791,142 | 252,363,694 | 239,922,084 |


## 10,000 accounts + 10,000 inventory + 1,000 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,688,197.19 | 1,891,881.44 | 2,006,688.19 | 1,540,213.81 |
| checkout-distributed32 | 2,175,835.25 | 2,557,590.59 | 2,019,388.47 | 2,166,111.34 |
| preview-distributed32 | 1,508,034.16 | 880,474.59 | 2,033,737.66 | 1,561,772.94 |

One fixed input-permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 1,673,042 | 1,811,712 | 2,096,883 | 1,601,935 |
| transfer-duplicate | 996,731 | 758,583 | 1,939,181 | 725,197 |
| transfer-rejected | 1,321,184 | 944,556 | 2,091,657 | 1,181,410 |
| checkout-success | 2,205,926 | 2,710,201 | 2,116,597 | 2,240,143 |
| checkout-duplicate | 1,013,873 | 773,892 | 2,035,152 | 737,012 |
| checkout-rejected | 1,672,318 | 995,009 | 2,110,377 | 1,650,599 |
| preview-available | 1,582,240 | 909,574 | 2,100,189 | 1,650,305 |
| preview-missing | 1,581,776 | 908,506 | 2,099,735 | 1,647,896 |
| mixed-sequence | 5,478,944 | 5,437,783 | 6,176,983 | 5,450,247 |
| transfer-distributed32 | 54,022,310 | 60,540,206 | 64,214,022 | 49,286,842 |
| checkout-distributed32 | 69,626,728 | 81,842,899 | 64,620,431 | 69,315,563 |
| preview-distributed32 | 48,257,093 | 28,175,187 | 65,079,605 | 49,976,734 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 1,826,314.67 | 1,812,594.33 | 2,058,994.33 | 1,816,749 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 9,890,084 | 10,167,424 | 10,737,766 | 8,145,935 |
| transfer-duplicate | 8,537,462 | 8,061,166 | 10,422,362 | 7,269,197 |
| transfer-rejected | 9,186,368 | 8,433,112 | 10,727,314 | 7,725,410 |
| checkout-success | 10,975,852 | 11,984,402 | 10,797,194 | 8,804,143 |
| checkout-duplicate | 8,591,746 | 8,111,784 | 10,634,304 | 7,301,012 |
| checkout-rejected | 9,908,636 | 8,554,018 | 10,784,754 | 8,214,599 |
| preview-available | 9,726,480 | 8,381,148 | 10,762,378 | 8,212,305 |
| preview-missing | 9,725,552 | 8,379,012 | 10,761,470 | 8,209,896 |
| mixed-sequence | 30,627,888 | 30,545,566 | 32,023,966 | 25,120,247 |
| transfer-distributed32 | 317,452,620 | 330,488,412 | 337,836,044 | 258,694,842 |
| checkout-distributed32 | 349,301,456 | 373,733,798 | 339,288,862 | 279,363,563 |
| preview-distributed32 | 306,498,186 | 266,334,374 | 340,143,210 | 259,960,734 |


## 100,000 accounts + 100,000 inventory + 10,000 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,821,717.97 | 2,189,849.41 | 8,679,062.91 | 2,487,449.03 |
| checkout-distributed32 | 2,408,078.34 | 3,148,890.16 | 8,877,936.12 | 3,652,282.62 |
| preview-distributed32 | 1,678,105.78 | 833,152.28 | 7,175,316.28 | 2,699,909.50 |

One fixed input-permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 2,003,185 | 1,901,519 | 6,974,370 | 2,221,927 |
| transfer-duplicate | 998,430 | 763,043 | 7,136,758 | 974,806 |
| transfer-rejected | 1,401,824 | 949,304 | 6,969,259 | 1,675,466 |
| checkout-success | 2,463,065 | 2,961,007 | 7,714,726 | 3,272,807 |
| checkout-duplicate | 1,015,285 | 778,352 | 7,153,921 | 985,872 |
| checkout-rejected | 1,672,608 | 1,000,021 | 7,467,625 | 2,470,839 |
| preview-available | 1,583,903 | 914,590 | 6,260,087 | 2,470,556 |
| preview-missing | 1,582,592 | 913,522 | 6,259,637 | 2,468,136 |
| mixed-sequence | 6,072,052 | 5,783,412 | 22,251,896 | 7,994,781 |
| transfer-distributed32 | 58,294,975 | 70,075,181 | 277,730,013 | 79,598,369 |
| checkout-distributed32 | 77,058,507 | 100,764,485 | 284,093,956 | 116,873,044 |
| preview-distributed32 | 53,699,385 | 26,660,873 | 229,610,121 | 86,397,104 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 2,024,017.33 | 1,927,804 | 7,417,298.67 | 2,664,927 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 10,550,370 | 10,347,038 | 20,492,740 | 8,765,927 |
| transfer-duplicate | 8,540,860 | 8,070,086 | 20,817,516 | 7,518,806 |
| transfer-rejected | 9,347,648 | 8,442,608 | 20,482,518 | 8,219,466 |
| checkout-success | 11,490,130 | 12,486,014 | 21,993,452 | 9,836,807 |
| checkout-duplicate | 8,594,570 | 8,120,704 | 20,871,842 | 7,549,872 |
| checkout-rejected | 9,909,216 | 8,564,042 | 21,499,250 | 9,034,839 |
| preview-available | 9,729,806 | 8,391,180 | 19,082,174 | 9,032,556 |
| preview-missing | 9,727,184 | 8,389,044 | 19,081,274 | 9,030,136 |
| mixed-sequence | 31,814,104 | 31,236,824 | 64,173,792 | 27,664,781 |
| transfer-distributed32 | 325,997,950 | 349,558,362 | 764,868,026 | 289,006,369 |
| checkout-distributed32 | 364,165,014 | 411,576,970 | 778,235,912 | 326,921,044 |
| preview-distributed32 | 317,382,770 | 263,305,746 | 669,204,242 | 296,381,104 |


## Memory, Wasm and no-op controls

| Control | Size | Accounts/inventory/receipts | Main capacity bytes | Stable capacity bytes | Configured main limit bytes |
|---|---|---|---|---|---|
| rsx-retained | 100 | 100/100/10 | 18,153,472 | 65,536 | 3,221,225,472 |
| rsx-stable | 100 | 100/100/10 | 18,153,472 | 1,376,256 | 3,221,225,472 |
| rsx-heap | 100 | 100/100/10 | 18,153,472 | 65,536 | 3,221,225,472 |
| upstream-stable | 100 | 100/100/10 | 1,245,184 | 25,231,360 | 3,221,225,472 |
| rsx-retained | 10,000 | 10,000/10,000/1,000 | 19,202,048 | 65,536 | 3,221,225,472 |
| rsx-stable | 10,000 | 10,000/10,000/1,000 | 18,153,472 | 2,424,832 | 3,221,225,472 |
| rsx-heap | 10,000 | 10,000/10,000/1,000 | 18,153,472 | 65,536 | 3,221,225,472 |
| upstream-stable | 10,000 | 10,000/10,000/1,000 | 1,245,184 | 25,231,360 | 3,221,225,472 |
| rsx-retained | 100,000 | 100,000/100,000/10,000 | 26,542,080 | 65,536 | 3,221,225,472 |
| rsx-stable | 100,000 | 100,000/100,000/10,000 | 18,153,472 | 16,056,320 | 3,221,225,472 |
| rsx-heap | 100,000 | 100,000/100,000/10,000 | 18,153,472 | 65,536 | 3,221,225,472 |
| upstream-stable | 100,000 | 100,000/100,000/10,000 | 1,245,184 | 25,231,360 | 3,221,225,472 |


Memory figures are committed IC capacities after population, not live payload bytes, host RAM, intra-call peaks or allocator headroom. RSX retained collections use Store-owned native memory; RSX stable uses stable collection storage; RSX heap uses ordinary BTreeMaps in its runtime arena. Upstream uses three stable BTreeMaps through its memory manager. Ordinary heap does not share the durable controls' upgrade guarantee; upgrades are not measured here.

| Control | Target | Original Wasm bytes | Observed Wasm bytes |
|---|---|---|---|
| rsx-retained | wasm64 | 888,383 | 888,827 |
| rsx-stable | wasm64 | 919,366 | 919,810 |
| rsx-heap | wasm64 | 821,944 | 822,388 |
| upstream-stable | wasm32 | 638,504 | 638,948 |


| No-op before transfer-success, instructions | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| 100 | 572,442 | 573,218 | 573,633 | 567,344 |
| 10,000 | 572,867 | 572,892 | 1,371,974 | 567,344 |
| 100,000 | 573,149 | 572,892 | 2,491,966 | 567,382 |


RSX controls target wasm64; upstream targets wasm32. Their IC instruction-to-cycle pricing differs, so the cycle ranking can differ from the instruction ranking. Cycle debits above are observed independently, never converted into instructions. The growing heap no-op cost is part of this measured runtime/history and is not a fixed baseline to subtract.

## Evidence

Audited 432 observer intervals and 3,852 actual measured updates. Exact observer call/sum deltas passed; duplicate, rejection and preview inspections preserve state. Business outcomes and inspected state match across controls. The runner checks every reply and expected post-state. Original Wasm body/import/data/layout preservation and exact input/output hashes passed for all four controls. No body-timer parity is claimed: these endpoints have no internal profiling timer.

This is a bounded scalar application fixture, not a production ledger or authorization design. It tests selected success, duplicate, insufficient-balance and missing-item paths, not every possible domain error, trap rollback or upgrades.

The size-100 controls also passed all twelve scenarios against both original and observed artifacts: actions, outcomes, inspected state and memory matched exactly.

[Raw results](../../../experiments/2026-10-18-app-scenarios/final-2026-10-18-141700/results.json.gz), [summary/min/max](../../../experiments/2026-10-18-app-scenarios/final-2026-10-18-141700/summary.json), [audit](../../../experiments/2026-10-18-app-scenarios/final-2026-10-18-141700/audit.json), [artifact identities](../../../experiments/2026-10-18-app-scenarios/final-2026-10-18-141700/artifacts.json), [qualification and limitations](../../../experiments/2026-10-18-app-scenarios/qualification.md), and [measurement guide](../measurement.md). Source fingerprints match before build, after build and after execution. Re-audit historical results using their frozen source revision.
