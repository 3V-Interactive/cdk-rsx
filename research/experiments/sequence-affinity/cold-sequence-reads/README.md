# Sequence-affinity cold single reads

192 verified single reads from 12 fresh installs: baseline/current-final/affinity, retained/stable, 10k/100k rows and 16 identical indices. One trial per index is exploratory; group statistics describe positions, not repeat-trial uncertainty. All 21 source/artifact guards remained unchanged.

| Records | Placement | Baseline mean | Current-final mean | Affinity mean | Affinity/current mean change | Paired min–max ratio |
|---:|---|---:|---:|---:|---:|---:|
| 10,000 | retained | 159,214.1250 | 139,509.1250 | 139,509.1250 | +0.00% | 1.000–1.000 |
| 10,000 | stable | 140,050.1250 | 160,341.1250 | 140,341.1250 | -12.47% | 0.557–1.000 |
| 100,000 | retained | 239,565.1875 | 239,852.6875 | 234,852.6875 | -2.08% | 0.765–1.444 |
| 100,000 | stable | 155,318.6875 | 145,602.1875 | 140,602.1875 | -3.43% | 0.557–1.794 |

The affinity candidate improves mean body cost in three groups and leaves retained 10k unchanged, but redistributes individual costs. Retained 100k index 10000 rises from 180,071 to 260,071 (+44.43%); stable 100k index 99968 rises from 100,771 to 180,771 (+79.39%). Other indices improve by 80,000. These counter differences alone do not prove physical page faults.

## Reproduce

The unique native `pool-affinity-cold-read-runner` takes original artifact root, experiment root, pinned PocketIC server and new output path. It reuses existing canisters, checks every setup row via untimed Scan pages, restores the populated snapshot before each one-index Read update, and verifies output, cardinality and live allocation. Embedded source/manifest text rejects a stale runner binary. No original archived runner or result was edited.

Body includes normal scoped root access; inner includes collection work and output construction. Candid preparation/reply and setup lie outside timing. Cold denotes a fresh populated snapshot without prior point reads, not forced host cache eviction.
