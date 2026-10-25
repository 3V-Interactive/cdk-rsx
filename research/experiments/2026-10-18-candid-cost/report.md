# Core Candid costs on the archived wasm32 application fixtures

This measures the exact archived application Wasms behind the earlier table. It does not restore wasm32 support to the current SDK. Every canister first receives 100,000 accounts, 100,000 stock rows and 10,000 receipts in committed updates. Each row averages 32 distinct requests, using the original seeded traces and one untimed no-op before each sequence. There are no diagnostic calls inside those sequences. Client encoding and decoding are outside all canister counters.

Core Candid covers deserializer/serializer construction through the successful internal destructor. It excludes caller-side configuration, input-buffer acquisition/drop, reply syscalls/output-buffer drop, business logic and executor cleanup. Input acquisition and reply are measured separately. The remainder is unclassified; it is not assigned to Candid or business logic. Counters include IC instruction metering and any memory-tracking charges encountered inside the interval, not just CPU work.

Baseline whole is the existing outer-only observer. Phase whole adds the interior probes; its observed whole-counter increase is shown explicitly. Some phase-wrapper validation, recording and reset work follows the whole counter read, so this increase is not an exact price for every probe instruction. The Candid percentage uses decode plus encode divided by phase whole over the same 32 calls. Both observers have small instrumentation/precharged-block overhead. Plain original, outer-only and phase-instrumented executions passed identical outcome and memory checks.

| Control | Operation | Baseline whole/call | Phase whole/call | Whole-counter increase/call | Decode/call | Encode/call | Core Candid/call | Core Candid share |
|---|---|---:|---:|---:|---:|---:|---:|---:|
| rsx-heap | transfer | 7,880,051.6 | 7,881,965.6 | 1,914.0 | 2,192,312.6 | 4,488,988.9 | 6,681,301.5 | 84.77% |
| rsx-heap | checkout | 8,250,979.6 | 8,252,893.6 | 1,914.0 | 2,876,043.8 | 3,284,416.6 | 6,160,460.4 | 74.65% |
| rsx-heap | preview | 7,232,785.8 | 7,234,699.8 | 1,914.0 | 3,773,765.0 | 2,010,610.2 | 5,784,375.2 | 79.95% |
| rsx-retained | transfer | 1,720,675.8 | 1,722,589.8 | 1,914.0 | 18,637.5 | 71,303.1 | 89,940.6 | 5.22% |
| rsx-retained | checkout | 2,302,761.2 | 2,304,675.2 | 1,914.0 | 33,402.3 | 71,738.6 | 105,140.9 | 4.56% |
| rsx-retained | preview | 1,579,326.0 | 1,581,240.0 | 1,914.0 | 33,131.9 | 51,336.9 | 84,468.8 | 5.34% |
| rsx-stable | transfer | 2,088,706.3 | 2,090,620.3 | 1,914.0 | 15,912.5 | 65,925.5 | 81,838.0 | 3.91% |
| rsx-stable | checkout | 3,038,915.2 | 3,040,829.2 | 1,914.0 | 28,186.8 | 66,154.6 | 94,341.4 | 3.10% |
| rsx-stable | preview | 746,135.3 | 748,049.3 | 1,914.0 | 31,509.8 | 51,460.2 | 82,970.0 | 11.09% |
| upstream-stable | transfer | 2,487,449.0 | 2,489,363.0 | 1,914.0 | 93,162.1 | 52,452.1 | 145,614.2 | 5.85% |
| upstream-stable | checkout | 3,652,282.6 | 3,654,196.6 | 1,914.0 | 104,222.3 | 52,824.6 | 157,046.9 | 4.30% |
| upstream-stable | preview | 2,699,909.5 | 2,701,823.5 | 1,914.0 | 104,373.9 | 39,811.8 | 144,185.7 | 5.34% |

| Control | Operation | Input acquisition/call | Reply syscalls/call | Other unclassified/call |
|---|---|---:|---:|---:|
| rsx-heap | transfer | 7,154.2 | 4,953.0 | 1,188,556.9 |
| rsx-heap | checkout | 432,248.2 | 4,953.0 | 1,655,232.0 |
| rsx-heap | preview | 2,161.0 | 5,353.0 | 1,442,810.5 |
| rsx-retained | transfer | 2,151.2 | 4,953.0 | 1,625,544.9 |
| rsx-retained | checkout | 2,295.2 | 4,953.0 | 2,192,286.0 |
| rsx-retained | preview | 2,161.0 | 5,353.0 | 1,489,257.2 |
| rsx-stable | transfer | 2,151.2 | 4,953.0 | 2,001,678.1 |
| rsx-stable | checkout | 2,070.2 | 4,953.0 | 2,939,464.6 |
| rsx-stable | preview | 2,161.0 | 5,353.0 | 657,565.3 |
| upstream-stable | transfer | 1,614.2 | 4,953.0 | 2,337,181.7 |
| upstream-stable | checkout | 1,635.0 | 4,953.0 | 3,490,561.8 |
| upstream-stable | preview | 1,634.9 | 5,353.0 | 2,550,649.9 |

One trial per trace qualifies this fixed population history, not all Candid shapes or application workloads. The preview trace deliberately includes four missing-stock responses; its mixed reply variants are preserved. No pure codec CPU-price or current-wasm64 performance claim follows from these historical-artifact measurements.

[Raw counters and oracles](results.json.gz), [numeric summary](summary.json), [source and artifact inventory](source-before.json).
