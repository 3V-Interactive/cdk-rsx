# Shared Object read fusion: standalone exploratory screen

This candidate fuses a cold stable fixed-object admission with its requested field read. Against the frozen 022339 control, **1,239 cases improve in body instructions and 1,238 improve in inner instructions**. There are 720 unchanged cases in each interval, one body regression and two inner regressions. Recorded committed memory is unchanged. The candidate is provisionally shortlisted, conditional on the combined Radix100 prefix control and final qualification.

Coverage is all 13 families, retained and stable, at sizes **100 and 100,000**: 52 complete cohorts and 1,960 cases. Each candidate case has **one trial**, compared with the median of three control trials. Candidate repeatability is unestablished; its repetition fields remain null. This is a selected screen, not the three-size full suite.

| Interval | Improved | Unchanged | Regressed |
|---|---:|---:|---:|
| Body | 1,239 | 720 | 1 |
| Inner | 1,238 | 720 | 2 |

Representative absolute measurements follow, including **both body-or-inner residuals**. Values are total measured instructions for the named workload; negative changes are improvements. Every displayed row executes in one call.

| Family / placement | Size | Operation | Body control → candidate | Body change | Inner control → candidate | Inner change |
|---|---:|---|---:|---:|---:|---:|
| map / retained | 100,000 | `len` | 97,036 → 95,449 | -1,587 (-1.6355%) | 11,593 → 10,559 | -1,034 (-8.9192%) |
| map / stable | 100,000 | `len` | 177,979 → 96,429 | -81,550 (-45.8200%) | 92,314 → 11,216 | -81,098 (-87.8502%) |
| map / retained | 100,000 | `get_hit_single` | 433,306 → 431,719 | -1,587 (-0.3663%) | 347,479 → 346,445 | -1,034 (-0.2976%) |
| map / stable | 100,000 | `get_hit_single` | 206,559 → 205,018 | -1,541 (-0.7460%) | 120,393 → 119,405 | -988 (-0.8206%) |
| map / stable | 100,000 | `put_new_single` | 624,706 → 624,706 | +0 (+0.0000%) | 538,593 → 538,593 | +0 (+0.0000%) |
| node-store / stable | 100 | `scan-zero` | 173,336 → 92,038 | -81,298 (-46.9020%) | 87,671 → 6,926 | -80,745 (-92.1000%) |
| set / stable | 100 | `read-page-zero` | 173,090 → 91,936 | -81,154 (-46.8854%) | 87,425 → 6,824 | -80,601 (-92.1945%) |
| radix-map / stable | 100,000 | `corpus32_range` | 710,928 → 626,837 | -84,091 (-11.8283%) | 623,893 → 540,229 | -83,664 (-13.4100%) |
| radix-map / stable | 100 | `prefix_iter_group` | 1,395,147 → 1,415,462 | +20,315 (+1.4561%) | 1,305,339 → 1,326,207 | +20,868 (+1.5987%) |
| radix-map / stable | 100 | `prefix_page32` | 592,417 → 591,928 | -489 (-0.0825%) | 504,856 → 504,920 | +64 (+0.0127%) |

Metadata gains are not universal lookup gains: stable 100,000-entry Radix `get_hit_single` falls from 273,696 to 190,712 body instructions (−30.32%), while Map falls from 206,559 to 205,018 (−0.75%) and HashMap from 275,782 to 274,245 (−0.56%). These are matched changes within each collection’s own frozen workload, not speed ratios between different collections.

The stable Radix `prefix_iter_group` case regresses in both counters. `prefix_page32` improves by 489 body instructions but regresses by 64 inner instructions; it remains in the [complete residual CSV](comparison/regressions.csv). [All 1,960 instruction rows](comparison/instructions.csv) include both placements, every selected operation, and measured operation counts.

[Population memory](comparison/population-memory.csv) contains 1,060 metric rows: 1,056 unchanged and four unavailable Bloom entry counts. [Operation memory](comparison/operation-memory.csv) contains 118,680 rows: 118,464 unchanged and 216 unavailable Bloom entry-count observations. There are **no changed counters or capacities**, and no added or removed metrics. Bloom cardinality remains unknown rather than zero. Store allocation figures and IC Wasm/stable capacities overlap and must not be summed. Maximum observed memory means a message-boundary snapshot, not allocation traffic, an intra-call peak, or dirty-page work.

Body includes scoped access entry/exit; inner excludes them. Both exclude Candid/host-oracle work and are not the complete billed IC call. Read workloads use immutable Store access inside update calls, not actual query execution. RTree full paged loops run inside one update with an in-memory cursor; they do not measure decoded pagination across messages. These measured interval changes do not isolate the costs of individual physical reads.

The [native trace](native.log) exercises a **Store-author fixed-object projection fixture**, not the complete SDK/Actor path or metered IC cost attribution. The candidate records 72 native passing executions. The [baseline negative control](baseline-trace-expected-failure.log) deliberately fails the new fused-window assertion while returning the correct decoded value; that expected test failure is not a baseline product failure. The ordinary Wasm benchmark supplies the complete scoped application-path measurements above.

The matched validator checked the frozen runner, protocol, timed fixture, catalog, PocketIC and source/build/archive receipts, complete selected catalogs, actual Wasms and worker cleanup. Production source may now contain another candidate; this report uses the archived build and measurements. Opaque NodeStore IDs may differ across layouts, while each run still passes the unchanged logical oracle.

Evidence: [candidate identity](candidate.json), [source patch](source.patch), [test patch](tests.patch), [run](run.json), [completed receipt](completed.json), [raw candidate](../../../../bench/results/2026-10-17-025136/merged/api.json.gz), [raw control](../../../../bench/results/2026-10-17-022339/merged/api.json.gz), [matched validation receipt](comparison/summary.json), [repetition fields](comparison/repetition.csv), [independent review](../../../2026-10-17-round3-review.md).

Exact immutable input and output hashes:

| File | SHA-256 |
|---|---|
| [baseline.json](../baseline.json) | `80d2de8e809043d1f5960d4051063d35227a9925d8a4eb7b951661b70d9ea914` |
| [api.json.gz](../../../../bench/results/2026-10-17-022339/merged/api.json.gz) | `5af6edcd490df6e8cfcde890573e8324f98213689f72e5ebfddf1997279fd9d1` |
| [api.json.gz](../../../../bench/results/2026-10-17-025136/merged/api.json.gz) | `0fd0156edd0d49546a880c5d2bc56576844e7da5ae2b7353e49dc6e958b297b9` |
| [candidate.json](candidate.json) | `652ec212f858ea55ae4d5b6112ab73c9ef641ead4dedd7c2f027dc30ad9b81af` |
| [summary.json](comparison/summary.json) | `afd870bd2552b69b6bf89c102e35e2ae1d19a61530d0e8d29dd15e95f753f5be` |
| [instructions.csv](comparison/instructions.csv) | `ec7c8c25195dcc61bb850c4629bd9f039fa96ef67b611ae7cca50b4186c82561` |
| [regressions.csv](comparison/regressions.csv) | `9f50ee524cd2dc09d94a1f6444575d67f3945c65c21fcbf44f46fa5f6449af43` |
| [population-memory.csv](comparison/population-memory.csv) | `5ff8699c8433cf5e2937c43254a5e8b9cd7054c2d2b96244611c8ee6dba03a36` |
| [operation-memory.csv](comparison/operation-memory.csv) | `0af31a93e51b4a08485cc309bc19419d6d9d725b5551412248c7caa4bce847d0` |
