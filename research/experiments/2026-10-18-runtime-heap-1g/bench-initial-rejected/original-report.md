# Typed application endpoint instructions

Compiled targets: rsx-retained `wasm64-unknown-unknown`; rsx-stable `wasm64-unknown-unknown`; rsx-heap `wasm64-unknown-unknown`; upstream-stable `wasm32-unknown-unknown`. Targets are checked against the observed artifact's parsed memory type, not inferred from its label.

Primary values are direct IC metered instruction totals after the original synchronous generated endpoint returns: decoding, business validation, collection work, reply and cleanup. The observer adds a small overhead/prepaid block tail; scheduler-only round overhead is outside the counter. These are not body timers or cycle conversions.

Controls use identical typed transfer, checkout and preview methods and shared business rules. Sizes: 100, 10,000, 100,000; 3 trial(s) per case. Each value below is the mean across those trials. A single trial supplies no repeatability evidence; raw per-trial totals and summary min/max are retained.

One no-op precedes each measured interval and is never subtracted. The mixed trace contains three separate updates with no intervening observer/state query. Each distributed row contains 32 different endpoint inputs; fixed cases contain one call. The three trials repeat the same 32-input trace for reproducibility: they are not 96 independent inputs. Success, duplicate and rejection paths are separate workloads; rejected calls still count as calls.

## 100 accounts + 100 inventory + 10 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,382,374.16 | 1,246,983.09 | 701,417.12 | 1,088,405.53 |
| checkout-distributed32 | 1,671,474.31 | 1,323,879.59 | 719,358.97 | 1,350,503.41 |
| preview-distributed32 | 1,088,409.84 | 968,792.78 | 902,417.38 | 935,565.12 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 1,266,756 | 1,226,875 | 655,396 | 1,067,839 |
| transfer-duplicate | 828,596 | 997,147 | 653,479 | 712,097 |
| transfer-rejected | 997,741 | 1,016,979 | 652,374 | 815,653 |
| checkout-success | 1,558,501 | 1,306,579 | 676,577 | 1,321,920 |
| checkout-duplicate | 843,776 | 1,012,327 | 668,653 | 722,182 |
| checkout-rejected | 1,188,723 | 1,058,650 | 672,233 | 934,267 |
| preview-available | 1,101,888 | 972,341 | 906,253 | 931,553 |
| preview-missing | 1,101,432 | 971,281 | 905,811 | 930,438 |
| mixed-sequence | 3,925,784 | 3,504,435 | 2,478,283 | 3,366,144 |
| transfer-distributed32 | 44,235,973 | 39,903,459 | 22,445,348 | 34,828,977 |
| checkout-distributed32 | 53,487,178 | 42,364,147 | 23,019,487 | 43,216,109 |
| preview-distributed32 | 34,829,115 | 31,001,369 | 28,877,356 | 29,938,084 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 1,308,594.67 | 1,168,145 | 826,094.33 | 1,122,048 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 9,077,512 | 8,997,750 | 7,854,792 | 7,611,839 |
| transfer-duplicate | 8,201,192 | 8,538,294 | 7,850,958 | 7,256,097 |
| transfer-rejected | 8,539,482 | 8,577,958 | 7,848,748 | 7,359,653 |
| checkout-success | 9,681,002 | 9,177,158 | 7,917,154 | 7,885,920 |
| checkout-duplicate | 8,251,552 | 8,588,654 | 7,901,306 | 7,286,182 |
| checkout-rejected | 8,941,446 | 8,681,300 | 7,908,466 | 7,498,267 |
| preview-available | 8,765,776 | 8,506,682 | 8,374,506 | 7,493,553 |
| preview-missing | 8,764,864 | 8,504,562 | 8,373,622 | 7,492,438 |
| mixed-sequence | 27,521,568 | 26,678,870 | 24,626,566 | 23,036,144 |
| transfer-distributed32 | 297,879,946 | 289,214,918 | 254,298,696 | 244,236,977 |
| checkout-distributed32 | 317,022,356 | 294,776,294 | 256,086,974 | 253,264,109 |
| preview-distributed32 | 279,642,230 | 271,986,738 | 267,738,712 | 239,922,084 |


## 10,000 accounts + 10,000 inventory + 1,000 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,693,080.97 | 2,067,730.38 | 1,273,082.78 | 1,540,213.81 |
| checkout-distributed32 | 2,181,849.81 | 2,737,478.91 | 1,682,130.50 | 2,166,111.34 |
| preview-distributed32 | 1,512,434.66 | 1,055,908.81 | 1,578,925.88 | 1,561,772.94 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 1,675,932 | 1,981,757 | 1,304,558 | 1,601,935 |
| transfer-duplicate | 999,705 | 929,465 | 744,384 | 725,197 |
| transfer-rejected | 1,325,024 | 1,113,781 | 899,640 | 1,181,410 |
| checkout-success | 2,209,273 | 2,882,008 | 2,044,570 | 2,240,143 |
| checkout-duplicate | 1,018,296 | 948,056 | 762,966 | 737,012 |
| checkout-rejected | 1,676,304 | 1,164,607 | 1,398,746 | 1,650,599 |
| preview-available | 1,585,934 | 1,074,783 | 1,709,253 | 1,650,305 |
| preview-missing | 1,585,470 | 1,073,715 | 1,708,803 | 1,647,896 |
| mixed-sequence | 5,490,382 | 5,957,792 | 4,836,007 | 5,450,247 |
| transfer-distributed32 | 54,178,591 | 66,167,372 | 40,738,649 | 49,286,842 |
| checkout-distributed32 | 69,819,194 | 87,599,325 | 53,828,176 | 69,315,563 |
| preview-distributed32 | 48,397,909 | 33,789,082 | 50,525,628 | 49,976,734 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 1,830,127.33 | 1,985,930.67 | 1,612,002.33 | 1,816,749 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 9,895,864 | 10,507,514 | 9,153,116 | 8,145,935 |
| transfer-duplicate | 8,543,410 | 8,402,930 | 8,032,768 | 7,269,197 |
| transfer-rejected | 9,194,048 | 8,771,562 | 8,343,280 | 7,725,410 |
| checkout-success | 10,982,546 | 12,328,016 | 10,653,140 | 8,804,143 |
| checkout-duplicate | 8,600,592 | 8,460,112 | 8,089,932 | 7,301,012 |
| checkout-rejected | 9,916,608 | 8,893,214 | 9,361,492 | 8,214,599 |
| preview-available | 9,733,868 | 8,711,566 | 9,980,506 | 8,212,305 |
| preview-missing | 9,732,940 | 8,709,430 | 9,979,606 | 8,209,896 |
| mixed-sequence | 30,650,764 | 31,585,584 | 29,342,014 | 25,120,247 |
| transfer-distributed32 | 317,765,182 | 341,742,744 | 290,885,298 | 258,694,842 |
| checkout-distributed32 | 349,686,388 | 385,246,650 | 317,704,352 | 279,363,563 |
| preview-distributed32 | 306,779,818 | 277,562,164 | 311,035,256 | 259,960,734 |


## 100,000 accounts + 100,000 inventory + 10,000 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,983,721.84 | 2,365,584.09 | 1,741,957.81 | 2,487,449.03 |
| checkout-distributed32 | 2,572,109.62 | 3,328,679.72 | 2,564,470.72 | 3,652,282.62 |
| preview-distributed32 | 1,681,064.06 | 1,008,586.50 | 2,417,504.72 | 2,699,909.50 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 2,166,733 | 2,071,815 | 1,304,911 | 2,221,927 |
| transfer-duplicate | 999,905 | 933,925 | 744,773 | 974,806 |
| transfer-rejected | 1,405,729 | 1,118,529 | 1,140,337 | 1,675,466 |
| checkout-success | 2,628,994 | 3,132,834 | 2,367,101 | 3,272,807 |
| checkout-duplicate | 1,018,496 | 952,516 | 763,354 | 985,872 |
| checkout-rejected | 1,677,101 | 1,169,619 | 1,960,537 | 2,470,839 |
| preview-available | 1,586,720 | 1,079,799 | 2,351,054 | 2,470,556 |
| preview-missing | 1,586,256 | 1,078,731 | 2,350,604 | 2,468,136 |
| mixed-sequence | 6,401,529 | 6,303,692 | 6,042,356 | 7,994,781 |
| transfer-distributed32 | 63,479,099 | 75,698,691 | 55,742,650 | 79,598,369 |
| checkout-distributed32 | 82,307,508 | 106,517,751 | 82,063,063 | 116,873,044 |
| preview-distributed32 | 53,794,050 | 32,274,768 | 77,360,151 | 86,397,104 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 2,133,843 | 2,101,230.67 | 2,014,118.67 | 2,664,927 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 10,877,466 | 10,687,630 | 9,153,822 | 8,765,927 |
| transfer-duplicate | 8,543,810 | 8,411,850 | 8,033,546 | 7,518,806 |
| transfer-rejected | 9,355,458 | 8,781,058 | 8,824,674 | 8,219,466 |
| checkout-success | 11,821,988 | 12,829,668 | 11,298,202 | 9,836,807 |
| checkout-duplicate | 8,600,992 | 8,469,032 | 8,090,708 | 7,549,872 |
| checkout-rejected | 9,918,202 | 8,903,238 | 10,485,074 | 9,034,839 |
| preview-available | 9,735,440 | 8,721,598 | 11,264,108 | 9,032,556 |
| preview-missing | 9,734,512 | 8,719,462 | 11,263,208 | 9,030,136 |
| mixed-sequence | 32,473,058 | 32,277,384 | 31,754,712 | 27,664,781 |
| transfer-distributed32 | 336,366,198 | 360,805,382 | 320,893,300 | 289,006,369 |
| checkout-distributed32 | 374,663,016 | 423,083,502 | 374,174,126 | 326,921,044 |
| preview-distributed32 | 317,572,100 | 274,533,536 | 364,704,302 | 296,381,104 |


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
| rsx-retained | wasm64 | 889,167 | 889,611 |
| rsx-stable | wasm64 | 919,930 | 920,374 |
| rsx-heap | wasm64 | 822,758 | 823,202 |
| upstream-stable | wasm32 | 636,584 | 637,028 |


| No-op before transfer-success, instructions | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| 100 | 574,463 | 574,463 | 574,463 | 567,344 |
| 10,000 | 574,518 | 574,518 | 574,518 | 567,344 |
| 100,000 | 574,518 | 574,518 | 574,518 | 567,382 |


## Evidence

Audited 432 observer intervals and 3,852 actual measured updates. Exact observer call/sum deltas passed; duplicate, rejection and preview inspections preserve state. Business outcomes and inspected state match across controls. The runner checks every reply and expected post-state. Original Wasm body/import/data/layout preservation and exact input/output hashes passed for all four controls. No body-timer parity is claimed: these endpoints have no internal profiling timer.

The size-100 controls also passed all twelve scenarios against both original and observed artifacts: actions, outcomes, inspected state and memory matched exactly.

[Raw results](tmp/2026-10-18-runtime-heap-1g/application/results.json.gz), [summary/min/max](tmp/2026-10-18-runtime-heap-1g/application/summary.json), [audit](tmp/2026-10-18-runtime-heap-1g/application/audit.json), [artifact identities](tmp/2026-10-18-runtime-heap-1g/application/artifacts.json), and [measurement guide](bench/measurement.md). Source fingerprints match before build, after build and after execution. Re-audit historical results using their frozen source revision.
