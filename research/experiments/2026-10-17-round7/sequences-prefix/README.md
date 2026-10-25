# Archived sequence prefix companion

This isolated host probe compares the frozen API Wasms from `bench/results/2026-10-17-055802` and `bench/results/2026-10-17-111948`. It does not change the canonical runner, workload catalog, canisters, or collection sources.

For Deque, HistoryRing, and AppendLog in both placements, each of three trials installs a fresh canister, initializes with size 100000, and populates ascending values 0 through 99999 through the ordinary `measure(Build)` endpoint in 512-item batches. All values are checked before taking a snapshot. Every measured case restores that snapshot. The requests are `api_measure(iter_from, read=true)` at offsets 0, 50000, and 99999 with limit 1, plus offset 50031 with limit 32. Initial physical slot is 16 in a 32-slot chunk, so the last case consumes one entry from one chunk and 31 from the next. The full returned output, independent checksum/count oracle, and queried stored values must agree.

The body and inner instruction counters use the unchanged ordinary endpoint. Read workloads execute as updates with immutable scoped access. Memory records are committed capacities and Store counters, not allocation traffic or intra-call peaks. The one-entry cases expose the cost of stopping after one item; they do not directly measure prefetched bytes or charge attribution.

Compile `main.rs` using the repository-pinned compiler and existing host rlibs, with the successful command in `research/artifacts/2026-10-17-round7/sequences-prefix/build-linked.json`. Its linked `build.json` and `build-retry.json` preserve the two failed split-metadata attempts and all rlib/rmeta hashes. Each direct dependency needs both its `.rmeta` metadata and `.rlib` link input. No Cargo build or target-tree writes are needed. Run the resulting host binary as:

```text
PREFIX_REPOSITORY=/srv/shared/code/icrustmem TMPDIR=<short repository-local tmp directory> \
  sequences-prefix.bin <archived-wasm> <kind> <placement> <fresh-output.json>
```

`execution.json` beside the build receipt binds each invocation to the frozen artifact hash. Baseline and candidate artifact directories contain the same API/service/root/protocol sources; their production source difference is the sequence implementation. Compiler, server, host binary, archived source manifests, result files, and logs are pinned by the receipts. Outputs retain complete sample requests, checked outputs, and before/after memory. Snapshot and canister cleanup occurs after each successful trial; PocketIC instance ownership is local to the host process.
