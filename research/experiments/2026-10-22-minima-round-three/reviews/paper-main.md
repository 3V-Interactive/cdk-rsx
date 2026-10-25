# Paper measurement review: b20 → selected Main17c8cec7

Saved-result review: **PASS_SAVED_RESULT_BUSINESS_AND_COST_REVIEW**. All 32 scenarios match inputs/population, and all 1,082 saved business reply comparisons match (1,024 primary, 26 profile and 32 IO). Only body instruction and software traffic counters are excluded; traffic differences are retained below. The two artifacts are independently pinned.

Complete primary instructions: **1,436,280,997 → 1,217,366,343 (-15.2418%)** for the fixed 32-row/32-sample mixture. 0 rows regress. Heap-page charges: 737,280,000 → 737,280,000.

## Per-function results

Means are complete instructions per call; page charges are included. Scalar→bulk rows include caller preparation/sorting in the measured body.

| Scenario | Before | Main | Change | Heap before→after |
| --- | ---: | ---: | ---: | ---: |
| ribbon-query | 735,761.75 | 735,651.25 | -0.0150% | 720,000→720,000 |
| ribbon-query-32 | 897,286.31 | 893,620.31 | -0.4086% | 720,000→720,000 |
| rateless-progress-1 | 902,488.69 | 900,952.19 | -0.1703% | 720,000→720,000 |
| rateless-progress-32 | 1,063,901.69 | 1,039,467.47 | -2.2967% | 720,000→720,000 |
| memento-point | 758,054.78 | 757,707.78 | -0.0458% | 720,000→720,000 |
| memento-range-32 | 2,135,899.50 | 2,124,782.50 | -0.5205% | 720,000→720,000 |
| set-sketch-estimate | 970,872.56 | 968,629.56 | -0.2310% | 720,000→720,000 |
| set-sketch-duplicate-32 | 3,924,425.28 | 3,194,080.94 | -18.6102% | 720,000→720,000 |
| breadcrumb-point | 733,973.09 | 733,730.09 | -0.0331% | 720,000→720,000 |
| breadcrumb-count-32 | 856,689.50 | 848,913.50 | -0.9077% | 720,000→720,000 |
| qsketch-estimate | 965,984.56 | 962,716.56 | -0.3383% | 720,000→720,000 |
| qsketch-duplicate-32 | 4,433,666.88 | 3,818,670.56 | -13.8711% | 720,000→720,000 |
| omni-sketch-conjunction | 764,131.09 | 763,368.09 | -0.0999% | 720,000→720,000 |
| omni-sketch-conjunction-8 | 1,225,104.69 | 1,219,000.69 | -0.4982% | 720,000→720,000 |
| ddsketch-query | 750,001.75 | 749,758.75 | -0.0324% | 720,000→720,000 |
| ddsketch-query-32 | 787,827.16 | 787,584.16 | -0.0308% | 720,000→720,000 |
| exaloglog-estimate | 1,082,461.56 | 996,009.56 | -7.9866% | 720,000→720,000 |
| exaloglog-duplicate-32 | 751,324.16 | 750,939.16 | -0.0512% | 720,000→720,000 |
| zor-query | 736,639 | 736,512.25 | -0.0172% | 720,000→720,000 |
| zor-query-32 | 943,146.91 | 939,129.91 | -0.4259% | 720,000→720,000 |
| aeris-point | 774,455.41 | 774,108.41 | -0.0448% | 720,000→720,000 |
| aeris-range-32 | 2,116,954.12 | 2,105,850.12 | -0.5245% | 720,000→720,000 |
| graph-cutset-cut | 880,242.62 | 878,165.56 | -0.2360% | 720,000→720,000 |
| graph-cutset-cut-8 | 2,012,236.62 | 1,029,173.44 | -48.8543% | 720,000→720,000 |
| phobic-query | 733,650.59 | 733,546.59 | -0.0142% | 720,000→720,000 |
| phobic-query-32 | 845,910.47 | 842,582.47 | -0.3934% | 720,000→720,000 |
| set-sketch-joint | 1,436,715.56 | 1,432,233.56 | -0.3120% | 720,000→720,000 |
| ribbon-query-8 | 834,145.34 | 833,251.59 | -0.1071% | 720,000→720,000 |
| memento-point-32 | 1,626,574.47 | 1,615,457.47 | -0.6835% | 720,000→720,000 |
| breadcrumb-point-32 | 857,841.50 | 850,065.50 | -0.9065% | 720,000→720,000 |
| omni-sketch-conjunction-32 | 1,982,999.22 | 1,958,583.22 | -1.2313% | 720,000→720,000 |
| graph-cutset-cut-32 | 5,362,414.31 | 1,068,455 | -80.0751% | 720,000→720,000 |

## IO diagnostics

These software provider counts are separate from IC API/page fees. Changed counters are listed; all 32 diagnostic business replies were also compared.

| Scenario | Read calls | Read bytes | Write calls | Write bytes |
| --- | ---: | ---: | ---: | ---: |
| set-sketch-estimate | 1→1 | 4,096→2,048 | 0→0 | 0→0 |
| set-sketch-duplicate-32 | 32→1 | 131,072→2,048 | 0→0 | 0→0 |
| qsketch-estimate | 1→1 | 4,096→1,024 | 0→0 | 0→0 |
| qsketch-duplicate-32 | 32→1 | 131,072→1,024 | 0→0 | 0→0 |
| graph-cutset-cut-8 | 141→31 | 571,392→126,976 | 0→0 | 0→0 |
| set-sketch-joint | 2→2 | 8,192→4,096 | 0→0 | 0→0 |
| graph-cutset-cut-32 | 522→32 | 2,107,392→129,024 | 0→0 | 0→0 |

## Scope and qualification

All 13 bounded profile instruction/page ledgers reconcile with zero unexplained instructions and complete page details. Nonzero observer deltas: none. Partial physical stack attribution: none in these bounded captures. The historical baseline Exa capture remains partial. Current completeness is bounded physical Wasm attribution, not complete Rust/inline origins or separate physical stack profiles for every bulk row. All 9 saved lifecycle stages pass; the owned shutdown receipt records exit 0 and temporary-directory removal.

Memory capacity/accounting before→after: Wasm 16842752→16842752B, stable 1900544→1900544B; installed binary 661434→678238B. These are capacity/accounting values, not live allocations/RSS.

Paper-owned edits affect Exa coefficient construction, Set/Q active spans and prepared batches, and Graph prefix batches. The remaining 9 paper families have no paper-owned algorithm edit in this cohort; their per-row results include shared engine/hash/codegen effects. No isolated per-technique causal claim is made. Deferred hypotheses remain in [notes.md](../author-notes/paper-families.md).

Baseline result SHA `46eeefdf852251b29bacca58d3ac33020dde0a6e26b7a1f4e496af404e7ab723`; primary Wasm `79602cb7dcba246c8fe2f43b64cd9f21428214953c51fa07c5dd25ade74f89fa`.

Actual Main result SHA `d9051158d25d75b05379ff4c310f082a25d46d603c1a9084bc6c3e32c79b2a10`; primary Wasm `f7fcfc639080114eff192379164558cd8701023e79fdb47a55e06d9a51ea7e5c`.

Independent candidate combined-source review (adbbacc8) SHA `8a91899ce5a0a90bc47e0eee616d2c49f22e58d8bab4e160c82c9c5ac66faeb5`. Main17c8 changes from adbbacc8 are the baseline HLL restoration/tests and four documentation files; all paper and engine production files are unchanged. Main artifacts and results are independently pinned. This saved-result review is separate from full raw/source-archive qualification.

Companion files: [JSON](paper-main.json), [CSV](paper-main.csv). Primary source/result and original control paths are pinned there. No source edit, build or additional benchmark was performed for this review.

Main vs candidate adbbacc8: 0 primary metric differences across all 32 rows (complete instructions, heap fees/regions, and body counter summaries), 0 business-reply differences, 0 diagnostic traffic differences, and 0 profile-ledger differences. Main Wasm `f7fcfc639080114eff192379164558cd8701023e79fdb47a55e06d9a51ea7e5c` and candidate `4723456d44591d60d7c02f1948debee5b2e2950006a15169474c67e24f3d95a5` are distinct artifacts; these are separate actual runs.
