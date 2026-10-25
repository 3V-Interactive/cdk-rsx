# Typed application endpoint instructions

Compiled targets: rsx-retained `wasm64-unknown-unknown`; rsx-stable `wasm64-unknown-unknown`; rsx-heap `wasm64-unknown-unknown`; upstream-stable `wasm32-unknown-unknown`. Targets are checked against the observed artifact's parsed memory type, not inferred from its label.

Primary values are direct IC metered instruction totals after the original synchronous generated endpoint returns: decoding, business validation, collection work, reply and cleanup. The observer adds a small overhead/prepaid block tail; scheduler-only round overhead is outside the counter. These are not body timers or cycle conversions.

Controls use identical typed transfer, checkout and preview methods and shared business rules. Sizes: 100, 100,000; 3 trial(s) per case. Each value below is the mean across those trials. A single trial supplies no repeatability evidence; raw per-trial totals and summary min/max are retained.

One no-op precedes each measured interval and is never subtracted. The mixed trace contains three separate updates with no intervening observer/state query. Each distributed row contains 32 different endpoint inputs; fixed cases contain one call. The three trials repeat the same 32-input trace for reproducibility: they are not 96 independent inputs. Success, duplicate and rejection paths are separate workloads; rejected calls still count as calls.

## 100 accounts + 100 inventory + 10 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,394,714.75 | 1,084,125.75 | 666,539.44 | 1,088,405.53 |
| checkout-distributed32 | 1,685,126.16 | 1,159,685.06 | 685,708.88 | 1,350,503.41 |
| preview-distributed32 | 1,096,771.50 | 809,486.59 | 662,182.72 | 935,565.12 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 1,267,499 | 1,060,962 | 653,562 | 1,067,839 |
| transfer-duplicate | 837,008 | 835,288 | 652,465 | 712,097 |
| transfer-rejected | 999,298 | 853,432 | 650,569 | 815,653 |
| checkout-success | 1,558,245 | 1,141,440 | 673,658 | 1,321,920 |
| checkout-duplicate | 854,235 | 850,204 | 667,387 | 722,182 |
| checkout-rejected | 1,189,337 | 894,625 | 669,343 | 934,267 |
| preview-available | 1,098,874 | 808,789 | 661,897 | 931,553 |
| preview-missing | 1,098,410 | 807,721 | 661,447 | 930,438 |
| mixed-sequence | 3,949,084 | 3,012,583 | 1,996,897 | 3,366,144 |
| transfer-distributed32 | 44,630,872 | 34,692,024 | 21,329,262 | 34,828,977 |
| checkout-distributed32 | 53,924,037 | 37,109,922 | 21,942,684 | 43,216,109 |
| preview-distributed32 | 35,096,688 | 25,903,571 | 21,189,847 | 29,938,084 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 1,316,361.33 | 1,004,194.33 | 665,632.33 | 1,122,048 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 9,078,998 | 8,665,924 | 7,851,124 | 7,611,839 |
| transfer-duplicate | 8,218,016 | 8,214,576 | 7,848,930 | 7,256,097 |
| transfer-rejected | 8,542,596 | 8,250,864 | 7,845,138 | 7,359,653 |
| checkout-success | 9,680,490 | 8,846,880 | 7,911,316 | 7,885,920 |
| checkout-duplicate | 8,272,470 | 8,264,408 | 7,898,774 | 7,286,182 |
| checkout-rejected | 8,942,674 | 8,353,250 | 7,902,686 | 7,498,267 |
| preview-available | 8,759,748 | 8,179,578 | 7,885,794 | 7,493,553 |
| preview-missing | 8,758,820 | 8,177,442 | 7,884,894 | 7,492,438 |
| mixed-sequence | 27,568,168 | 25,695,166 | 23,663,794 | 23,036,144 |
| transfer-distributed32 | 298,669,744 | 278,792,048 | 252,066,524 | 244,236,977 |
| checkout-distributed32 | 317,896,074 | 284,267,844 | 253,933,368 | 253,264,109 |
| preview-distributed32 | 280,177,376 | 261,791,142 | 252,363,694 | 239,922,084 |


## 100,000 accounts + 100,000 inventory + 10,000 receipts

| Distributed workload: mean instructions per endpoint | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-distributed32 | 1,821,762.97 | 2,189,849.41 | 8,679,062.91 | 2,487,449.03 |
| checkout-distributed32 | 2,408,153.34 | 3,148,890.16 | 8,877,936.12 | 3,652,282.62 |
| preview-distributed32 | 1,678,105.78 | 833,152.28 | 7,175,316.28 | 2,699,909.50 |

One fixed permutation seed, independent of population order and reused by all three distributed cases, selects 32 different sender pairs or buyers and SKU combinations. Transfers and checkouts insert 32 unique receipts. Preview includes four missing-stock requests plus absent receipt IDs. Every call in each sequence contributes to its mean; no first call is excluded.

| Scenario (total per interval) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 2,003,230 | 1,901,519 | 6,974,370 | 2,221,927 |
| transfer-duplicate | 998,430 | 763,043 | 7,136,758 | 974,806 |
| transfer-rejected | 1,401,824 | 949,304 | 6,969,259 | 1,675,466 |
| checkout-success | 2,463,140 | 2,961,007 | 7,714,726 | 3,272,807 |
| checkout-duplicate | 1,015,285 | 778,352 | 7,153,921 | 985,872 |
| checkout-rejected | 1,672,608 | 1,000,021 | 7,467,625 | 2,470,839 |
| preview-available | 1,583,903 | 914,590 | 6,260,087 | 2,470,556 |
| preview-missing | 1,582,592 | 913,522 | 6,259,637 | 2,468,136 |
| mixed-sequence | 6,072,172 | 5,783,412 | 22,251,896 | 7,994,781 |
| transfer-distributed32 | 58,296,415 | 70,075,181 | 277,730,013 | 79,598,369 |
| checkout-distributed32 | 77,060,907 | 100,764,485 | 284,093,956 | 116,873,044 |
| preview-distributed32 | 53,699,385 | 26,660,873 | 229,610,121 | 86,397,104 |

The mixed-sequence total includes transfer, checkout and preview. Its average below is per actual endpoint call, not per internal map lookup.

| Mixed trace, instructions per call | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| Three-call mean | 2,024,057.33 | 1,927,804 | 7,417,298.67 | 2,664,927 |


### Separate cycle debits

| Scenario (total cycles) | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| transfer-success | 10,550,460 | 10,347,038 | 20,492,740 | 8,765,927 |
| transfer-duplicate | 8,540,860 | 8,070,086 | 20,817,516 | 7,518,806 |
| transfer-rejected | 9,347,648 | 8,442,608 | 20,482,518 | 8,219,466 |
| checkout-success | 11,490,280 | 12,486,014 | 21,993,452 | 9,836,807 |
| checkout-duplicate | 8,594,570 | 8,120,704 | 20,871,842 | 7,549,872 |
| checkout-rejected | 9,909,216 | 8,564,042 | 21,499,250 | 9,034,839 |
| preview-available | 9,729,806 | 8,391,180 | 19,082,174 | 9,032,556 |
| preview-missing | 9,727,184 | 8,389,044 | 19,081,274 | 9,030,136 |
| mixed-sequence | 31,814,344 | 31,236,824 | 64,173,792 | 27,664,781 |
| transfer-distributed32 | 326,000,830 | 349,558,362 | 764,868,026 | 289,006,369 |
| checkout-distributed32 | 364,169,814 | 411,576,970 | 778,235,912 | 326,921,044 |
| preview-distributed32 | 317,382,770 | 263,305,746 | 669,204,242 | 296,381,104 |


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
| rsx-retained | wasm64 | 888,763 | 889,207 |
| rsx-stable | wasm64 | 919,667 | 920,111 |
| rsx-heap | wasm64 | 822,177 | 822,621 |
| upstream-stable | wasm32 | 638,376 | 638,820 |


| No-op before transfer-success, instructions | rsx-retained | rsx-stable | rsx-heap | upstream-stable |
|---|---|---|---|---|
| 100 | 572,442 | 573,218 | 573,633 | 567,344 |
| 100,000 | 573,149 | 572,892 | 2,491,966 | 567,382 |


## Evidence

Audited 288 observer intervals and 2,568 actual measured updates. Exact observer call/sum deltas passed; duplicate, rejection and preview inspections preserve state. Business outcomes and inspected state match across controls. The runner checks every reply and expected post-state. Original Wasm body/import/data/layout preservation and exact input/output hashes passed for all four controls. No body-timer parity is claimed: these endpoints have no internal profiling timer.

The size-100 controls also passed all twelve scenarios against both original and observed artifacts: actions, outcomes, inspected state and memory matched exactly.

[Raw results](../../../experiments/2026-10-18-app-targets/wasm64-2026-10-18-142908/results.json.gz), [summary/min/max](../../../experiments/2026-10-18-app-targets/wasm64-2026-10-18-142908/summary.json), [audit](../../../experiments/2026-10-18-app-targets/wasm64-2026-10-18-142908/audit.json), [artifact identities](../../../experiments/2026-10-18-app-targets/wasm64-2026-10-18-142908/artifacts.json), and [measurement guide](../measurement.md). Source fingerprints match before build, after build and after execution. Re-audit historical results using their frozen source revision.
