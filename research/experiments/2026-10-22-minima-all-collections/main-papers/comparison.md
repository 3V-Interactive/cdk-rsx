# Final Main paper gate, 2026-10-22

Full paper gate **PASS** for the actual Main artifacts (selected source `8dd48fb1`, artifact Git HEAD `dd497158`): 32 scenarios / 1,024 fresh primary calls, 13 profile pairs, 32 provider diagnostics and nine lifecycle stages. Copied operator audit **PASS**: 1,083 complete committed captured executions / 91 traces; every saved reply, source/artifact pin, profile ledger and cleanup receipt rechecked. This operator-authored replay is distinct from independent review. Selection remains parent-owned.

| Qualified control | Fixed-mix total before | Main total | Change | Improved / equal / regressed rows |
| --- | ---: | ---: | ---: | ---: |
| dd-firstbatch-full-paper | 1,559,264,311 | 1,436,280,997 | -7.8873% | 31 / 0 / 1 |
| candidate-a-full-paper | 1,437,516,330 | 1,436,280,997 | -0.0859% | 32 / 0 / 0 |
| candidate-b-full-paper | 1,439,373,695 | 1,436,280,997 | -0.2149% | 32 / 0 / 0 |
| candidate-e-full-paper | 1,436,280,997 | 1,436,280,997 | 0.0000% | 0 / 32 / 0 |
| original-9ede-baseline-v4-matched-micro | 6,028,095,402 | 1,436,280,997 | -76.1736% | 32 / 0 / 0 |
| canonical-original-paper-ic-v3 | 6,028,095,398 | 1,436,280,997 | -76.1736% | 32 / 0 / 0 |

Historical controls are reused, not rerun. The original matched micro denominator 6,028,095,402 remains separate from canonical full-paper 6,028,095,398. All 1,024 public replies match each of A, B, E, dd and both original controls exactly (6,144 saved-reply comparisons).

These are complete endpoints with no no-op subtraction. The fixed scenario mix is not a uniform all-Minima gain or a deployment frequency model. DDS request preparation, sorting and output lookup, Exa grouping scratch and bounded graph-prefix preparation remain inside the measured endpoint. The Main fixture and all 13 host harness/oracle/profile/Wire inputs are byte-identical to E. Main has its own build-root/remapping class and artifact hashes; its qualification and statistics are measured here, separately from E.

| Scenario | A mean | Main mean | Change vs A | Change vs B | Change vs E | Change vs dd | Change vs original matched 9ede | Main heap mean |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ribbon-query | 735783 | 735761.75 | -0.0029% | -0.0085% | 0.0000% | -0.0226% | -0.5954% | 720000 |
| ribbon-query-32 | 897991.3125 | 897286.3125 | -0.0785% | -0.2312% | 0.0000% | -0.5922% | -1.2425% | 720000 |
| rateless-progress-1 | 902776.9375 | 902488.6875 | -0.0319% | -0.0937% | 0.0000% | -0.2549% | -0.8197% | 720000 |
| rateless-progress-32 | 1073880.59375 | 1063901.6875 | -0.9292% | -1.3564% | 0.0000% | -4.2033% | -5.9985% | 720000 |
| memento-point | 758096.78125 | 758054.78125 | -0.0055% | -0.0158% | 0.0000% | -0.0055% | -13.3677% | 720000 |
| memento-range-32 | 2137246 | 2135899.5 | -0.0630% | -0.1798% | 0.0000% | -0.0630% | -59.4238% | 720000 |
| set-sketch-estimate | 970901.5625 | 970872.5625 | -0.0030% | -0.0061% | 0.0000% | -0.0032% | -0.4371% | 720000 |
| set-sketch-duplicate-32 | 3925289.28125 | 3924425.28125 | -0.0220% | -0.0497% | 0.0000% | -0.0782% | -82.1928% | 720000 |
| breadcrumb-point | 733995.09375 | 733973.09375 | -0.0030% | -0.0083% | 0.0000% | -0.0123% | -0.9222% | 720000 |
| breadcrumb-count-32 | 857393.5 | 856689.5 | -0.0821% | -0.2273% | 0.0000% | -0.3422% | -8.8681% | 720000 |
| qsketch-estimate | 966013.5625 | 965984.5625 | -0.0030% | -0.0061% | 0.0000% | -0.0030% | -49.1612% | 720000 |
| qsketch-duplicate-32 | 4434530.875 | 4433666.875 | -0.0195% | -0.0440% | 0.0000% | -0.0692% | -79.6905% | 720000 |
| omni-sketch-conjunction | 764253.09375 | 764131.09375 | -0.0160% | -0.0466% | 0.0000% | -27.2300% | -27.5581% | 720000 |
| omni-sketch-conjunction-8 | 1226080.6875 | 1225104.6875 | -0.0796% | -0.2319% | 0.0000% | -24.0848% | -24.4944% | 720000 |
| ddsketch-query | 750023.75 | 750001.75 | -0.0029% | -0.0081% | 0.0000% | +0.0011% | -0.5604% | 720000 |
| ddsketch-query-32 | 787849.15625 | 787827.15625 | -0.0028% | -0.0077% | 0.0000% | -42.5112% | -42.7490% | 720000 |
| exaloglog-estimate | 1082483.5625 | 1082461.5625 | -0.0020% | -0.0056% | 0.0000% | -0.4296% | -23.5789% | 720000 |
| exaloglog-duplicate-32 | 751344.15625 | 751324.15625 | -0.0027% | -0.0084% | 0.0000% | -11.5896% | -12.1746% | 720000 |
| zor-query | 736663.375 | 736639 | -0.0033% | -0.0098% | 0.0000% | -0.0125% | -0.5856% | 720000 |
| zor-query-32 | 943919.40625 | 943146.90625 | -0.0818% | -0.2410% | 0.0000% | -0.3116% | -0.9442% | 720000 |
| aeris-point | 774497.40625 | 774455.40625 | -0.0054% | -0.0155% | 0.0000% | -0.0054% | -81.8650% | 720000 |
| aeris-range-32 | 2118298.125 | 2116954.125 | -0.0634% | -0.1811% | 0.0000% | -0.0634% | -97.7490% | 720000 |
| graph-cutset-cut | 880584.75 | 880242.625 | -0.0389% | -0.1136% | 0.0000% | -2.3715% | -3.0718% | 720000 |
| graph-cutset-cut-8 | 2014868 | 2012236.625 | -0.1306% | -0.3812% | 0.0000% | -7.5583% | -8.5106% | 720000 |
| phobic-query | 733670.59375 | 733650.59375 | -0.0027% | -0.0080% | 0.0000% | -0.0341% | -0.6077% | 720000 |
| phobic-query-32 | 846550.46875 | 845910.46875 | -0.0756% | -0.2227% | 0.0000% | -0.9369% | -1.5965% | 720000 |
| set-sketch-joint | 1436773.5625 | 1436715.5625 | -0.0040% | -0.0082% | 0.0000% | -0.0040% | -11.1371% | 720000 |
| ribbon-query-8 | 834317.21875 | 834145.34375 | -0.0206% | -0.0607% | 0.0000% | -0.1594% | -0.7081% | 720000 |
| memento-point-32 | 1627920.96875 | 1626574.46875 | -0.0827% | -0.2360% | 0.0000% | -0.0827% | -69.1019% | 720000 |
| breadcrumb-point-32 | 858545.5 | 857841.5 | -0.0820% | -0.2270% | 0.0000% | -0.3418% | -9.4493% | 720000 |
| omni-sketch-conjunction-32 | 1986903.21875 | 1982999.21875 | -0.1965% | -0.5712% | 0.0000% | -43.9655% | -44.3189% | 720000 |
| graph-cutset-cut-32 | 5372939.8125 | 5362414.3125 | -0.1959% | -0.5711% | 0.0000% | -10.9238% | -12.0646% | 720000 |

The JSON retains every complete/body/heap/accessed/dirty metric and the separate canonical full-paper comparison for every scenario. Total minus heap charges is a non-heap-page remainder, not pure computation. Provider diagnostics exclude allocation/growth/initialization and are not exhaustive IC API or page counts.

All 13 scalar representative instruction/block/API/page ledgers reconcile with no unexplained instructions or instruction/page-detail truncation. Partial bounded physical stack attribution remains for: exaloglog. Rust source/inline origins still require matching external artifacts; unmapped origins remain unavailable. The batch primary rows are not each separately stack-profiled. [Exact profile scope](papers-profile-scope.json) records these limits.

All 32 provider diagnostic count/byte samples are unchanged from E.

| Final IC accounting metric | dd | A | B | E | Main |
| --- | ---: | ---: | ---: | ---: | ---: |
| wasm_memory_size | 16842752 | 16842752 | 16842752 | 16842752 | 16842752 |
| stable_memory_size | 1900544 | 1900544 | 1900544 | 1900544 | 1900544 |
| wasm_binary_size | 637872 | 659157 | 661282 | 661376 | 661434 |

Capacity/accounting bytes are distinct from live allocations or host RSS. Host-window times remain diagnostic client windows, not per-call IC latency or throughput. All 13 observer instruction deltas are zero. The owned server exited cleanly and its temporary directory was removed.

Files: [full per-row comparison](papers-comparison.json), [per-function CSV](papers-comparison.csv), [gate result](papers-run/result.json), [preflight](papers-artifact-preflight.json), [operator audit](../paper/selected-main-paper-audit.json), [mechanical source pin](../paper/cohort-paper-main-audit-adaptation.json), [owned shutdown](papers-run/session/shutdown.json).
