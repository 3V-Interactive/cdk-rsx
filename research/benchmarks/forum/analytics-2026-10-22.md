# Forum analytics baseline — 2026-10-22

The tracked [forum application](../../../bench/forum-analytics/README.md) passed native checks and actual wasm64 measurements with 10,000 users, 64 categories, 10,000 topics, 100,000 posts and 300,000 exact likes. The smaller fixture also passed. This is a new workload with added analytics; the archived four-way forum controls do not implement the same features.

The application preserves exact accounts, discussion, like/unlike membership, read positions, watches, moderation, pagination and three exact maintenance operations. Owner-private telemetry and discovery share one physical Minima Arena. Root composition and KEEP reopen that saved Arena; there is no SDK change or historical schema adapter.

Thirteen Minima families run here: HLL, ExaLogLog, Count-Min, DDSketch, SetSketch, QSketch, OmniSketch, Blocked Bloom, Frozen Binary Fuse, Frozen Ribbon, Memento, Frozen Prefix Sums and Rateless reconciliation. The PIC workload observes 11 accepted event kinds; the source contract defines 18, with additional behavior exercised by the 36 native tests. This does not qualify the unused Minima families or every endpoint on IC.

Every ordinary row below has one preceding warmup and 16 fresh complete physical samples. Instructions include Wire handling, replies, cleanup and page fees. Fees are already included in totals. Query, replicated and inspection groups remain separate in the [results](evidence/analytics-2026-10-22/large/results.json.gz) and [CSV](evidence/analytics-2026-10-22/measurements.csv). Public analytics/category queries use fresh callers to avoid query-cache hits; authenticated dashboard users and exact audit windows are distinct. Missing query dirty-page coverage and separate stable-fee exports remain null.

| Scenario | Samples | Calls / sample | Complete instructions / sample, mean | Heap page fees, mean |
| --- | ---: | ---: | ---: | ---: |
| noop | 16 | 1 | 163190 | 160000 |
| post-read | 16 | 1 | 685768.1875 | 640000 |
| topic-page | 16 | 1 | 1308921.75 | 925000 |
| category-topics | 16 | 1 | 1176071.3125 | 960000 |
| watched-dashboard | 16 | 1 | 1157708.9375 | 1070000 |
| record-view | 16 | 1 | 2727127.4375 | 1075000 |
| reply | 16 | 1 | 4632823.125 | 2445000 |
| edit-post | 16 | 1 | 3871741.125 | 1840000 |
| like-addition | 16 | 1 | 2805979.5 | 1155000 |
| reader-advance | 16 | 1 | 2729201.375 | 1075000 |
| discussion-interaction | 16 | 4 | 11805092 | 5930000 |
| content-audit | 16 | 1 | 116848829.875 | 8095000 |
| topic-reconciliation | 16 | 1 | 34527169.125 | 2635000 |
| author-rollup | 16 | 1 | 68452826.25 | 5650000 |
| analytics-overview | 16 | 1 | 1263064 | 400000 |
| popular-posts | 16 | 1 | 582312.1875 | 240000 |
| revision-distribution | 16 | 1 | 614657 | 320000 |
| cohort-overlap | 16 | 1 | 857318 | 400000 |
| dimension-conjunctions | 16 | 1 | 302641.5 | 240000 |
| analytics-dashboard | 16 | 1 | 3017258.9375 | 400000 |
| refresh-analytics-report | 16 | 1 | 3505854.4375 | 880000 |
| post-hint-exact-verification | 16 | 1 | 245892.6875 | 240000 |
| archive-membership-and-retrieval | 16 | 1 | 354873.375 | 345000 |
| archive-range-rejection | 16 | 1 | 669859.5 | 425000 |
| archive-audit-256 | 16 | 1 | 46961333.625 | 480000 |
| archive-rateless-reconciliation | 16 | 18 | 669912930 | 17840000 |
| archive-refresh-and-bounded-import | 16 | 6 | 63355801 | 15120000 |

The discussion interaction contains a topic read, an explicit view, a like change and a reply. Exact audit slices cover 4,096 posts; topic reconciliation covers 128 topics and author rollup covers 256 users. These are bounded slices rather than a scan of all 100,000 posts. The small fixture uses 2,000-post audit slices.

The analytics dashboard combines both distinct-user estimates, popular candidates, five revision quantiles and weighted revision bytes, cohort overlap and four dimension queries. `refresh-analytics-report` also publishes its event snapshot/digest. Sparse source and target archives each contain 4,096 posts, overlap in 4,080 IDs and have exactly 32 signed differences. Reconciliation includes session construction, bounded steps, exact difference verification/read and retirement. Archive refresh includes drop, seal, Fuse/Ribbon/prefix builds and a 256-row Memento import across six calls; that final range index remains partial until the KEEP continuation.

The accuracy checkpoint contains 421,010 immutable accepted events and 100,051 revisions, totaling 52,322,661 revision bytes. Exact host checks independently cover seeded records and likes, content/summary checksums, accepted-event counts/checksum, selected Count-Min frequencies, cohorts, dimensions, archive membership/ranges/fingerprints and decoded differences. A separate Python replay and raw trace audit are retained under [independent reviews](evidence/analytics-2026-10-22/independent-reviews/). Statistical errors below describe this fixed dataset; nominal formulas and fixture guards are not guarantees for arbitrary data.

| Estimate | Exact | Estimated | Observed relative error |
| --- | ---: | ---: | ---: |
| HLL readers | 128 | 127.978688 | -0.016650% |
| ExaLogLog interacting users | 10000 | 10053.588661 | +0.535887% |
| QSketch revision bytes | 52322661 | 54549425.973248 | +4.255833% |
| SetSketch left audience | 66 | 64.550168 | -2.196716% |
| SetSketch right audience | 67 | 64.546924 | -3.661307% |
| SetSketch union | 98 | 96.791642 | -1.233018% |
| SetSketch intersection | 35 | 32.305449 | -7.698716% |

DDSketch uses 1% relative accuracy over positive revision lengths 1–4,096 bytes. The exact/estimated byte pairs for probabilities 0, 0.5, 0.9, 0.99 and 1 are 519/518.094855, 523/518.094855, 523/518.094855, 523/518.094855 and 725/727.904368. The largest observed absolute relative error is 0.937886%. QSketch weights are immutable unique revision identities, not current post lengths.

Count-Min uses four rows of width 2,048 and only 128 nomination candidates. It never underestimated the checked keys, but its frequency estimates are coarse for 100,000 posts: 16 sampled posts with exact frequency four estimate 152–196. Among nominated posts, post 11 estimates 238 versus exact 70, while post 1 estimates 224 versus exact 72. The order can be wrong and candidates are nonexhaustive; this is not an exact global ranking. The complete configuration, seeds, evictions and observed excesses are in [accuracy.json](evidence/analytics-2026-10-22/large/accuracy.json).

OmniSketch uses three attributes, three rows, width 32 and 128 samples. The unconstrained count is exact at 421,010. A rare category-1/view conjunction estimates **0 for an exact 69** (−100%); the post-creation/author-bucket-0 conjunction estimates 5,157.84375 for exact 6,252 (−17.500900%). Rare sampled conjunctions can disappear. No narrow relative-error assertion hides that result. Archive checks report zero false-positive candidates in 38 exact membership probes; this small observed count is not a false-positive-rate guarantee. Every filter positive is verified against exact state.

| Capacity checkpoint | Wasm heap bytes | Stable bytes |
| --- | ---: | ---: |
| Installed | 16842752 | 65536 |
| Populated | 105250816 | 1769472 |
| Before lifecycle | 105250816 | 3473408 |
| After lifecycle | 105250816 | 3473408 |

These are IC capacity/accounting bytes, not live allocation or host RSS. Populated heap is 100.375 MiB; stable capacity rises from 1.6875 MiB after population to 3.3125 MiB with archives and reconciliation. Prepared Wasm is 1,209,460 bytes; its IC binary accounting is 265,104 bytes. Population used 841 bounded committed seed calls; the five sampled seed-call costs are retained without extrapolating a setup instruction total. Host wall latency includes oracle verification and sorting, so it is not a guest-only or network-only latency measure.

Both fixtures pass actual reply and like traps that first change the ordinary forum and derived analytics, then roll the whole IC execution back. Populated same-code KEEP preserves exact records, sketch summaries, completed archives and the target Memento index with 256/4,096 rows imported; 15 bounded calls complete that index after KEEP. A fresh post/analytics event succeeds afterward. An in-progress Rateless session is **not** part of the KEEP fixture; reconciliation sessions finish before upgrade. Native physical reopen, admission/rejection and other source-level checks establish separate properties.

Three separate diagnostic captures read one post, audit 32 posts and probe one post hint. All cost/page ledgers reconcile with zero unexplained instructions. Their bounded physical origin dictionaries are partial, so they do not establish complete stack/source attribution. They are not substituted for the 16-sample rows.

Final prepared Wasm SHA-256: `b2116a1eb24d666f636d920102ddca7cb6674696b713c08240e6aa8993a35045`. Qualified PocketIC SHA-256: `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`. The build records parent commit `a65d1b8012900388d8da1e9fc9c27eb0733533ab` plus exact dirty/new application and SDK input bytes; commit identity alone does not describe this new app. The canonical manifest and 473-file exact source archive are portable [artifact evidence](evidence/analytics-2026-10-22/artifacts/). Node `v24.11.1` and pic-js `0.16.1` are pinned in the host/server receipts. No server executable or build cache is included.

Run `python3 research/benchmarks/forum/evidence/analytics-2026-10-22/verify.py` from any directory to verify portable checksums, source contents, prepared artifact/module pins, all complete row totals/fees/cycles and profile ledgers. The [publisher](evidence/analytics-2026-10-22/publish.py) copies explicit completed input runs; it is not needed by the application harness. [Small evidence](evidence/analytics-2026-10-22/small/results.json.gz), [large evidence](evidence/analytics-2026-10-22/large/results.json.gz), [native receipt](evidence/analytics-2026-10-22/native/receipt.json), and [packet manifest](evidence/analytics-2026-10-22/FILES.json) retain the checks and limits.

Earlier failed host assertions, partial traces and the insufficient selected-inventory request allowance remain in the ignored experiment area; their causes and final correction are recorded in the [experiment notes](../../experiments/2026-10-22-forum-analytics/README.md). Their old-artifact numbers are not relabeled as this final baseline. No SDK or RRT optimization is claimed.
