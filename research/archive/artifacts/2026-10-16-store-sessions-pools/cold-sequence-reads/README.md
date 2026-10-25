# Exploratory cold single-index sequence reads

This diagnostic reuses the exact archived baseline and pool-pilot Deque Wasms.
No canister code or production source is changed. Queue currently shares this
FIFO engine. Each Wasm is freshly installed at 10,000 and 100,000 records, giving
eight independent installs. Values are their ascending logical indices.

Setup uses 512-item update batches. Every row is checked once with untimed paged
Scan queries. A populated snapshot is restored before each of 16 deterministic
single-index `Action::Read` update calls. The existing normal root-scoped endpoint
records body/inner instruction counters, excluding Candid and setup. Every result,
cardinality and live allocation is checked. There are 128 measured calls, **one
trial each**; this is a diagnostic, not final repeat-trial qualification.

“Cold” means no prior point access in that restored snapshot. It does not imply
cold host CPU/OS caches or force IC page eviction. Per-position results are the
main comparison; distribution medians aggregate different indices. Post-call
memory capacities are not execution peaks.

100k indices: 0, 15, 16, 31, 32, 127, 1023, 4095, 10000, 25000, 50000, 75000,
90000, 99000, 99968, 99999.

10k indices: 0, 15, 16, 31, 32, 127, 1000, 1023, 2500, 4095, 5000, 7500, 9000,
9900, 9968, 9999.

The unique native package is `pool-cold-read-runner`. Build using the repository's
pinned compiler and shared benchmark target, then archive the executable locally:

```sh
source ver1/tools/env.sh
CARGO_TARGET_DIR="$PWD/bench/target" RUSTFLAGS='' cargo build --manifest-path research/artifacts/2026-10-16-store-sessions-pools/cold-sequence-reads/runner/Cargo.toml --release --target "$ICRUSTMEM_HOST_TARGET"
cp "bench/target/$ICRUSTMEM_HOST_TARGET/release/pool-cold-read-runner" research/artifacts/2026-10-16-store-sessions-pools/cold-sequence-reads/runner.bin
research/artifacts/2026-10-16-store-sessions-pools/cold-sequence-reads/runner.bin research/artifacts/2026-10-16-store-sessions-pools ver1/tmp/pocketic16/pocket-ic research/artifacts/2026-10-16-store-sessions-pools/cold-sequence-reads/results.json
```

Runtime arguments choose the artifact root and result path; no previous runner
workspace path is reused. Embedded exact runner source/manifest text rejects a
stale executable. The output records frozen Wasm build source manifests and hashes
of exact input Wasms, server, executable, runner source/lock and protocol source.
All guarded files are rehashed after execution. The source manifests describe
the archived build, not currently changing live production files. Existing output
is never overwritten.

## Active-prefix follow-up

The original runner source, binary and `results.json` remain unchanged. The
separately named `pool-cold-read-active-runner` reuses exactly the same trace and
verification, with `COLD_SEQUENCE_CANDIDATE_DIR` selecting the archived candidate
artifact directory (default `collections-active-pilot-inputs`). Its source lives
in `active-runner/` and results use `active-results.json`. This avoids invalidating
the original compiled-source guards.

Initial-pilot body means across the 16 prescribed indices (not repeated trials):

| Records | Placement | Baseline mean | Initial pilot mean | Change | Paired min–max ratio |
|---:|---|---:|---:|---:|---:|
| 10,000 | Retained | 159,214.125 | 139,509.125 | −12.38% | 0.556–1.003 |
| 10,000 | Stable | 140,050.125 | 160,341.125 | +14.49% | 0.556–1.801 |
| 100,000 | Retained | 239,565.1875 | 239,852.6875 | +0.12% | 0.693–1.309 |
| 100,000 | Stable | 155,318.6875 | 145,602.1875 | −6.26% | 0.556–1.799 |

The index-specific differences often change by about 80,000 instructions, plus a
small fixed difference. This observation does not independently prove a physical
page-fault cause. Group means, per-index ratios and range all matter: a near-one
median paired ratio can conceal redistribution across positions.

The active-prefix follow-up completed another 128 calls and eight installs with
all 17 source/artifact guards unchanged. Both candidate Wasm hashes differ from
the initial pilot, while **all 128 body and inner counter pairs are exactly
identical**, including the 64 repeated baseline measurements. The mean and ratio
table above therefore applies to both candidate cohorts. This repeated result
adds corroboration but does not turn each individual cohort into a three-trial
qualification run.

| Records | Placement | Baseline body median | Candidate body median | Baseline min–max | Candidate min–max |
|---:|---|---:|---:|---:|---:|
| 10,000 | Retained | 179,014.5 | 139,313.5 | 98,594–259,418 | 98,901–179,709 |
| 10,000 | Stable | 139,886 | 180,497 | 99,579–180,210 | 99,865–180,497 |
| 100,000 | Retained | 259,788 | 180,071 | 98,594–339,788 | 98,901–420,071 |
| 100,000 | Stable | 180,492 | 180,771 | 99,579–180,492 | 99,865–180,771 |

These are distributions across prescribed positions, not repeat-trial dispersion.
At 10k stable, indices 2500, 4095, 5000, 7500, 9000 and 9900 rise from 100,210
to 180,497 body instructions. At 100k stable, indices 4095 and 10000 rise from
100,492 to 180,771. At 100k retained, index 50000 rises from 259,788 to 340,071;
indices 99000 and 99968 rise from 339,788 to 420,071. Other indices improve.
The free-path fix therefore leaves a remaining position-dependent read tradeoff.
