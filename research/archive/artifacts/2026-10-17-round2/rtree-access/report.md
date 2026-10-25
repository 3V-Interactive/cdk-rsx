# RTree admitted descendant access: standalone screen

Shortlisted for combined qualification. One candidate trial covers all132 cases across100/10,000/100,000 entries and both placements against the accepted005041 three-trial medians.101 body and inner rows improve;31 regress. All114 population-memory rows are unchanged.28 native executions passed, including cursor authority, reuse, condense and rollback checks. Map source was unchanged and its points were not rerun.

Read cases use immutable access inside update calls. Body includes scope entry/exit but excludes Candid and host verification; inner excludes scope entry/exit. These are complete case totals, not whole IC-call costs. Full paged scans advance an in-memory cursor within one update; they are not client-decoded pagination across messages. Transient frame admission survives those in-call pages, while decoded cursors readmit their frames.

## 100,000 entries

| Placement | Operation | Old body | New body | Change | Old inner | New inner |
|---|---|---:|---:|---:|---:|---:|
| retained | insert-batch | 4,479,921 | 3,685,196 | -17.740% | 4,393,334 | 3,599,445 |
| retained | insert-duplicate | 1,602,366 | 1,569,744 | -2.036% | 1,516,470 | 1,483,848 |
| retained | insert-single | 1,225,010 | 1,192,117 | -2.685% | 1,139,114 | 1,106,221 |
| retained | is-empty | 97,946 | 97,972 | +0.027% | 12,500 | 12,526 |
| retained | len | 97,952 | 97,978 | +0.027% | 12,506 | 12,532 |
| retained | populate | 14,962,033,146 | 8,965,537,735 | -40.078% | 14,943,905,298 | 8,948,727,163 |
| retained | remove-batch | 27,553,794 | 22,441,309 | -18.555% | 27,459,825 | 22,355,558 |
| retained | remove-budget-4096 | 2,927,074 | 2,713,250 | -7.305% | 2,839,958 | 2,627,354 |
| retained | remove-budget-65536 | 2,927,074 | 2,713,250 | -7.305% | 2,839,958 | 2,627,354 |
| retained | remove-missing | 180,478 | 180,535 | +0.032% | 94,582 | 94,639 |
| retained | remove-missing-budget-1 | 180,453 | 180,510 | +0.032% | 94,557 | 94,614 |
| retained | remove-single | 2,925,225 | 2,711,946 | -7.291% | 2,838,362 | 2,626,050 |
| retained | search-boundary | 866,158 | 789,398 | -8.862% | 779,399 | 703,589 |
| retained | search-page-node-budget | 185,021 | 185,120 | +0.054% | 99,212 | 99,311 |
| retained | search-pages-budget-1 | 549,781,479 | 199,939,526 | -63.633% | 549,688,791 | 199,853,717 |
| retained | search-pages-budget-128 | 484,064,220 | 130,303,767 | -73.081% | 483,970,932 | 130,217,958 |
| retained | search-pages-budget-8 | 486,098,569 | 131,918,810 | -72.862% | 486,005,261 | 131,833,001 |
| retained | search-pages-result-1 | 988,241,759 | 527,181,823 | -46.655% | 988,149,071 | 527,096,014 |
| retained | search-pages-result-256 | 462,714,413 | 115,690,579 | -74.997% | 462,620,686 | 115,604,770 |
| retained | search-point-hit | 2,348,984 | 2,138,410 | -8.964% | 2,262,167 | 2,052,601 |
| retained | search-point-miss | 183,528 | 183,628 | +0.054% | 97,719 | 97,819 |
| retained | search-window | 1,084,349 | 980,441 | -9.583% | 997,718 | 894,502 |
| stable | insert-batch | 4,694,705 | 3,900,708 | -16.913% | 4,607,636 | 3,814,611 |
| stable | insert-duplicate | 1,764,083 | 1,731,876 | -1.826% | 1,677,965 | 1,645,758 |
| stable | insert-single | 1,309,468 | 1,276,990 | -2.480% | 1,223,350 | 1,190,872 |
| stable | is-empty | 178,889 | 178,915 | +0.015% | 93,221 | 93,247 |
| stable | len | 178,895 | 178,921 | +0.015% | 93,227 | 93,253 |
| stable | populate | 15,195,487,928 | 9,238,862,184 | -39.200% | 15,177,241,780 | 9,221,970,254 |
| stable | remove-batch | 25,103,166 | 19,883,912 | -20.791% | 25,008,907 | 19,797,815 |
| stable | remove-budget-4096 | 2,462,803 | 2,251,258 | -8.590% | 2,375,320 | 2,164,995 |
| stable | remove-budget-65536 | 2,462,803 | 2,251,258 | -8.590% | 2,375,320 | 2,164,995 |
| stable | remove-missing | 183,492 | 183,512 | +0.011% | 97,374 | 97,394 |
| stable | remove-missing-budget-1 | 183,743 | 183,763 | +0.011% | 97,480 | 97,500 |
| stable | remove-single | 2,463,055 | 2,252,389 | -8.553% | 2,375,717 | 2,166,271 |
| stable | search-boundary | 642,107 | 564,401 | -12.102% | 555,091 | 478,221 |
| stable | search-page-node-budget | 188,552 | 188,425 | -0.067% | 102,372 | 102,245 |
| stable | search-pages-budget-1 | 583,402,951 | 234,563,787 | -59.794% | 583,309,892 | 234,477,607 |
| stable | search-pages-budget-128 | 512,495,941 | 158,472,898 | -69.078% | 512,402,556 | 158,386,718 |
| stable | search-pages-budget-8 | 511,348,911 | 160,374,522 | -68.637% | 511,255,774 | 160,288,342 |
| stable | search-pages-result-1 | 1,051,392,388 | 619,089,648 | -41.117% | 1,051,299,329 | 619,003,468 |
| stable | search-pages-result-256 | 489,241,614 | 139,530,254 | -71.480% | 489,147,216 | 139,444,074 |
| stable | search-point-hit | 1,832,918 | 1,620,569 | -11.585% | 1,745,730 | 1,534,389 |
| stable | search-point-miss | 187,050 | 186,924 | -0.067% | 100,870 | 100,744 |
| stable | search-window | 786,100 | 680,603 | -13.420% | 699,229 | 594,568 |

## Every regression

| Placement | Size | Operation | Old body | New body | Change | Old inner | New inner |
|---|---:|---|---:|---:|---:|---:|---:|
| retained | 100 | is-empty | 97,826 | 97,852 | +0.027% | 12,380 | 12,406 |
| retained | 100 | len | 97,832 | 97,858 | +0.027% | 12,386 | 12,412 |
| retained | 100 | remove-missing | 100,294 | 100,351 | +0.057% | 14,398 | 14,455 |
| retained | 100 | remove-missing-budget-1 | 100,048 | 100,105 | +0.057% | 14,152 | 14,209 |
| retained | 100 | search-page-node-budget | 104,441 | 104,769 | +0.314% | 18,628 | 18,956 |
| retained | 100 | search-point-miss | 103,149 | 103,246 | +0.094% | 17,336 | 17,433 |
| retained | 10,000 | is-empty | 97,946 | 97,972 | +0.027% | 12,500 | 12,526 |
| retained | 10,000 | len | 97,952 | 97,978 | +0.027% | 12,506 | 12,532 |
| retained | 10,000 | remove-missing | 180,303 | 180,360 | +0.032% | 94,407 | 94,464 |
| retained | 10,000 | remove-missing-budget-1 | 180,057 | 180,114 | +0.032% | 94,161 | 94,218 |
| retained | 10,000 | search-page-node-budget | 184,901 | 185,004 | +0.056% | 99,092 | 99,195 |
| retained | 10,000 | search-point-miss | 183,384 | 183,481 | +0.053% | 97,575 | 97,672 |
| retained | 100,000 | is-empty | 97,946 | 97,972 | +0.027% | 12,500 | 12,526 |
| retained | 100,000 | len | 97,952 | 97,978 | +0.027% | 12,506 | 12,532 |
| retained | 100,000 | remove-missing | 180,478 | 180,535 | +0.032% | 94,582 | 94,639 |
| retained | 100,000 | remove-missing-budget-1 | 180,453 | 180,510 | +0.032% | 94,557 | 94,614 |
| retained | 100,000 | search-page-node-budget | 185,021 | 185,120 | +0.054% | 99,212 | 99,311 |
| retained | 100,000 | search-point-miss | 183,528 | 183,628 | +0.054% | 97,719 | 97,819 |
| stable | 100 | is-empty | 178,769 | 178,795 | +0.015% | 93,101 | 93,127 |
| stable | 100 | len | 178,775 | 178,801 | +0.015% | 93,107 | 93,133 |
| stable | 100 | remove-missing | 183,514 | 183,534 | +0.011% | 97,310 | 97,330 |
| stable | 100 | remove-missing-budget-1 | 183,318 | 183,338 | +0.011% | 97,065 | 97,085 |
| stable | 100 | search-page-node-budget | 188,211 | 188,294 | +0.044% | 102,031 | 102,114 |
| stable | 10,000 | is-empty | 178,889 | 178,915 | +0.015% | 93,221 | 93,247 |
| stable | 10,000 | len | 178,895 | 178,921 | +0.015% | 93,227 | 93,253 |
| stable | 10,000 | remove-missing | 183,317 | 183,337 | +0.011% | 97,199 | 97,219 |
| stable | 10,000 | remove-missing-budget-1 | 183,347 | 183,367 | +0.011% | 97,084 | 97,104 |
| stable | 100,000 | is-empty | 178,889 | 178,915 | +0.015% | 93,221 | 93,247 |
| stable | 100,000 | len | 178,895 | 178,921 | +0.015% | 93,227 | 93,253 |
| stable | 100,000 | remove-missing | 183,492 | 183,512 | +0.011% | 97,374 | 97,394 |
| stable | 100,000 | remove-missing-budget-1 | 183,743 | 183,763 | +0.011% | 97,480 | 97,500 |

[Exact candidate](candidate.json); [native checks](native.log); [complete comparison](../../../../bench/results/2026-10-17-round2-rtree-access/comparison/instructions.csv); [memory](../../../../bench/results/2026-10-17-round2-rtree-access/comparison/population-memory.csv); [raw/source/artifact/cleanup receipts](../../../../bench/results/2026-10-17-round2-rtree-access/comparison/summary.json).

The standalone screen is not final combined qualification. Admission lifetime and range proofs remain required; reduced instruction counts do not license unchecked decoded cursor frames.
