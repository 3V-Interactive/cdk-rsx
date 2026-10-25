# Actual-query binding-cache comparison

All 120 measured queries and four separate trap/retry/KEEP lifecycle cases passed.

Each row contains three consecutive queries against the same committed scenario state. Separate intervals cover one ordinary root read with one scalar getter, one black-boxed handle projection, or two passes over three scalar fields and one Cell value. Cold two-pass rows include misses followed by same-call reuse; single-field rows measure one projection. These are body instructions, not end-to-end latency. Positive changes mean more instructions.

| Placement | Scenario | Control queries 1 / 2 / 3 | Selected queries 1 / 2 / 3 | Median change |
|---|---|---:|---:|---:|
| retained | cold_queries | 102,140 / 102,140 / 102,140 | 107,569 / 107,569 / 107,569 | +5.32% |
| retained | warm_binding | 101,879 / 101,879 / 101,879 | 100,866 / 100,866 / 100,866 | -0.99% |
| retained | scalar_replacement | 102,101 / 102,101 / 102,101 | 106,952 / 106,952 / 106,952 | +4.75% |
| retained | handle_replacement | 101,845 / 101,845 / 101,845 | 105,684 / 105,684 / 105,684 | +3.77% |
| retained | cell_mutation | 102,101 / 102,101 / 102,101 | 100,807 / 100,807 / 100,807 | -1.27% |
| retained | dynamic_child | 112,967 / 112,967 / 112,967 | 118,053 / 118,053 / 118,053 | +4.50% |
| retained | cold_scalar | 89,561 / 89,561 / 89,561 | 90,979 / 90,979 / 90,979 | +1.58% |
| retained | cold_handle | 89,816 / 89,816 / 89,816 | 91,315 / 91,315 / 91,315 | +1.67% |
| retained | dynamic_scalar | 96,920 / 96,920 / 96,920 | 99,912 / 99,912 / 99,912 | +3.09% |
| retained | dynamic_handle | 97,214 / 97,214 / 97,214 | 100,286 / 100,286 / 100,286 | +3.16% |
| stable | cold_queries | 184,251 / 184,251 / 184,251 | 188,921 / 188,921 / 188,921 | +2.53% |
| stable | warm_binding | 183,464 / 183,464 / 183,464 | 181,990 / 181,990 / 181,990 | -0.80% |
| stable | scalar_replacement | 184,162 / 184,162 / 184,162 | 188,379 / 188,379 / 188,379 | +2.29% |
| stable | handle_replacement | 183,653 / 183,653 / 183,653 | 186,858 / 186,858 / 186,858 | +1.75% |
| stable | cell_mutation | 184,162 / 184,162 / 184,162 | 181,841 / 181,841 / 181,841 | -1.26% |
| stable | dynamic_child | 194,801 / 194,801 / 194,801 | 199,011 / 199,011 / 199,011 | +2.16% |
| stable | cold_scalar | 90,270 / 90,270 / 90,270 | 91,688 / 91,688 / 91,688 | +1.57% |
| stable | cold_handle | 90,874 / 90,874 / 90,874 | 92,220 / 92,220 / 92,220 | +1.48% |
| stable | dynamic_scalar | 177,730 / 177,730 / 177,730 | 180,338 / 180,338 / 180,338 | +1.47% |
| stable | dynamic_handle | 178,072 / 178,072 / 178,072 | 180,760 / 180,760 / 180,760 | +1.51% |

[Raw summary](summary.json) retains each observation, exact values and committed physical capacities. Query fills discard; explicit update reads are the warm control. Dynamic bindings are constructed within each query. Source, compiler, artifact, archive and owned-cleanup receipts accompany these results.
