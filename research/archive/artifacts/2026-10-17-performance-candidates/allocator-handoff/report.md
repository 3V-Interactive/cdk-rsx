# allocator-handoff

**10-cohort EXPLORATORY one-trial screen; not a full suite or merged publication.** Composition: **standalone**. Grouped allocation handoff only; SDK, metadata, Map algorithms unchanged Base commit: `acbb2d7b46bbf7d06575b63801cc26e57fffd836`.

The gate has 548 cases and 548 verified samples. Its counter/memory repetition is unestablished: this is a single-trial screen. The independent Map point matrix uses three trials per case. These subsets do not establish a full-suite result.

Body includes root admission/finalization; inner covers service/collection work. They are separate measured intervals, not whole IC-call instruction totals. Batch rows are totals for their declared batch.

| Gate reference | Candidate / reference trials | Body improved / regressed / unchanged | Inner improved / regressed / unchanged |
|---|---:|---:|---:|
| baseline | 1 / 3 | 80 / 6 / 462 | 80 / 6 / 462 |

Baseline deltas describe the complete candidate composition; previous-candidate deltas isolate the step from that recorded checkpoint. Cohort profiles can differ between candidates, so their row counts are not an application speedup.

## Map points against baseline (100,000 entries)

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new position median | 667,714 | 667,714 | 0 | 572,537 | 572,537 | 0 |
| map / retained | 100,000 | lookup-hit position median | 395,563 | 395,563 | 0 | 303,422 | 303,422 | 0 |
| map / retained | 100,000 | lookup-miss position median | 357,691 | 357,691 | 0 | 265,550 | 265,550 | 0 |
| map / stable | 100,000 | insert-new position median | 717,382 | 717,382 | 0 | 621,995 | 621,995 | 0 |
| map / stable | 100,000 | lookup-hit position median | 288,970.5 | 288,970.5 | 0 | 196,371.5 | 196,371.5 | 0 |
| map / stable | 100,000 | lookup-miss position median | 291,168 | 291,168 | 0 | 198,569 | 198,569 | 0 |

Tail, historical split candidate and batch totals

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 100,000 | insert-new-batch32-append | 3,210,716 | 3,205,870 | -4,846 | 3,115,550 | 3,110,704 | -4,846 |
| map / retained | 100,000 | insert-new-batch32-neighbor | 3,583,277 | 3,582,919 | -358 | 3,488,111 | 3,487,753 | -358 |
| map / retained | 100,000 | insert-new-batch32-scatter | 11,044,213 | 11,039,009 | -5,204 | 10,949,047 | 10,943,843 | -5,204 |
| map / retained | 100,000 | insert-new-rank-99999 | 630,897 | 630,897 | 0 | 535,720 | 535,720 | 0 |
| map / retained | 100,000 | insert-new-split-candidate-rank-325 | 1,095,804 | 1,095,446 | -358 | 1,000,627 | 1,000,269 | -358 |
| map / stable | 100,000 | insert-new-batch32-append | 3,728,702 | 3,725,669 | -3,033 | 3,633,326 | 3,630,293 | -3,033 |
| map / stable | 100,000 | insert-new-batch32-neighbor | 4,105,929 | 4,105,737 | -192 | 4,010,553 | 4,010,361 | -192 |
| map / stable | 100,000 | insert-new-batch32-scatter | 10,604,180 | 10,600,955 | -3,225 | 10,508,804 | 10,505,579 | -3,225 |
| map / stable | 100,000 | insert-new-rank-99999 | 723,700 | 723,700 | 0 | 628,313 | 628,313 | 0 |
| map / stable | 100,000 | insert-new-split-candidate-rank-325 | 1,270,584 | 1,270,392 | -192 | 1,175,197 | 1,175,005 | -192 |

All point regressions in either interval

No rows regress in either measured interval.

## All gate regressions against baseline in either interval

| Collection / placement | Size | Operation | Old body | New body | Body delta | Old inner | New inner | Inner delta |
|---|---:|---|---:|---:|---:|---:|---:|---:|
| map / retained | 10,000 | new | 258,895 | 259,023 | 128 | 161,530 | 161,658 | 128 |
| map / stable | 10,000 | new | 416,670 | 416,798 | 128 | 318,861 | 318,989 | 128 |
| set / retained | 100 | new-empty | 271,028 | 271,156 | 128 | 173,657 | 173,785 | 128 |
| set / stable | 100 | new-empty | 425,782 | 425,910 | 128 | 328,081 | 328,209 | 128 |
| set / retained | 10,000 | new-empty | 271,028 | 271,156 | 128 | 173,657 | 173,785 | 128 |
| set / stable | 10,000 | new-empty | 426,003 | 426,131 | 128 | 328,201 | 328,329 | 128 |

## Population memory

Store committed allocation counters and IC Wasm/stable capacities overlap; do not add them together. They do not measure temporary peaks or dirty pages.

190 population-memory comparison rows are unchanged. All metrics and trial counts remain in the CSV.

## Exact inputs

- [summary.json](../../../../bench/results/2026-10-17-allocator-handoff/comparison/summary.json) — `ea17255fb04ddada365797d82278483e472b817685fbe1a7b77f7af86c014e82`
- [instructions.csv](../../../../bench/results/2026-10-17-allocator-handoff/comparison/instructions.csv) — `2dfb3090584d0fc7eb8a4f897f27713d3475da2e46434c90c11a9a3d8f2384c3`
- [population-memory.csv](../../../../bench/results/2026-10-17-allocator-handoff/comparison/population-memory.csv) — `17b55b31a7c509ae7c345a1840dd6f89678ece176c8214623428a8f725856013`
- [journal-cleanup.json](../../../../bench/results/2026-10-17-allocator-handoff/comparison/journal-cleanup.json) — `0d1c89cc3a2813fa5b75a5eb9e9eea07123f0e73f725b7904aef8d7164181e14`
- [plan.json](../../../../bench/results/2026-10-17-allocator-handoff/plan.json) — `1b371abf7754059bb7246cbc9672921d9656ddb2f4f1be219699d222270b34eb`
- [execution.json](../../../../bench/results/2026-10-17-allocator-handoff/execution.json) — `4c96e42cdae45749957a7d4e30080c2360a4c95b9293647ffd4c3fe14d90eff5`
- [candidate-run.json](../../../../bench/results/2026-10-17-allocator-handoff/candidate-run.json) — `b9b8d54d6103ba8aaf7d694929bec1461f5d48e1db2d8ad56e20fddf5625f0e1`
- [source-manifest.json](../../../../bench/results/2026-10-17-allocator-handoff/source-manifest.json) — `84e479e2e7f3a5c312be9d5d14e93af41884c0190be3c446a9a1649330625bfb`
- [compiler-input-audit.json](../../../../bench/results/2026-10-17-allocator-handoff/compiler-input-audit.json) — `7d85066631ff08acf57765077f0451a1368a0457626aaec295541360bb029e4d`
- [candidate.json](../../../../bench/results/2026-10-17-allocator-handoff/candidate-inputs/candidate.json) — `da3c60013a5582efe8e09afcdc56f432e155f2fbf11d0ec51c0494c2057058ef`
- [points-comparison.json](points-comparison.json) — `ab52098c56214eac299b9f6b22689a2f1207aca1822c7baa4226b265430bb62f`
- [api.json](../../../../bench/results/2026-10-16-234007/merged/api.json) — `6b668a6e91faf728c38b9823c402f00232a2fa6426ca0c048b59a923c6e2d505`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-retained/results.json) — `981d51e763e661c8ec420162c77b81a5022d69a7a66afd4f6bba9e5cf241c815`
- [results.json](points/new-retained/results.json) — `da3cf8e3d7e4348b56f0fefcf2eb8d4e37a9c845605a1082eb6b7412d166e5b0`
- [results.json](../../2026-10-16-compact-private-access/points-candidate/new-stable/results.json) — `332b05bc23df136599b2b610c879fa2e75591f4093ce5f34cbbd6b30ac5a1e59`
- [results.json](points/new-stable/results.json) — `adee8f1816acbcc9ab706d56a62608b045b8ffe41dccdb5518cec8c78c54fa09`

Report helper SHA-256: `5749dd033aac462667e9b43d7a6041f2609c78eaedba3439c2b48468de2f5f67`. Raw measurements and frozen candidate identity were read only.
