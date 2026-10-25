# Typed application endpoint instructions

Compiled targets: rsx-retained `wasm64-unknown-unknown`; rsx-stable `wasm64-unknown-unknown`; rsx-heap `wasm64-unknown-unknown`; upstream-stable `wasm32-unknown-unknown`. Targets are checked against the observed artifact's parsed memory type, not inferred from its label.

Primary values are direct IC metered instruction totals after the original synchronous generated endpoint returns: decoding, business validation, collection work, reply and cleanup. The observer adds a small overhead/prepaid block tail; scheduler-only round overhead is outside the counter. These are not body timers or cycle conversions.

Controls use identical typed transfer, checkout and preview methods and shared business rules. Sizes: 100, 10,000, 100,000; 3 trial(s) per case. Each value below is the mean across those trials. A single trial supplies no repeatability evidence; raw per-trial totals and summary min/max are retained.

One no-op precedes each measured interval and is never subtracted. The mixed trace contains three separate updates with no intervening observer/state query. Each distributed row contains 32 different endpoint inputs; fixed cases contain one call. The three trials repeat the same 32-input trace for reproducibility: they are not 96 independent inputs. Success, duplicate and rejection paths are separate workloads; rejected calls still count as calls.

## 100 accounts + 100 inventory + 10 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,382,578.75 | 1,086,287.53 | 663,883.06 | 1,088,405.53 |
| checkout-distributed32 | 1,671,783.91 | 1,163,289.03 | 681,837.91 | 1,350,503.41 |
| preview-distributed32 | 1,088,505.56 | 808,362.50 | 661,918.09 | 935,565.12 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 1,266,972 | 1,066,278 | 655,428 | 1,067,839 |
| transfer-duplicate | 828,662 | 836,400 | 653,499 | 712,097 |
| transfer-rejected | 997,818 | 856,243 | 652,405 | 815,653 |
| checkout-success | 1,558,822 | 1,146,087 | 676,622 | 1,321,920 |
| checkout-duplicate | 843,855 | 851,593 | 668,686 | 722,182 |
| checkout-rejected | 1,188,813 | 897,927 | 672,277 | 934,267 |
| preview-available | 1,101,975 | 811,902 | 665,745 | 931,553 |
| preview-missing | 1,101,519 | 810,842 | 665,303 | 930,438 |
| mixed-sequence | 3,926,408 | 3,022,907 | 1,997,292 | 3,366,144 |
| transfer-distributed32 | 44,242,520 | 34,761,201 | 21,244,258 | 34,828,977 |
| checkout-distributed32 | 53,497,085 | 37,225,249 | 21,818,813 | 43,216,109 |
| preview-distributed32 | 34,832,178 | 25,867,600 | 21,181,379 | 29,938,084 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 1,308,802.67 | 1,007,635.67 | 665,764 | 1,122,048 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 9,077,944 | 8,676,556 | 7,854,856 | 7,611,839 |
| transfer-duplicate | 8,201,324 | 8,216,800 | 7,850,998 | 7,256,097 |
| transfer-rejected | 8,539,636 | 8,256,486 | 7,848,810 | 7,359,653 |
| checkout-success | 9,681,644 | 8,856,174 | 7,917,244 | 7,885,920 |
| checkout-duplicate | 8,251,710 | 8,267,186 | 7,901,372 | 7,286,182 |
| checkout-rejected | 8,941,626 | 8,359,854 | 7,908,554 | 7,498,267 |
| preview-available | 8,765,950 | 8,185,804 | 7,893,490 | 7,493,553 |
| preview-missing | 8,765,038 | 8,183,684 | 7,892,606 | 7,492,438 |
| mixed-sequence | 27,522,816 | 25,715,814 | 23,664,584 | 23,036,144 |
| transfer-distributed32 | 297,893,040 | 278,930,402 | 251,896,516 | 244,236,977 |
| checkout-distributed32 | 317,042,170 | 284,498,498 | 253,685,626 | 253,264,109 |
| preview-distributed32 | 279,648,356 | 261,719,200 | 252,346,758 | 239,922,084 |


## 10,000 accounts + 10,000 inventory + 1,000 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,693,283.03 | 1,906,915.12 | 1,235,548.34 | 1,540,213.81 |
| checkout-distributed32 | 2,182,156.88 | 2,576,768.66 | 1,644,609.06 | 2,166,111.34 |
| preview-distributed32 | 1,512,530.88 | 895,479.03 | 1,338,427.09 | 1,561,772.94 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 1,676,136 | 1,821,148 | 1,064,298 | 1,601,935 |
| transfer-duplicate | 999,771 | 768,718 | 744,404 | 725,197 |
| transfer-rejected | 1,325,095 | 953,039 | 899,665 | 1,181,410 |
| checkout-success | 2,209,582 | 2,721,504 | 1,804,323 | 2,240,143 |
| checkout-duplicate | 1,018,375 | 787,322 | 762,999 | 737,012 |
| checkout-rejected | 1,676,388 | 1,003,878 | 1,398,784 | 1,650,599 |
| preview-available | 1,586,037 | 914,360 | 1,468,761 | 1,650,305 |
| preview-missing | 1,585,573 | 913,292 | 1,468,311 | 1,647,896 |
| mixed-sequence | 5,490,981 | 5,476,239 | 4,355,271 | 5,450,247 |
| transfer-distributed32 | 54,185,057 | 61,021,284 | 39,537,547 | 49,286,842 |
| checkout-distributed32 | 69,829,020 | 82,456,597 | 52,627,490 | 69,315,563 |
| preview-distributed32 | 48,400,988 | 28,655,329 | 42,829,667 | 49,976,734 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 1,830,327 | 1,825,413 | 1,451,757 | 1,816,749 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 9,896,272 | 10,186,296 | 8,672,596 | 8,145,935 |
| transfer-duplicate | 8,543,542 | 8,081,436 | 8,032,808 | 7,269,197 |
| transfer-rejected | 9,194,190 | 8,450,078 | 8,343,330 | 7,725,410 |
| checkout-success | 10,983,164 | 12,007,008 | 10,172,646 | 8,804,143 |
| checkout-duplicate | 8,600,750 | 8,138,644 | 8,089,998 | 7,301,012 |
| checkout-rejected | 9,916,776 | 8,571,756 | 9,361,568 | 8,214,599 |
| preview-available | 9,734,074 | 8,390,720 | 9,499,522 | 8,212,305 |
| preview-missing | 9,733,146 | 8,388,584 | 9,498,622 | 8,209,896 |
| mixed-sequence | 30,651,962 | 30,622,478 | 28,380,542 | 25,120,247 |
| transfer-distributed32 | 317,778,114 | 331,450,568 | 288,483,094 | 258,694,842 |
| checkout-distributed32 | 349,706,040 | 374,961,194 | 315,302,980 | 279,363,563 |
| preview-distributed32 | 306,785,976 | 267,294,658 | 295,643,334 | 259,960,734 |


## 100,000 accounts + 100,000 inventory + 10,000 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,822,825.91 | 2,204,753.66 | 1,704,423.38 | 2,487,449.03 |
| checkout-distributed32 | 2,410,220.69 | 3,167,954.28 | 2,526,949.28 | 3,652,282.62 |
| preview-distributed32 | 1,681,160.28 | 848,156.72 | 2,177,005.94 | 2,699,909.50 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 2,005,839 | 1,911,206 | 1,304,931 | 2,221,927 |
| transfer-duplicate | 999,971 | 773,178 | 744,793 | 974,806 |
| transfer-rejected | 1,405,800 | 957,787 | 1,140,362 | 1,675,466 |
| checkout-success | 2,467,107 | 2,972,330 | 2,367,134 | 3,272,807 |
| checkout-duplicate | 1,018,575 | 791,782 | 763,387 | 985,872 |
| checkout-rejected | 1,677,185 | 1,008,890 | 1,960,575 | 2,470,839 |
| preview-available | 1,586,823 | 919,376 | 2,110,562 | 2,470,556 |
| preview-missing | 1,586,359 | 918,308 | 2,110,112 | 2,468,136 |
| mixed-sequence | 6,078,834 | 5,822,139 | 5,801,900 | 7,994,781 |
| transfer-distributed32 | 58,330,429 | 70,552,117 | 54,541,548 | 79,598,369 |
| checkout-distributed32 | 77,127,062 | 101,374,537 | 80,862,377 | 116,873,044 |
| preview-distributed32 | 53,797,129 | 27,141,015 | 69,664,190 | 86,397,104 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 2,026,278 | 1,940,713 | 1,933,966.67 | 2,664,927 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 10,555,678 | 10,366,412 | 9,153,862 | 8,765,927 |
| transfer-duplicate | 8,543,942 | 8,090,356 | 8,033,586 | 7,518,806 |
| transfer-rejected | 9,355,600 | 8,459,574 | 8,824,724 | 8,219,466 |
| checkout-success | 11,498,214 | 12,508,660 | 11,298,268 | 9,836,807 |
| checkout-duplicate | 8,601,150 | 8,147,564 | 8,090,774 | 7,549,872 |
| checkout-rejected | 9,918,370 | 8,581,780 | 10,485,150 | 9,034,839 |
| preview-available | 9,735,646 | 8,400,752 | 10,783,124 | 9,032,556 |
| preview-missing | 9,734,718 | 8,398,616 | 10,782,224 | 9,030,136 |
| mixed-sequence | 31,827,668 | 31,314,278 | 31,273,800 | 27,664,781 |
| transfer-distributed32 | 326,068,858 | 350,512,234 | 318,491,096 | 289,006,369 |
| checkout-distributed32 | 364,302,124 | 412,797,074 | 371,772,754 | 326,921,044 |
| preview-distributed32 | 317,578,258 | 264,266,030 | 349,312,380 | 296,381,104 |


## Memory, Wasm and no-op controls

| Control | Size | Accounts/inventory/receipts | Main capacity bytes | Stable capacity bytes | Configured main limit bytes |
|---|---|---|---|---|---|
| rsx-retained | 100 | 100/100/10 | 1,077,215,232 | 65,536 | 3,221,225,472 |
| rsx-stable | 100 | 100/100/10 | 1,077,215,232 | 1,376,256 | 3,221,225,472 |
| rsx-heap | 100 | 100/100/10 | 1,077,215,232 | 65,536 | 3,221,225,472 |
| upstream-stable | 100 | 100/100/10 | 1,245,184 | 25,231,360 | 3,221,225,472 |
| rsx-retained | 10,000 | 10,000/10,000/1,000 | 1,078,263,808 | 65,536 | 3,221,225,472 |
| rsx-stable | 10,000 | 10,000/10,000/1,000 | 1,077,215,232 | 2,424,832 | 3,221,225,472 |
| rsx-heap | 10,000 | 10,000/10,000/1,000 | 1,077,215,232 | 65,536 | 3,221,225,472 |
| upstream-stable | 10,000 | 10,000/10,000/1,000 | 1,245,184 | 25,231,360 | 3,221,225,472 |
| rsx-retained | 100,000 | 100,000/100,000/10,000 | 1,085,603,840 | 65,536 | 3,221,225,472 |
| rsx-stable | 100,000 | 100,000/100,000/10,000 | 1,077,215,232 | 16,056,320 | 3,221,225,472 |
| rsx-heap | 100,000 | 100,000/100,000/10,000 | 1,077,215,232 | 65,536 | 3,221,225,472 |
| upstream-stable | 100,000 | 100,000/100,000/10,000 | 1,245,184 | 25,231,360 | 3,221,225,472 |


Memory figures are committed IC capacities after population, not live payload bytes, host RAM, intra-call peaks or allocator headroom. RSX retained collections use Store-owned native memory; RSX stable uses stable collection storage; RSX heap uses ordinary BTreeMaps in its runtime arena. Upstream uses three stable BTreeMaps through its memory manager. Ordinary heap does not share the durable controls' upgrade guarantee; upgrades are not measured here.

| Control | Target | Original Wasm bytes | Observed Wasm bytes |
|---|---|---|---|
| rsx-retained | wasm64 | 891,170 | 891,614 |
| rsx-stable | wasm64 | 921,805 | 922,249 |
| rsx-heap | wasm64 | 824,633 | 825,077 |
| upstream-stable | wasm32 | 636,584 | 637,028 |


| No-op before transfer-success, instructions | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| 100 | 574,471 | 574,471 | 574,471 | 567,344 |
| 10,000 | 574,526 | 574,526 | 574,526 | 567,344 |
| 100,000 | 574,526 | 574,526 | 574,526 | 567,382 |


## Evidence

Audited 432 observer intervals and 3,852 actual measured updates. Exact observer call/sum deltas passed; duplicate, rejection and preview inspections preserve state. Business outcomes and inspected state match across controls. The runner checks every reply and expected post-state. Original Wasm body/import/data/layout preservation and exact input/output hashes passed for all four controls. No body-timer parity is claimed: these endpoints have no internal profiling timer.

The size-100 controls also passed all twelve scenarios against both original and observed artifacts: actions, outcomes, inspected state and memory matched exactly.

[Raw results](../../../../tmp/2026-10-18-runtime-heap-1g/application-split/results.json.gz), [summary/min/max](../../../../tmp/2026-10-18-runtime-heap-1g/application-split/summary.json), [audit](../../../../tmp/2026-10-18-runtime-heap-1g/application-split/audit.json), [artifact identities](../../../../tmp/2026-10-18-runtime-heap-1g/application-split/artifacts.json), and [measurement guide](../measurement.md). Source fingerprints match before build, after build and after execution. Re-audit historical results using their frozen source revision.
