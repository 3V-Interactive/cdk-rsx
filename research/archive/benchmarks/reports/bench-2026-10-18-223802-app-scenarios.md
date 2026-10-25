# Typed application endpoint instructions

Compiled targets: rsx-retained `wasm64-unknown-unknown`; rsx-stable `wasm64-unknown-unknown`; rsx-heap `wasm64-unknown-unknown`; upstream-stable `wasm32-unknown-unknown`. Targets are checked against the observed artifact's parsed memory type, not inferred from its label.

Primary values are direct IC metered instruction totals after the original synchronous generated endpoint returns: decoding, business validation, collection work, reply and cleanup. The observer adds a small overhead/prepaid block tail; scheduler-only round overhead is outside the counter. These are not body timers or cycle conversions.

Controls use identical typed transfer, checkout and preview methods and shared business rules. Sizes: 100, 100,000; 3 trial(s) per case. Each value below is the mean across those trials. A single trial supplies no repeatability evidence; raw per-trial totals and summary min/max are retained.

One no-op precedes each measured interval and is never subtracted. The mixed trace contains three separate updates with no intervening observer/state query. Each distributed row contains 32 different endpoint inputs; fixed cases contain one call. The three trials repeat the same 32-input trace for reproducibility: they are not 96 independent inputs. Success, duplicate and rejection paths are separate workloads; rejected calls still count as calls.

## 100 accounts + 100 inventory + 10 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 876,832.25 | 1,085,662.53 | 663,258.06 | 1,088,405.53 |
| checkout-distributed32 | 926,395.97 | 1,162,617.03 | 681,165.91 | 1,350,503.41 |
| preview-distributed32 | 778,001.56 | 807,706.50 | 661,264.09 | 935,565.12 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 866,924 | 1,065,653 | 654,803 | 1,067,839 |
| transfer-duplicate | 748,067 | 835,775 | 652,874 | 712,097 |
| transfer-rejected | 757,283 | 855,618 | 651,780 | 815,653 |
| checkout-success | 919,117 | 1,145,415 | 675,950 | 1,321,920 |
| checkout-duplicate | 763,213 | 850,921 | 668,014 | 722,182 |
| checkout-rejected | 788,291 | 897,255 | 671,605 | 934,267 |
| preview-available | 781,471 | 811,246 | 665,091 | 931,553 |
| preview-missing | 781,015 | 810,186 | 664,649 | 930,438 |
| mixed-sequence | 2,566,151 | 3,020,954 | 1,995,341 | 3,366,144 |
| transfer-distributed32 | 28,058,632 | 34,741,201 | 21,224,258 | 34,828,977 |
| checkout-distributed32 | 29,644,671 | 37,203,745 | 21,797,309 | 43,216,109 |
| preview-distributed32 | 24,896,050 | 25,846,608 | 21,160,451 | 29,938,084 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 855,383.67 | 1,006,984.67 | 665,113.67 | 1,122,048 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 8,277,848 | 8,675,306 | 7,853,606 | 7,611,839 |
| transfer-duplicate | 8,040,134 | 8,215,550 | 7,849,748 | 7,256,097 |
| transfer-rejected | 8,058,566 | 8,255,236 | 7,847,560 | 7,359,653 |
| checkout-success | 8,402,234 | 8,854,830 | 7,915,900 | 7,885,920 |
| checkout-duplicate | 8,090,426 | 8,265,842 | 7,900,028 | 7,286,182 |
| checkout-rejected | 8,140,582 | 8,358,510 | 7,907,210 | 7,498,267 |
| preview-available | 8,124,942 | 8,184,492 | 7,892,182 | 7,493,553 |
| preview-missing | 8,124,030 | 8,182,372 | 7,891,298 | 7,492,438 |
| mixed-sequence | 24,802,302 | 25,711,908 | 23,660,682 | 23,036,144 |
| transfer-distributed32 | 265,525,264 | 278,890,402 | 251,856,516 | 244,236,977 |
| checkout-distributed32 | 269,337,342 | 284,455,490 | 253,642,618 | 253,264,109 |
| preview-distributed32 | 259,776,100 | 261,677,216 | 252,304,902 | 239,922,084 |


## 100,000 accounts + 100,000 inventory + 10,000 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 2,023,290.22 | 2,204,128.66 | 1,703,798.38 | 2,487,449.03 |
| checkout-distributed32 | 2,891,011.09 | 3,167,282.28 | 2,526,277.28 | 3,652,282.62 |
| preview-distributed32 | 1,923,150.28 | 847,500.72 | 2,176,351.94 | 2,699,909.50 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 2,006,326 | 1,910,581 | 1,304,306 | 2,221,927 |
| transfer-duplicate | 999,145 | 772,553 | 744,168 | 974,806 |
| transfer-rejected | 1,405,040 | 957,162 | 1,139,737 | 1,675,466 |
| checkout-success | 2,947,917 | 2,971,658 | 2,366,462 | 3,272,807 |
| checkout-duplicate | 1,017,702 | 791,110 | 762,715 | 985,872 |
| checkout-rejected | 1,916,435 | 1,008,218 | 1,959,903 | 2,470,839 |
| preview-available | 1,826,313 | 918,720 | 2,109,908 | 2,470,556 |
| preview-missing | 1,825,849 | 917,652 | 2,109,458 | 2,468,136 |
| mixed-sequence | 6,799,621 | 5,820,186 | 5,799,949 | 7,994,781 |
| transfer-distributed32 | 64,745,287 | 70,532,117 | 54,521,548 | 79,598,369 |
| checkout-distributed32 | 92,512,355 | 101,353,033 | 80,840,873 | 116,873,044 |
| preview-distributed32 | 61,540,809 | 27,120,023 | 69,643,262 | 86,397,104 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 2,266,540.33 | 1,940,062 | 1,933,316.33 | 2,664,927 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 10,556,652 | 10,365,162 | 9,152,612 | 8,765,927 |
| transfer-duplicate | 8,542,290 | 8,089,106 | 8,032,336 | 7,518,806 |
| transfer-rejected | 9,354,080 | 8,458,324 | 8,823,474 | 8,219,466 |
| checkout-success | 12,459,834 | 12,507,316 | 11,296,924 | 9,836,807 |
| checkout-duplicate | 8,599,404 | 8,146,220 | 8,089,430 | 7,549,872 |
| checkout-rejected | 10,396,870 | 8,580,436 | 10,483,806 | 9,034,839 |
| preview-available | 10,214,626 | 8,399,440 | 10,781,816 | 9,032,556 |
| preview-missing | 10,213,698 | 8,397,304 | 10,780,916 | 9,030,136 |
| mixed-sequence | 33,269,242 | 31,310,372 | 31,269,898 | 27,664,781 |
| transfer-distributed32 | 338,898,574 | 350,472,234 | 318,451,096 | 289,006,369 |
| checkout-distributed32 | 395,072,710 | 412,754,066 | 371,729,746 | 326,921,044 |
| preview-distributed32 | 333,065,618 | 264,224,046 | 349,270,524 | 296,381,104 |


## Memory, Wasm and no-op controls

| Control | Size | Accounts/inventory/receipts | Main capacity bytes | Stable capacity bytes | Configured main limit bytes |
|---|---|---|---|---|---|
| rsx-retained | 100 | 100/100/10 | 1,077,215,232 | 65,536 | 3,221,225,472 |
| rsx-stable | 100 | 100/100/10 | 1,077,215,232 | 1,376,256 | 3,221,225,472 |
| rsx-heap | 100 | 100/100/10 | 1,077,215,232 | 65,536 | 3,221,225,472 |
| upstream-stable | 100 | 100/100/10 | 1,245,184 | 25,231,360 | 3,221,225,472 |
| rsx-retained | 100,000 | 100,000/100,000/10,000 | 1,085,603,840 | 65,536 | 3,221,225,472 |
| rsx-stable | 100,000 | 100,000/100,000/10,000 | 1,077,215,232 | 16,056,320 | 3,221,225,472 |
| rsx-heap | 100,000 | 100,000/100,000/10,000 | 1,077,215,232 | 65,536 | 3,221,225,472 |
| upstream-stable | 100,000 | 100,000/100,000/10,000 | 1,245,184 | 25,231,360 | 3,221,225,472 |


Memory figures are committed IC capacities after population, not live payload bytes, host RAM, intra-call peaks or allocator headroom. RSX retained collections use Store-owned native memory; RSX stable uses stable collection storage; RSX heap uses ordinary BTreeMaps in its runtime arena. Upstream uses three stable BTreeMaps through its memory manager. Ordinary heap does not share the durable controls' upgrade guarantee; upgrades are not measured here.

| Control | Target | Original Wasm bytes | Observed Wasm bytes |
|---|---|---|---|
| rsx-retained | wasm64 | 891,673 | 892,117 |
| rsx-stable | wasm64 | 920,689 | 921,133 |
| rsx-heap | wasm64 | 823,511 | 823,955 |
| upstream-stable | wasm32 | 636,584 | 637,028 |


| No-op before transfer-success, instructions | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| 100 | 573,862 | 573,862 | 573,862 | 567,344 |
| 100,000 | 573,917 | 573,917 | 573,917 | 567,382 |


## Evidence

Audited 288 observer intervals and 2,568 actual measured updates. Exact observer call/sum deltas passed; duplicate, rejection and preview inspections preserve state. Business outcomes and inspected state match across controls. The runner checks every reply and expected post-state. Original Wasm body/import/data/layout preservation and exact input/output hashes passed for all four controls. No body-timer parity is claimed: these endpoints have no internal profiling timer.

The size-100 controls also passed all twelve scenarios against both original and observed artifacts: actions, outcomes, inspected state and memory matched exactly.

[Raw results](../../../../rrt/tmp/perf-round1/sdk-app-baseline/results.json.gz), [summary/min/max](../../../../rrt/tmp/perf-round1/sdk-app-baseline/summary.json), [audit](../../../../rrt/tmp/perf-round1/sdk-app-baseline/audit.json), [artifact identities](../../../../rrt/tmp/perf-round1/sdk-app-baseline/artifacts.json), and [measurement guide](../measurement.md). Source fingerprints match before build, after build and after execution. Re-audit historical results using their frozen source revision.
