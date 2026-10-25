# Derived-record Map and NodeStore companion

This isolated actual-IC fixture measures ordinary `#[derive(Persistent)]`
`Record8 { value: u64 }` and `Record16 { value: u64, extra: u64 }` on ordered
`Map<u64, Record>` and `NodeStore<Record>`. They deliberately have no handwritten
codec or fixed wire representation. Compile-time assertions require 8/16-byte
object layouts and no `FIXED_SIZE` wire layout.

Run the **identical fixture** at canonical paths on baseline
`80b18c3033a065ad1305d2163fa5f6d3c4932197` and the isolated object-value candidate.
The measurement owner alone changes canonical sources and runs builds. This
fixture neither requires candidate-only APIs nor runs old persisted formats
against a new implementation. All canisters are fresh installs.

## Workloads and oracles

Each executable contains a normal declarative root and a privately owned bound
Probe module. It starts with four empty collections; each fresh canister populates
only one. The three inactive collections contribute identical constant module and
allocation overhead, included in the reported memory totals. This is a controlled
before/after record-layout experiment, not a minimal-memory comparison between
Map and NodeStore.

For every collection, record width, placement (retained/stable), and size
(100/100,000), population happens in separate updates of at most 512 records.
Keys are `0..size`. Record8 stores `3*key+7`; Record16 additionally stores
`5*key+11`. NodeStore uses its returned IDs; the population call returns the
middle record's ID without persisting an auxiliary index. Node insertion order
and Map key order therefore have the same value sequence.

Measure three repetitions of:

- A successful get at `size/2`.
- Editing that record to increment `value` by one, returning the old checksum.
- Map replacement with the record generated from `size/2+100,000`, returning the
  old checksum. NodeStore has no replace API and is not assigned a synthetic one.
- A lazy 32-record prefix iteration.
- Full iteration of all records.

Checksums sum both fields where present. The host checks each returned count and
checksum against closed formulas: `3*n*(n-1)/2+7*n` for Record8 and
`8*n*(n-1)/2+18*n` for Record16. Single operations expect one record and the
original target checksum. Independent untimed reads verify the target before and
after every operation. Mutations are restored by a separate untimed update before
the next repetition. Population, NodeId decoding, Candid transport, result DTO
allocation, memory statistics, restoration and host oracles are outside the
instruction counters.

Measurements are update calls using immutable `root::read` for read operations
and `root::with` for mutations, matching the main collection API benchmark. Body
instructions include scope entry/finalization; inner instructions bracket the
bound service call. These are IC instruction counters, not billed cycles or
wall-clock timings. Get/edit/replace include obtaining the bound collection field.
Iteration consumes values into a checksum and does not allocate a result page.

Each of four workers runs eight fresh canisters and 108 measured calls, totaling
432 calls (216 paired samples, 72 scenario rows). Every population and operation
records committed Store statistics and IC Wasm/stable capacities. Empty-canister
and populated memory are both captured. No absolute memory equality is required
between candidates: changed packing is an intended result. Baseline and selected
outputs/counts must match exactly.

## Execution owned by the measurement agent

The scripts reuse the round4 access-qualification build, frozen-source closure,
canonical baseline capture and owned PocketIC cleanup conventions. They use only
the shared `bench/target`; no private target or worktree is created.

1. Review the source-ready manifest. Under an exclusive baseline build window,
   run `bash build-control.sh`; it asserts tracked baseline source equality,
   builds two Wasms, and captures their exact source closure.
2. Restore only the isolated selected candidate. Run `bash build.sh` with the same
   `RSX_RECORD_COMPANION_OUT` (default
   `research/artifacts/2026-10-17-round8/map-records`).
3. Run `python3 run.py`. Four independent PocketIC16 workers verify frozen input
   and artifact hashes before execution and before publication; cleanup verifies
   driver/server termination and removes only owned temporary directories.
4. Run `python3 summarize.py` to create paired JSON and Markdown results. The
   summary rejects missing trials, unexpected oracles, and incomplete workers.

This companion measures the object-value profile, not packed edit changes,
upgrade correctness, trapping rollback, large variable values, or arbitrary key
codecs. Those belong to the main campaign's native/IC qualification. No benchmark
result is asserted by this source-ready fixture until actual builds and runs pass.
