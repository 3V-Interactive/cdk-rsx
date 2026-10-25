# Hylix population-order experiment

This separate fixture compares allocation/tree policy under two insertion
orders. It keeps the original ascending-only
[mutation fixture](../2026-10-21-hylix-map-mutation/README.md) and its frozen
artifacts unchanged. No engine or persisted schema changes are made here.

The host's `ascending` or deterministic `shuffled-chunks` schedule submits disjoint
1,000-key ranges through ordinary module endpoints. Each range remains internally
ascending; this is not fully random insertion. Seed checks equal lengths before
and after all three maps, checked range/length arithmetic, and absence of every
inserted key. The independent host model and exhaustive final-content queries
prove the same complete population and business results.

Build this exact fixture for every runtime being compared; do not use the old
ascending-only Wasms with the shuffled driver. Package:
`hylix-map-population-probe`; artifact name: `map_population_probe`. Source and
build manifests identify this fixture separately from the old ascending screens.
All compared app files must be identical across runtime checkouts.

Run `probe/run.mjs` with the usual explicit source/artifact/output/server paths,
`--population=100000` or `1000000` per map, and optionally
`--population-order=shuffled-chunks --population-seed=739`. Results record the
exact host schedule/hash, seed, chunk size, source/helper hashes and installed
artifact identity. Every case measures complete committed public updates,
including SDK/Wire and both memories. The 753 measured calls retain all samples;
15 loading noops are separate and never subtracted. Final exhaustive queries
run after tracing stops. Client wall time is not simulated replica latency.

The earlier host-only extension could generate a shuffled schedule but its
frozen canister still required `accounts.len() == start`. The first range
committed; the second trapped before tracing. That failed attempt is retained at
`rrt/tmp/hylix-round3-20261021/encoded-removal-shuffled-map100k/` and provides no
performance result. This fixture fixes the actual canister precondition; it
keeps duplicate and final-content checks. No compatibility reader or alternate
production storage path is introduced.

Preparation checks pass: full locked/offline standalone Cargo metadata, two
native library tests (including nonmonotone chunk admission and exhaustive
contents), and five host tests. All 201 guarded native inputs remain unchanged.
These checks establish the fixture contract; a canonical Wasm and matched IC
measurements are still pending. The [preparation receipt](preparation.json)
freezes source and review hashes for that next step.
