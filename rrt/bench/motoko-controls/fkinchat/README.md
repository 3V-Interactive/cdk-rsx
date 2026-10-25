# fkinchat benchmark

A Motoko chat workload using Takt workflows, Reactor transport, Rechain reducer
dispatch and DCID routing. The full experiment uses eight PocketIC application
subnets with eight canisters per subnet, 2,000 channels, and 95% channel / 5% DM
traffic. See [BENCHMARK.md](BENCHMARK.md) for the design and measurement rules.

## Local setup

This checkout uses the sibling `takt`, `reactor`, `rechain`, `dcid` and
`motoko_experiments` repositories. It also uses the native Motoko compiler and
plugins installed under `~/.local/lib/motoko-compute`, Mops, `didc`, Python 3,
and Node 24+. The default profiling PocketIC binary is the one recorded in
Takt's benchmark handoff. Local wrappers resolve its native loader without
changing shared installations.

```sh
npm ci --ignore-scripts
mops install
npm run build
npm run verify-build
npm test
npm run bench:smoke

# Authorization, XNet delivery, duplicate handling and retention boundaries.
TMPDIR=/dev/shm/fkinchat-tmp node bench/correctness.mjs
```

Compilation generates the Takt graph, `build/chat.wasm`, Candid bindings and a
manifest containing source and tool hashes. Generated graph files should be
regenerated from the workflow JSON and Motoko inputs.

## Running measurements

```sh
# Inspect available controls.
npm run bench -- --help

# Screen one population across offered rates, per subnet.
npm run bench -- --users=100000 --rates-per-subnet=250,500,1000,2000,3000

# Default full population and rate matrix.
npm run bench

# Reproduce the reported 3,000/subnet target configuration.
TMPDIR=/dev/shm/fkinchat-tmp node bench/benchmark.mjs \
  --users=100000,500000,1000000,2000000 --rates-per-subnet=3000 \
  --callbacks=130 --warmup-rounds=40 --measure-rounds=80 \
  --results-dir=bench/results/reproduce-target
```

Population is outside the measurement interval. Rates are offered ingress
loads, not promised delivery throughput. Every measured send uses a user
principal, starts a workflow and counts once when its channel or recipient
reducer commits. Results include simulated rounds and seconds, separate host
wall time, latency histograms, backlog, drain, and topology.

The default 333 ms round duration assumes approximately three blocks per
second. Use `--round-ms=500`, `600` or `1000` for sensitivity checks. PocketIC
models payload/execution limits but mocks networking and consensus timing;
these are simulator results, not measured mainnet XNet throughput.

Long runs create temporary replica state. `TMPDIR` can point at a suitable
temporary filesystem; reports remain in the selected results directory.

## Results

The full 8 × 8 smoke test committed all 266 messages and drained. The separate
PocketIC correctness suite passed 15 checks, including authorization, local and
cross-subnet delivery, duplicates, and the exact retention boundaries. See
[the saved correctness result](bench/results/correctness-2026-10-12T18-31-32-697Z.json).

The completed target matrix measured **23,485–23,915 destination messages/sec**
across the four populations, including two million registered users and nearly
six million memberships. All four trials delivered every message without
failures. The 3,000/subnet offer passed the finite-window throughput/backlog
checks at 100k and 1m users, and failed them at 500k and 2m. Lower-rate refinements
were stopped at the user's request before completion and are excluded. A
universal sustainable maximum has not been established; no further runs are scheduled.
See [RESULTS.md](RESULTS.md) for exact measurements, plots and interpretation,
or [EXECUTIVE-REPORT.md](EXECUTIVE-REPORT.md) for the short report.

The seven large raw reports are stored losslessly as `.json.gz` files. Both
`scripts/analyze-bench.mjs` and `scripts/plot-bench.py` read these archives directly.
The [archive manifest](bench/results/archive-manifest.json) records the original
and compressed sizes and SHA-256 hashes. Historical paths inside the archived
reports are preserved; the saved summaries and analyses link to the archives.

The initial 100,000-user screen reconciled all 79,920 sends, but its short window
did not meet the strict backlog-growth criterion. It used a different callback
setting and is not a controlled comparison of that setting alone.
`bench/workload-validation.json` validates the off-chain population generator
using synthetic principals; it is not a replica result.
