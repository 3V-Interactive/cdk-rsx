# Forum application design measurements — 22 October 2026

All figures below are complete mean instructions in millions, including page fees, on the unchanged Large 100k fixture and immutable c5 SDK accepted as d69. The five-call discussion and six-call analytics means are per interaction; other means are per public call. [Portable catalog](evidence/apps-2026-10-22/catalog.json), [method CSV](evidence/apps-2026-10-22/methods.csv), [source manifest](evidence/apps-2026-10-22/source-manifest.json) and [experiment decisions](../../experiments/2026-10-22-forum-app-layouts/README.md) preserve scope and regressions.

Completed final64 records: dense-combined-exact-borrowed (`8d39b6d5c1e8`), likes-combined-exact-inline4 (`8c00f61d9f79`), likes-combined-retained-bloom (`49062cdf4dbe`). All three passed Small, the original 64 ordinary/dashboard32/heavy16 schedules, both real mutation traps, and same-code KEEP after 64 hot-post admissions/retries. Only the full API candidate is compared by complete original DTO digests; the counts-only pair uses its declared independent command models.

## Final64: direct historical controls

| Complete workload, M instructions | Rust heap | Rust stable structures | Motoko | Final full API exact |
| --- | ---: | ---: | ---: | ---: |
| reply | 12.681 | 5.197 | 7.159 | 2.430 |
| like-add | 9.124 | 3.837 | 5.620 | 1.035 |
| post-get | 7.755 | 2.383 | 4.903 | 0.907 |
| topic-read | 11.040 | 4.292 | 7.089 | 1.524 |
| Five-call discussion | 53.764 | 18.995 | 30.121 | 7.132 |
| content-audit | 121.128 | 533.366 | 1,687.105 | 116.829 |
| topic-reconciliation | 45.728 | 114.240 | 947.031 | 33.176 |
| author-rollup | 78.996 | 223.213 | 2,093.188 | 67.002 |

The original 23-method business contract and Large fixture are retained in the full API candidate. These are whole-application comparisons: historical Rust uses wasm32/Candid (stable structures 0.7.2), Motoko uses Candid/EOP, and RSX uses its pinned wasm64 compiler, bounded Wire and Nyxus. Compiler, codec, data layout and measurement date differ; these figures do not isolate a storage-engine cause. The unchanged historical rows and artifact identities are copied by hash from the [tracked canonical control CSV](evidence/apps-2026-10-22/historical-controls.csv), whose original provenance remains in the [prior report](benchmark-sdk-2026-10-22.md). Heap deliberately loses state on upgrade; the persistent arms retain it.

## Final64: same API exact candidate

| Method | Baseline complete M | Final exact M | Delta | Final heap fee M |
| --- | ---: | ---: | ---: | ---: |
| category-create | 1.679 | 1.690 | +0.62% | 1.657 |
| topic-create | 3.661 | 2.799 | -23.55% | 2.719 |
| reply | 3.179 | 2.430 | -23.56% | 2.371 |
| post-edit-grow | 2.076 | 1.817 | -12.48% | 1.742 |
| like-add | 1.806 | 1.035 | -42.65% | 1.021 |
| like-idempotent | 1.568 | 0.874 | -44.24% | 0.861 |
| like-remove | 1.816 | 1.035 | -42.98% | 1.021 |
| post-get | 1.531 | 0.907 | -40.74% | 0.858 |
| topic-read | 2.256 | 1.524 | -32.46% | 1.134 |
| author-posts | 5.147 | 3.492 | -32.14% | 3.115 |
| content-audit | 155.019 | 116.829 | -24.64% | 7.950 |
| topic-reconciliation | 36.413 | 33.176 | -8.89% | 2.740 |
| author-rollup | 74.104 | 67.002 | -9.58% | 5.670 |
| mixed-discussion | 10.807 | 7.132 | -34.01% | 6.603 |

All 29 scored sequences, including the five-call interaction, match the accepted final64 control's complete response digests and final counters. The selected composition is dense-row plus exact inline4/overflow likes plus the borrowed full-byte audit. Category creation regresses 0.62%; noop and stats instruction means tie. All rows, units, bytes, fees and latency remain in the [complete exact CSV](evidence/apps-2026-10-22/finalists-64/same-api-exact.csv).

The five-call interaction uses 7.131901M complete instructions and 6.6025M included heap fees per interaction, versus 10.806858M and 10.2175M in the control. The corresponding candidate per-public-call values are 1.426380M and 1.3205M. Grown heap capacity after population is 100.3125 MiB versus the baseline's 114.6875 MiB; this is a capacity/high-water observation, not live allocation or RSS.

## Final64: separate counts-only pair

| Method | Exact counts4 M | Retained Bloom M | Bloom delta | Heap fee M, both |
| --- | ---: | ---: | ---: | ---: |
| like-add | 1.035090 | 1.035168 | +0.0075% | 1.0212 |
| like-idempotent | 0.874640 | 0.874789 | +0.0170% | 0.8612 |
| post-get | 0.523634 | 0.523634 | +0.0000% | 0.4800 |
| topic-read | 1.131929 | 1.131929 | +0.0000% | 0.7562 |
| content-audit | 116.795956 | 116.796656 | +0.0006% | 7.9500 |
| mixed-discussion | 6.405898 | 6.405976 | +0.0012% | 5.8975 |

Both variants remove unlike and liked_by_me. Bloom add/retry costs are essentially tied with exact inline4; the final add difference is only 78 instructions (+0.0075%). Grown heap capacity is 100.3125 MiB for exact counts4 and 93.3125 MiB for Bloom. The 7 MiB difference is capacity/high water, not proven live allocation. Bloom suppresses four legitimate first admissions in the original 300,000-attempt seed; exact counts4 suppresses none. Admitted counts, sequence-dependent fields and later checksums use each artifact's exact independent command model, so complete DTO equality between this pair or with the full API is not required. The [pair CSV](evidence/apps-2026-10-22/finalists-64/counts-only-pair.csv) and [frozen selection](evidence/apps-2026-10-22/finalists-64/frozen/selection.json) preserve this boundary and every artifact/source/host hash. Query dirty-page evidence is unavailable: public derived CSV cells are blank/null, while the unchanged frozen source reports retain their raw exported zeros only as provenance.

In the separate final-artifact [64-user hot-post supplement](evidence/apps-2026-10-22/finalists-64/frozen/hotpost.csv), exact counts4/Bloom add means are 1.140628M/1.002619M and retry means 0.921080M/0.842239M. All 64 new admissions, all 64 retries and subsequent KEEP pass. This skewed overflow workload is distinct from the balanced ordinary sample above.

## Exploratory16: same API representation and borrowed audit

| Variant | topic-create | reply | like-add | like-idempotent | content-audit | mixed-discussion |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| accepted-baseline-validation-only | 3.712 | 3.268 | 1.940 | 1.586 | 155.019 | 11.043 |
| dense-row | 2.803 | 2.412 | 1.603 | 1.250 | 142.590 | 8.228 |
| dense-split | 3.117 | 2.587 | 1.623 | 1.270 | 140.360 | 8.515 |
| likes-exact-inline4 | 3.612 | 3.397 | 1.371 | 1.209 | 155.008 | 10.006 |
| dense-audit-borrow | 2.803 | 2.412 | 1.603 | 1.250 | 116.839 | 8.228 |


Dense-row is the selected broad layout. Split raises 21 sequences relative to row; lazy category materialization gives only an approximately 2-instruction combined-pair difference at equal heap fees and is rejected. The borrowed visitor isolates audit behavior: 142.589807M→116.839408M with identical 7.960M heap fee; all other 28 means/fees and all 29 response digests tie. Source 69b41862 and artifact 4f3e700b are different identities, both pinned in the source manifest. Isolated16 and final64 means use different mutation schedules and are not interchanged.

## Exploratory16: relaxed counts-only product contract

| Variant | like-add | like-idempotent | post-get | topic-read | mixed-discussion |
| --- | ---: | ---: | ---: | ---: | ---: |
| likes-exact-counts | 1.862 | 1.360 | 0.764 | 1.529 | 9.580 |
| likes-exact-inline4-counts | 1.371 | 1.209 | 0.764 | 1.529 | 9.233 |
| likes-retained-bloom | 1.371 | 1.210 | 0.764 | 1.529 | 9.233 |
| likes-minima-bloom | 1.452 | 1.210 | 0.764 | 1.519 | 9.229 |


These variants remove unlike and liked_by_me; shared read savings against full API therefore include removed work. Inline4 add/retry 1.370716M/1.209412M essentially match retained Bloom 1.370794M/1.209561M. Earlier inline3 spills at the fourth like. Bloom is considered for capacity and hot skew with honest error, not a demonstrated normal-path instruction advantage over inline4. With unchanged 1 MiB sizing, legitimate first-attempt suppressions are 4/300k, 259/600k and 13,046/1.2m; 100k unseen positive probes are 5, 234 and 5,629 respectively. Admitted retries never increment. These are observed deterministic rates, not arbitrary-input guarantees.

## Exploratory16: cold storage engine attribution

| Variant | post-get | author-posts | content-audit | topic-reconciliation | author-rollup |
| --- | ---: | ---: | ---: | ---: | ---: |
| cold-minima | 1.281 | 3.293 | 191.808 | 48.997 | 99.439 |
| cold-hotmeta | 1.306 | 4.017 | 191.338 | 48.597 | 97.958 |
| cold-native | 1.319 | 4.728 | 189.813 | 47.047 | 94.358 |
| cold-hylix | 1.935 | 4.805 | 174.173 | 48.050 | 94.030 |


A=cold-minima, B=cold-hotmeta, C=cold-native. A/B isolates metadata; B/C isolates body engine. A/C changes both. Minima body storage reduces B/C author-post query cost by about 15% but regresses heavy work. Populated heap/stable MiB are A 32.19/58.50, B 37.19/55.00, C 157.81/0.063 and Hylix 38.31/105.75. Capacity is not live allocation. The separate qualified span-reader IC rows below remain exploratory16.

## Exploratory16: new analytics, including mutation work

| Variant | reply | post-edit-grow | like-add | like-remove | mixed-discussion |
| --- | ---: | ---: | ---: | ---: | ---: |
| accepted-baseline-validation-only | 3.268 | 2.061 | 1.940 | 1.930 | 11.043 |
| analytics-exact | 4.155 | 2.956 | 3.378 | 2.637 | 13.389 |
| analytics-minima | 4.156 | 2.968 | 2.895 | 2.662 | 12.887 |
| analytics-native | 3.996 | 2.782 | 2.788 | 2.617 | 12.594 |
| analytics-dense-native | 3.790 | 2.431 | 2.416 | 2.265 | 12.026 |


All original full-audit work remains exact. Live topic 128-row and author 256-row metrics, lifetime analytics snapshots and the six-call mutation+metrics interaction are new capabilities; complete costs/errors are in methods/results. They do not scan the same bytes, join the same fields or publish the same snapshots as the full audit. Initial native sketches add 22.3% reply, 35.0% edit, 43.7% like-add and 35.6% unlike cost versus the matched ordinary baseline. Minima lifetime snapshots are about 4.2% cheaper than native while normal writes/discussion are worse. Native six-call cost is 14.078773M complete / 13.505M heap per interaction, or 2.250833M heap per public call. The completed dense metric rows are a separate exploratory16 follow-up.

The recorded approximate workload's maximum reader error is about 5.0%, quantile value error about 0.1054%, and sampled Count-Min overestimate 156. Low true frequencies make relative CMS errors large. Candidate recall has a threshold contract; no exact top16 or precise per-post count is fabricated. New capabilities retain exact current counters and authorization.

## Late exploratory16 follow-ups

| Variant | post-get | author-posts | content-audit | topic-reconciliation | author-rollup |
| --- | ---: | ---: | ---: | ---: | ---: |
| accepted-baseline-validation-only | 1.532 | 5.112 | 155.019 | 36.413 | 74.104 |
| cold-span-minima | 1.294 | 3.928 | 141.899 | 37.609 | 76.284 |
| cold-span-native | 1.305 | 4.632 | 139.131 | 35.736 | 71.713 |


The span pair changes only the body storage engine. It visits exact complete byte spans with one reused workspace and preserves edits/UTF-8, including a codepoint bisected at 4 KiB. All 29 original output digests, Small, KEEP and trap checks pass. Minima/native audit costs are 141.898902M/139.130516M, topic reconciliation 37.609099M/35.736427M and author rollup 76.284172M/71.712621M. Minima still costs more heavy instructions; grown heap/stable capacity is 37.1875/55 MiB versus 157.8125/0.0625 MiB.

| Variant | live-topic-metrics | live-author-metrics | lifetime-analytics-snapshot | mutation-and-live-metrics |
| --- | ---: | ---: | ---: | ---: |
| analytics-native | 2.625 | 3.011 | 1.443 | 14.079 |
| analytics-dense-native | 1.590 | 2.241 | 1.433 | 12.865 |


The last column is a six-call interaction; the three metric snapshots are single public queries. Dense analytics keeps the native sketches and replaces exact metric maps with ordered dense vectors. Its 12.864901M six-call result remains a new-capability contract, not a full-audit substitute. These late screens are not final64 repetitions.

Pending IC follow-ups at this snapshot: none. Completed late follow-up rows are indexed in the catalog and remain exploratory16.

## Qualification and limits

Full Small, real mutation/trap rollback, same-code KEEP, output/work digests and complete attempt/disposition rows are preserved per artifact. Failed host provenance and compiler attempts remain in qualification-attempts.json.gz. Missing stable-fee export is null, never zero; complete totals still include stable charges. Exported heap fees/body intervals are components or overlapping intervals, not extra totals. Interaction fees are recomputed from frozen totals divided by interaction count; raw per-call fee means remain labelled separately. The published canonical final64 baseline CSV already uses the correct interaction denominator and needs no historical correction. Local p50/p95 can reflect host contention. Seed setup samples include full filter initialization where present but are not extrapolated into a total population instruction claim. No whole-SDK/RRT or separate epoch-prototype qualification follows from these app measurements.
