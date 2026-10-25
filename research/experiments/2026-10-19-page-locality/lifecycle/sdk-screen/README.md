# Populated SDK screen: rejected small-segment candidate

`f1244b00` is **rejected as-is**. It passes allocator/lifecycle correctness, but increases normal typed-app endpoint instructions substantially. This screen uses fresh SDK `296f6309` controls and fresh candidate RSX Wasms, unchanged application sources, sizes 100 and 100,000, and one trial. Each arm passes 96 intervals / 856 measured updates; population occurs in earlier committed calls. Outcomes, setup/actions and before/after business state match exactly.

| Backend | Control total instructions | Candidate total instructions | Change |
|---|---:|---:|---:|
| rsx-heap | 271,615,422 | 346,710,124 | +27.65% |
| rsx-retained | 309,917,475 | 412,494,752 | +33.10% |
| rsx-stable | 303,308,329 | 441,657,133 | +45.61% |
| upstream-stable | 426,177,970 | 426,177,970 | +0.00% |

Totals sum this screen’s measured endpoint intervals, including all 32 calls of each distributed trace. They are not an estimated production workload or a cycle-to-instruction conversion. The end-of-generated-wrapper observer includes decoding, application work, reply and cleanup, plus its small overhead/prepaid tail; scheduler-only round overhead is excluded.

| 100k backend / endpoint | Control instructions/call | Candidate instructions/call | Change |
|---|---:|---:|---:|
| rsx-heap / transfer | 1,613,581.97 | 1,918,609.41 | +18.90% |
| rsx-heap / checkout | 2,418,339.06 | 2,715,877.31 | +12.30% |
| rsx-heap / preview | 1,931,954.69 | 2,361,494.78 | +22.23% |
| rsx-retained / transfer | 1,907,958.81 | 2,387,428.47 | +25.13% |
| rsx-retained / checkout | 2,746,915.88 | 3,226,396.34 | +17.46% |
| rsx-retained / preview | 1,837,868.03 | 2,317,020.12 | +26.07% |
| rsx-stable / transfer | 2,098,846.44 | 2,763,135.53 | +31.65% |
| rsx-stable / checkout | 3,041,306.12 | 3,704,996.84 | +21.82% |
| rsx-stable / preview | 762,413.47 | 1,401,541.56 | +83.83% |
| upstream-stable / transfer | 2,487,387.16 | 2,487,387.16 | +0.00% |
| upstream-stable / checkout | 3,652,184.50 | 3,652,184.50 | +0.00% |
| upstream-stable / preview | 2,699,909.50 | 2,699,909.50 | +0.00% |

The corresponding first scenario’s empty endpoint rises from 575,430 to 735,562 instructions at size 100, and from 575,662 to 735,794 at size 100,000, for each RSX backend. No no-op subtraction is applied. Main/stable capacity is unchanged for every paired cohort. These figures do not identify exact page-fault counts; allocation placement and tracking attribution need a separate trace.

The custom PocketIC binary is exactly the Heavy16 server, with tracing disabled and private state. The upstream guest and host runner were reused by exact artifact hash after proving 43 reachable local source inputs and all 287 registry package/checksum entries unchanged. Fresh RSX native interfaces and prepared/observed Wasms used pinned checksum-fresh Cargo builds. Source inventories remain equal before build, after build and after execution. Original-versus-observed outcome/state/memory smoke also passes. Both owned servers were reaped.

[Paired rows and memory/population debits](comparison.json), [qualification/provenance](qualification.json), [control raw results](baseline.json.gz), and [candidate raw results](candidate.json.gz) are retained. Complete binaries/logs/manifests remain under `rrt/tmp/perf-round9/sdk-screen/{baseline,candidate}`. The existing `bench/app-scenarios` runner and observer are unchanged; the archived driver only freezes the source root, selects locked/offline compilation and reuses validated upstream/host artifacts. No rejected allocator code is integrated by this report.
