# Benchmarks

The cross-stack map suite is in [../../bench](../../bench/README.md): separate
cdk-rsx retained/stable canisters, unmodified upstream stable-structures canisters
in the sibling `cdk-rs-bench` workspace, and imported mo:fast reference results.
It measures IC instructions and committed Wasm/stable capacities at 100 through
100,000 records and writes dated comparison tables at the repository root.

The current compiler experiment is [SIMD on the IC](simd.md), with matched
retained/stable workloads and [source-pinned results](results/ic-modern-simd.json).
Run `bash tools/wasm-retain/bench-simd.sh` to reproduce it.

Run `./benchmarks/run-scaling.sh` for the current scalability regression suite:
large-state opening, nested attachment, unchanged child references, interleaved
tiers, disposal and dynamic upgrades. See [methodology](scaling.md) and
[current evidence](results/scaling/README.md). The suite asserts structural
properties in addition to reporting requested byte traffic.

Run `./benchmarks/run-native.sh --samples 5 --warmups 1` from `ver1/`.
This builds and hashes a frozen executable copy, rejects concurrent source
changes, and writes CSV plus environment/source metadata to `results/native/`.

- [Interleaved maps: locality methodology](locality.md) — run `./benchmarks/run-locality.sh`
- [Interleaved maps: measured ranges and requested bytes](results/locality/REPORT.md)
- [Archived baseline before locality changes](results/before-locality-20261015T183237Z/README.md)
- [Methodology and workload definitions](../docs/benchmarks.md)
- [Measured results and limits](results/REPORT.md)
- [Native summary CSV](results/native/summary.csv)
- [Native raw samples](results/native/samples.csv)
- [Matched IC instruction samples](../tests/ic/measurements.json)

After refreshing native and/or IC measurements, run
`python3 benchmarks/render-report.py` to rebuild the report from the actual
CSV/JSON data. Re-run the native harness after source changes; prior source
fingerprints deliberately stay tied to their original measurement.

The `exploratory-*` directories preserve development observations. They were
collected during implementation without complete build provenance and are not
the final benchmark baseline.
