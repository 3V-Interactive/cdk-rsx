# Selected R4 actual Main paper review

**PASS_SAVED_RESULT_REVIEW**. All 32 matched scenarios retain population, request order and logical work. Exact business comparisons: 1024 primary +26 profile +32 IO=1082; mismatches:0. Only body/software traffic counters are excluded.

Complete primary instructions:1,217,366,343→1,160,921,251 (-4.6367%), fixed32-row/32-sample mix. Heap-page fees:737,280,000→737,280,000. Regressions:none.

| Scenario | Before | Current | Change | Heap before→after |
| --- | ---: | ---: | ---: | ---: |
| ribbon-query | 735,651.25 | 735,574.75 | -0.0104% | 720,000→720,000 |
| ribbon-query-32 | 893,620.31 | 891,082.31 | -0.2840% | 720,000→720,000 |
| rateless-progress-1 | 900,952.19 | 899,921.69 | -0.1144% | 720,000→720,000 |
| rateless-progress-32 | 1,039,467.47 | 1,021,620.47 | -1.7169% | 720,000→720,000 |
| memento-point | 757,707.78 | 747,903.84 | -1.2939% | 720,000→720,000 |
| memento-range-32 | 2,124,782.50 | 1,541,702.09 | -27.4419% | 720,000→720,000 |
| set-sketch-estimate | 968,629.56 | 968,557.56 | -0.0074% | 720,000→720,000 |
| set-sketch-duplicate-32 | 3,194,080.94 | 3,194,008.94 | -0.0023% | 720,000→720,000 |
| breadcrumb-point | 733,730.09 | 733,658.09 | -0.0098% | 720,000→720,000 |
| breadcrumb-count-32 | 848,913.50 | 846,609.50 | -0.2714% | 720,000→720,000 |
| qsketch-estimate | 962,716.56 | 962,644.56 | -0.0075% | 720,000→720,000 |
| qsketch-duplicate-32 | 3,818,670.56 | 3,562,669.56 | -6.7039% | 720,000→720,000 |
| omni-sketch-conjunction | 763,368.09 | 762,936.09 | -0.0566% | 720,000→720,000 |
| omni-sketch-conjunction-8 | 1,219,000.69 | 1,215,544.69 | -0.2835% | 720,000→720,000 |
| ddsketch-query | 749,758.75 | 749,686.75 | -0.0096% | 720,000→720,000 |
| ddsketch-query-32 | 787,584.16 | 787,512.16 | -0.0091% | 720,000→720,000 |
| exaloglog-estimate | 996,009.56 | 995,937.56 | -0.0072% | 720,000→720,000 |
| exaloglog-duplicate-32 | 750,939.16 | 750,867.16 | -0.0096% | 720,000→720,000 |
| zor-query | 736,512.25 | 736,424.50 | -0.0119% | 720,000→720,000 |
| zor-query-32 | 939,129.91 | 936,348.91 | -0.2961% | 720,000→720,000 |
| aeris-point | 774,108.41 | 757,157.22 | -2.1898% | 720,000→720,000 |
| aeris-range-32 | 2,105,850.12 | 1,578,732.03 | -25.0311% | 720,000→720,000 |
| graph-cutset-cut | 878,165.56 | 876,948.31 | -0.1386% | 720,000→720,000 |
| graph-cutset-cut-8 | 1,029,173.44 | 1,027,038.19 | -0.2075% | 720,000→720,000 |
| phobic-query | 733,546.59 | 733,474.59 | -0.0098% | 720,000→720,000 |
| phobic-query-32 | 842,582.47 | 840,278.47 | -0.2734% | 720,000→720,000 |
| set-sketch-joint | 1,432,233.56 | 1,432,089.56 | -0.0101% | 720,000→720,000 |
| ribbon-query-8 | 833,251.59 | 832,632.84 | -0.0743% | 720,000→720,000 |
| memento-point-32 | 1,615,457.47 | 1,300,518.97 | -19.4953% | 720,000→720,000 |
| breadcrumb-point-32 | 850,065.50 | 847,761.50 | -0.2710% | 720,000→720,000 |
| omni-sketch-conjunction-32 | 1,958,583.22 | 1,944,759.22 | -0.7058% | 720,000→720,000 |
| graph-cutset-cut-32 | 1,068,455 | 1,066,187 | -0.2123% | 720,000→720,000 |

All 13 bounded profile ledgers reconcile with zero unexplained instructions, complete page details and zero observer delta. Partial physical stack attribution:none in these bounded profiles. Bulk rows have no separate physical profile in this 13-profile suite. All 9 lifecycle stages pass; 0 saved lifecycle value differences. Owned shutdown exit0 and temporary instance removed.

Changed software IO rows:none. All 32 diagnostic business replies match. Software IO counters do not enumerate all IC APIs or determine page fees. Non-heap-page remainder is not pure computation.

Capacity/accounting before→after: Wasm 16842752→16842752B; stable 1900544→1900544B; installed binary 678238→678097B. These are not live allocations/RSS.

Selected Main retains Memento/Aeris decoding and Q batch guard. The Set cache and Omni loop were rejected: candidate Set duplicate-32 regressed 0.7206%; Omni conjunction 1/8/32 regressed 0.0426/0.2249/0.5657%, all with unchanged 720k heap fees. Their full candidate evidence remains in measured-review.json. Selected Main restores all three loser source/test files exactly to EA; main-source-selection.json proves this and the exact retained paper commits. The other 10 families contain no paper-owned algorithm edit here; their measured effects include combined engine/codegen. Per-technique attribution requires isolated artifacts.

Before Wasm:f7fcfc639080114eff192379164558cd8701023e79fdb47a55e06d9a51ea7e5c; current:37b1ddfc4c73c7f0b35f67ceb7cd584a6a07d0ac55b76fbb16277fa3cc91c038. Exact result/artifact/shutdown pins, every IO delta and profile scope are in the companion JSON. Full raw/source qualification is separately owned.

[JSON](main-measured-review.json), [CSV](main-measured-review.csv), [candidate notes](notes.md).
