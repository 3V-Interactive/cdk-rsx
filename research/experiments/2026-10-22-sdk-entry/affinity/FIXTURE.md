# Production-candidate hint fixture

One fixed `af832c11` artifact on two fresh canisters: uniform128 skips fixture scopes; explicit0/255 supplies allocation intent. All22rows and4lifecycle checks pass (2actual traps,2drained exact-artifact KEEP). No saved hint mode or alternate allocator.

| Complete call | Uniform instructions | Hinted instructions | Change | Uniform p50/p95 ms | Hinted p50/p95 ms |
|---|---:|---:|---:|---:|---:|
| read | 1,274,192.25 | 1,274,192.25 | +0.0000% | 22.966/26.815 | 22.527/25.887 |
| query | 1,114,226.50 | 1,114,226.50 | +0.0000% | 9.043/18.622 | 6.793/28.837 |
| mixed | 2,139,589.25 | 1,979,589.25 | -7.4781% | 28.204/31.682 | 25.115/29.240 |
| pressure | 3,557,683.25 | 3,397,683.25 | -4.4973% | 26.562/31.442 | 26.869/31.319 |
| clones | 1,211,596.00 | 988,571.50 | -18.4075% | 21.042/24.591 | 22.229/26.244 |
| churn | 3,409,017.00 | 3,409,217.00 | +0.0059% | 21.318/23.214 | 23.132/28.295 |
| read-after-churn | 1,274,192.25 | 1,274,192.25 | +0.0000% | 22.242/25.140 | 23.226/25.827 |
| read-after-keep | 1,274,265.50 | 1,274,265.50 | +0.0000% | 23.102/27.714 | 24.342/25.507 |
| mixed-after-keep | 2,139,662.50 | 2,009,662.50 | -6.0757% | 25.998/29.645 | 26.548/31.497 |

Both intents retain6Store pages and5Runtime pages before/after pressure, rollback, KEEP/refill; the committed high-water is257pages. Read/query and post-churn/KEEP read instructions tie exactly. Mixed writes reduce access/dirty13/13→13/11; clones10/4→7/4. Churn adds200instructions (+0.00587%) without an extra fee. Direct→small origin loss produces some post-KEEP writes to a shared cold page and reduces that update gain.

All4read/mixed profiles reconcile with no page/stack truncation. Their adjacent reference deltas are0; mixed is not a same-state observer proof. Query dirty unions are unavailable on this server. Full pressure totals remain measured. Host p50/p95 is reported, with concurrent-machine bounds; actual no-hint RRT/RRts qualification remains required.

Full region sets, latency distributions and capacity: `fixture-comparison.json`; exact replies/state/receipts: `pic/result.json`; PNG/layout snapshots: `playground/segments/affinity/candidate`.
