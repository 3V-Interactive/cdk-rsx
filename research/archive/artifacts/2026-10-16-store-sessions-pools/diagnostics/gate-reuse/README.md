Read [REPORT.md](REPORT.md) for the diagnosis. `comparison.json` links all 12 native traces to their matching PocketIC medians and verifies physical allocation counters against every measured trial. No production source changed.

`baseline/Cargo.toml` and `final/Cargo.toml` build distinct native executables from `main.rs`. Source the repository's `ver1/tools/env.sh`, build each manifest in release mode, and run the resulting binary with arguments `baseline|final` and this directory's absolute path. The binaries import the mutation-gates fixture's exact Workload and memory modules. `analyze.py` verifies allocation counts and source stability, then regenerates comparison and hash manifests.

Tracing is a native diagnostic only: request ranges are not measured IC faults. `REPORT.md` separates observations from the placement explanation and proposed next experiments.
