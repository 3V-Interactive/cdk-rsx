# Typed application endpoint instructions

Compiled targets: rsx-retained `wasm32-unknown-unknown`; rsx-stable `wasm32-unknown-unknown`; rsx-heap `wasm32-unknown-unknown`; upstream-stable `wasm32-unknown-unknown`. Targets are checked against the observed artifact's parsed memory type, not inferred from its label.

Primary values are direct IC metered instruction totals after the original synchronous generated endpoint returns: decoding, business validation, collection work, reply and cleanup. The observer adds a small overhead/prepaid block tail; scheduler-only round overhead is outside the counter. These are not body timers or cycle conversions.

Controls use identical typed transfer, checkout and preview methods and shared business rules. Sizes: 100, 100,000; 3 trial(s) per case. Each value below is the mean across those trials. A single trial supplies no repeatability evidence; raw per-trial totals and summary min/max are retained.

One no-op precedes each measured interval and is never subtracted. The mixed trace contains three separate updates with no intervening observer/state query. Each distributed row contains 32 different endpoint inputs; fixed cases contain one call. The three trials repeat the same 32-input trace for reproducibility: they are not 96 independent inputs. Success, duplicate and rejection paths are separate workloads; rejected calls still count as calls.

## 100 accounts + 100 inventory + 10 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,281,610.84 | 984,980.41 | 573,432.09 | 1,088,405.53 |
| checkout-distributed32 | 1,565,155.97 | 1,052,160.34 | 587,112.50 | 1,350,503.41 |
| preview-distributed32 | 996,005.59 | 718,749.84 | 565,702.69 | 935,565.12 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 1,167,657 | 965,908 | 558,795 | 1,067,839 |
| transfer-duplicate | 731,576 | 743,303 | 560,404 | 712,097 |
| transfer-rejected | 902,548 | 761,795 | 557,059 | 815,653 |
| checkout-success | 1,452,607 | 1,037,076 | 576,165 | 1,321,920 |
| checkout-duplicate | 746,377 | 758,573 | 574,043 | 722,182 |
| checkout-rejected | 1,088,760 | 798,966 | 573,230 | 934,267 |
| preview-available | 1,002,167 | 715,656 | 570,125 | 931,553 |
| preview-missing | 1,001,711 | 714,705 | 569,683 | 930,438 |
| mixed-sequence | 3,625,629 | 2,723,871 | 1,709,172 | 3,366,144 |
| transfer-distributed32 | 41,011,547 | 31,519,373 | 18,349,827 | 34,828,977 |
| checkout-distributed32 | 50,084,991 | 33,669,131 | 18,787,600 | 43,216,109 |
| preview-distributed32 | 31,872,179 | 22,999,995 | 18,102,486 | 29,938,084 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 1,208,543 | 907,957 | 569,724 | 1,122,048 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 7,711,657 | 7,509,908 | 7,102,795 | 7,611,839 |
| transfer-duplicate | 7,275,576 | 7,287,303 | 7,104,404 | 7,256,097 |
| transfer-rejected | 7,446,548 | 7,305,795 | 7,101,059 | 7,359,653 |
| checkout-success | 8,016,607 | 7,601,076 | 7,140,165 | 7,885,920 |
| checkout-duplicate | 7,310,377 | 7,322,573 | 7,138,043 | 7,286,182 |
| checkout-rejected | 7,652,760 | 7,362,966 | 7,137,230 | 7,498,267 |
| preview-available | 7,564,167 | 7,277,656 | 7,132,125 | 7,493,553 |
| preview-missing | 7,563,711 | 7,276,705 | 7,131,683 | 7,492,438 |
| mixed-sequence | 23,295,629 | 22,393,871 | 21,379,172 | 23,036,144 |
| transfer-distributed32 | 250,419,547 | 240,927,373 | 227,757,827 | 244,236,977 |
| checkout-distributed32 | 260,132,991 | 243,717,131 | 228,835,600 | 253,264,109 |
| preview-distributed32 | 241,856,179 | 232,983,995 | 228,086,486 | 239,922,084 |


## 100,000 accounts + 100,000 inventory + 10,000 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,720,675.78 | 2,088,706.31 | 7,880,051.56 | 2,487,449.03 |
| checkout-distributed32 | 2,302,761.16 | 3,038,915.22 | 8,250,979.62 | 3,652,282.62 |
| preview-distributed32 | 1,579,326.03 | 746,135.28 | 7,232,785.75 | 2,699,909.50 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 1,902,729 | 1,804,863 | 6,084,133 | 2,221,927 |
| transfer-duplicate | 903,246 | 670,180 | 6,884,987 | 974,806 |
| transfer-rejected | 1,305,945 | 857,364 | 5,999,826 | 1,675,466 |
| checkout-success | 2,358,364 | 2,856,138 | 6,821,781 | 3,272,807 |
| checkout-duplicate | 918,864 | 685,450 | 7,139,269 | 985,872 |
| checkout-rejected | 1,573,108 | 904,632 | 6,575,715 | 2,470,839 |
| preview-available | 1,485,862 | 821,043 | 5,850,537 | 2,470,556 |
| preview-missing | 1,485,406 | 820,092 | 5,690,095 | 2,468,136 |
| mixed-sequence | 5,769,812 | 5,486,393 | 21,572,369 | 7,994,781 |
| transfer-distributed32 | 55,061,625 | 66,838,602 | 252,161,650 | 79,598,369 |
| checkout-distributed32 | 73,688,357 | 97,245,287 | 264,031,348 | 116,873,044 |
| preview-distributed32 | 50,538,433 | 23,876,329 | 231,449,144 | 86,397,104 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 1,923,270.67 | 1,828,797.67 | 7,190,789.67 | 2,664,927 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 8,446,729 | 8,348,863 | 12,628,133 | 8,765,927 |
| transfer-duplicate | 7,447,246 | 7,214,180 | 13,428,987 | 7,518,806 |
| transfer-rejected | 7,849,945 | 7,401,364 | 12,543,826 | 8,219,466 |
| checkout-success | 8,922,364 | 9,420,138 | 13,385,781 | 9,836,807 |
| checkout-duplicate | 7,482,864 | 7,249,450 | 13,703,269 | 7,549,872 |
| checkout-rejected | 8,137,108 | 7,468,632 | 13,139,715 | 9,034,839 |
| preview-available | 8,047,862 | 7,383,043 | 12,412,537 | 9,032,556 |
| preview-missing | 8,047,406 | 7,382,092 | 12,252,095 | 9,030,136 |
| mixed-sequence | 25,439,812 | 25,156,393 | 41,242,369 | 27,664,781 |
| transfer-distributed32 | 264,469,625 | 276,246,602 | 461,569,650 | 289,006,369 |
| checkout-distributed32 | 283,736,357 | 307,293,287 | 474,079,348 | 326,921,044 |
| preview-distributed32 | 260,522,433 | 233,860,329 | 441,433,144 | 296,381,104 |


## Memory, Wasm and no-op controls

| Control | Size | Accounts/inventory/receipts | Main capacity bytes | Stable capacity bytes | Configured main limit bytes |
|---|---|---|---|---|---|
| rsx-retained | 100 | 100/100/10 | 18,153,472 | 65,536 | 3,221,225,472 |
| rsx-stable | 100 | 100/100/10 | 18,153,472 | 1,376,256 | 3,221,225,472 |
| rsx-heap | 100 | 100/100/10 | 18,153,472 | 65,536 | 3,221,225,472 |
| upstream-stable | 100 | 100/100/10 | 1,245,184 | 25,231,360 | 3,221,225,472 |
| rsx-retained | 100,000 | 100,000/100,000/10,000 | 26,542,080 | 65,536 | 3,221,225,472 |
| rsx-stable | 100,000 | 100,000/100,000/10,000 | 18,153,472 | 16,056,320 | 3,221,225,472 |
| rsx-heap | 100,000 | 100,000/100,000/10,000 | 18,153,472 | 65,536 | 3,221,225,472 |
| upstream-stable | 100,000 | 100,000/100,000/10,000 | 1,245,184 | 25,231,360 | 3,221,225,472 |


Memory figures are committed IC capacities after population, not live payload bytes, host RAM, intra-call peaks or allocator headroom. RSX retained collections use Store-owned native memory; RSX stable uses stable collection storage; RSX heap uses ordinary BTreeMaps in its runtime arena. Upstream uses three stable BTreeMaps through its memory manager. Ordinary heap does not share the durable controls' upgrade guarantee; upgrades are not measured here.

| Control | Target | Original Wasm bytes | Observed Wasm bytes |
|---|---|---|---|
| rsx-retained | wasm32 | 839,626 | 840,070 |
| rsx-stable | wasm32 | 868,754 | 869,198 |
| rsx-heap | wasm32 | 774,067 | 774,511 |
| upstream-stable | wasm32 | 638,376 | 638,820 |


| No-op before transfer-success, instructions | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| 100 | 492,024 | 492,028 | 491,726 | 567,344 |
| 100,000 | 491,829 | 492,028 | 1,771,396 | 567,382 |


## Evidence

Audited 288 observer intervals and 2,568 actual measured updates. Exact observer call/sum deltas passed; duplicate, rejection and preview inspections preserve state. Business outcomes and inspected state match across controls. The runner checks every reply and expected post-state. Original Wasm body/import/data/layout preservation and exact input/output hashes passed for all four controls. No body-timer parity is claimed: these endpoints have no internal profiling timer.

The size-100 controls also passed all twelve scenarios against both original and observed artifacts: actions, outcomes, inspected state and memory matched exactly.

[Raw results](../../../experiments/2026-10-18-app-targets/wasm32-2026-10-18-143100/results.json.gz), [summary/min/max](../../../experiments/2026-10-18-app-targets/wasm32-2026-10-18-143100/summary.json), [audit](../../../experiments/2026-10-18-app-targets/wasm32-2026-10-18-143100/audit.json), [artifact identities](../../../experiments/2026-10-18-app-targets/wasm32-2026-10-18-143100/artifacts.json), and [measurement guide](../measurement.md). Source fingerprints match before build, after build and after execution. Re-audit historical results using their frozen source revision.
