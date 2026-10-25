# Accepted cold sequence-read results

Fresh accepted production Wasms completed 192 verified reads from 12 fresh installs.
All 21 source/artifact guards matched before/after. Every body/inner counter pair
matches the earlier isolated universal-affinity experiment after phase mapping,
but these measurements were rerun against the newly built bounded production artifacts.

| Rows | Placement | Baseline mean | Pre-affinity mean | Accepted mean | Accepted/baseline mean change | Accepted/pre-affinity mean change |
|---:|---|---:|---:|---:|---:|---:|
| 10,000 | retained | 159,214.1250 | 139,509.1250 | 139,509.1250 | -12.38% | +0.00% |
| 10,000 | stable | 140,050.1250 | 160,341.1250 | 140,341.1250 | +0.21% | -12.47% |
| 100,000 | retained | 239,565.1875 | 239,852.6875 | 234,852.6875 | -1.97% | -2.08% |
| 100,000 | stable | 155,318.6875 | 145,602.1875 | 140,602.1875 | -9.48% | -3.43% |

| Rows | Placement | Baseline median (min–max) | Accepted median (min–max) | Accepted/baseline paired ratio range |
|---:|---|---:|---:|---:|
| 10,000 | retained | 179,014.5 (98,594–259,418) | 139,313.5 (98,901–179,709) | 0.556–1.003 |
| 10,000 | stable | 139,886.0 (99,579–180,210) | 140,497.0 (99,865–180,497) | 0.556–1.801 |
| 100,000 | retained | 259,788.0 (98,594–339,788) | 220,071.0 (98,901–420,071) | 0.693–1.236 |
| 100,000 | stable | 180,492.0 (99,579–180,492) | 140,771.0 (99,865–180,771) | 0.556–1.003 |

Means describe these 16 explicit positions, not a uniformly sampled workload or repeat-trial uncertainty. Individual position regressions remain; read the raw per-index rows before generalizing. Compared with pre-affinity, retained 100k index 10000 rises 180,071→260,071 (+44.43%); stable 100k index 99968 rises 100,771→180,771 (+79.39%). Other positions improve. These counter steps alone do not establish a physical page-fault cause.

The workload and timing are unchanged: ascending setup in 512-item messages, complete untimed Scan verification, snapshot restoration before each single Read, exact result/cardinality/live-allocation checks. Cold does not force host cache eviction. Body/inner counters exclude Candid and setup; committed capacity is not transient peak.
