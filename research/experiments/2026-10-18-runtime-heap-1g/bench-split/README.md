# Split runtime heap: matched application qualification

The 1 GiB runtime profile with two general allocation arenas passed the complete
matched application matrix. Against the previous 14 MiB runtime profile, summed
whole endpoint instructions changed by **+0.00978% for RSX** (+0.00694% including
the unchanged upstream control). The worst of the 144 comparison rows was
**+0.03002%, or 344 instructions**, for stable checkout at size 100. Observed
summed cycle debits across all controls changed by +0.00244%; these are not
instruction counts.

This replaces the [rejected initial arrangement](../bench-initial-rejected),
which used a permanent allocated bootstrap block inside one general arena.
The selected layout keeps the original lower general arena's terminal extent
and initializes a separate upper arena only when needed. This packet qualifies
ordinary application performance; the separate lifecycle packet qualifies large
live allocations, upgrade rejection, KEEP, query isolation and rollback.

## Workload and measurement

Four controls use the same typed transfer, checkout and preview endpoints:
RSX retained, RSX stable and ordinary Rust heap on wasm64; upstream ic-cdk stable
structures remains an independent wasm32 comparator. Each starts with N accounts,
N inventory records and max(10, N/10) historical receipts. Thus N=100,000 is
**210,000 populated records**, not 100,000 overall. All population occurs in
earlier committed calls and every populated record is verified.

The sizes are 100, 10,000 and 100,000, each with three repetitions of the same
input history. The complete matrix contains 432 observation intervals and 3,852
business calls. Distributed transfer, checkout and preview each use 32 different
inputs per trial; their means include all 96 calls across three trials. Repeated
trials establish repeatability, not three independent input distributions.

The outer observer measures through the original generated synchronous endpoint
return, including argument handling, business work, reply and cleanup. Its small
bookkeeping/precharged-tail contribution is included; scheduler-only work is not.
One untimed no-op precedes each uninterrupted measured sequence. No no-op is
subtracted and no diagnostics run inside a 32-call sequence. Cycle debits and
memory capacities are reported separately. Size-100 original-versus-observed
smokes check matching actions, outcomes, affected state and memory for every
scenario; their raw proofs are retained as four `*-observer-smoke.json.gz` files.

## Evidence and lineage

- [All 144 comparisons](comparison/comparison.json), including absolute counts,
  cycle means and population/memory receipts; [distributed tables](comparison/comparison.md).
- [Raw counters and state oracles](results.json.gz), [report audit](audit.json),
  [summary](summary.json) and [cleanup](cleanup.json).
- [Baseline reuse proof](baseline-reuse.json): the previous selected
  [codec32 packet](../../2026-10-18-candid-allocation/bench/codec32) has exactly
  the SDK/compiler/fixture/observer inputs of commit
  `73c0d8146f997ae00ef01c635d8c487258081634`. The only two fingerprint differences
  were uncompiled notes; their names and hashes are explicitly recorded.
- [Compiled-input patch](candidate-build-inputs.patch) and
  [source reconstruction proof](source-reconstruction.json): all ten changed
  fingerprinted inputs are covered by the patch against that base. The full
  327-input before/build/run inventories match exactly. Only research/result
  documents changed after the run.
- [Artifact hashes](artifacts.json), [controls](controls.json), observer receipts
  under `inputs/`, [compiler](toolchain.txt), [server hash](pocketic.sha256) and
  [runner hash](runner.sha256). Generated Wasm binaries remain at the ignored
  original archive paths and are not duplicated in this compact packet.

The higher main-memory figure is a logical capacity reservation. At N=100,000,
RSX heap/stable report 1,077,215,232 bytes and retained reports 1,085,603,840 bytes,
exactly 1010 MiB above baseline. Stable-memory capacity is unchanged. This does
not mean 1 GiB of live application data was created or copied; the platform's
new runtime span is 1 GiB instead of 14 MiB. All canisters retain the same 3 GiB
configured main-memory limit in this test.

## Reproduction

Use a separate checkout at the base revision, apply `candidate-build-inputs.patch`,
and use the pinned compiler/server in the receipts. Then run the unchanged
`bench/app-scenarios/run.sh` with a fresh `APP_SCENARIOS_ARCHIVE`,
`BENCH_SIZES=100,10000,100000`, `BENCH_TRIALS=3` and `BENCH_JOBS=4`.
[The exact invocation](run-measured.sh) records the original repository-local
cache and short temporary directory. Its source guard must match this packet;
do not bypass it when replaying against newer code.

The host-only [comparison reader](../../2026-10-18-candid-allocation/bench/compare.py)
accepts either raw JSON or this deterministic gzip. Pass the baseline packet,
this packet and a new output directory. It verifies the matched actions,
outcomes and state before calculating any instruction differences. The dated
report is generated by the unchanged measured reporter; source and input
hashes preserve its exact interpretation.
