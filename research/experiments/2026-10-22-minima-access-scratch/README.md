# Minima access, scratch and SDK page origins — 22 October 2026

Selected compiled source is `614c714f`; the matched baseline is `6ad75439` (implementation unchanged at `93b6d778`). Canonical wasm64 artifacts were rebuilt and executed on Main after rejecting the losing experiments. All seven final artifacts differ from the intermediate build and received fresh execution checks.

The [selected report](../../benchmarks/minima/access-scratch-2026-10-22.md) owns the measured conclusions. Every function retains the 426 persistent cases, 156 complete write pipelines and separate eight-row Slot supplement; the [family table](comparisons/family-comparison.md) covers all 26 families. Four additional singleton sorted batches use the separately matched comparison. Shared scalar Slot rows overlap the default screen and are not independent coverage.

Counting Bloom reduces dense temporary bookkeeping and redundant initialization. Aeris streams complete preflight decoding through borrowed workspace. Singleton sorted batches avoid allocation without changing their decode/error path. Writes record 10 lower, 146 equal and zero higher instruction rows. Existing cases record six lower, 415 equal and five higher; those five changes are only 6–11 instructions. No heap-fee or Wasm/stable-capacity regression was measured. See the report for workload scope and exact limits.

The [maintained call path](../../../docs/initpath.md) is the working guide for the next SDK layout experiments. The [historical source-level profile](profile/README.md), selected-source proof and selected symbolization explain the complete ordered tree get, including its three direct stable reads, zero stable mapping fees and separately charged SDK heap regions. Fault order is observed; intervening source phases are reconstructed, not a chronological opcode log.

## Retained experiments

- [Workspace notes](experiments/workspace-NOTES.md), per-function placement CSV and full placement comparison: inline scratch ties steady costs but worsens guest startup; stack scratch increases all 32 steady costs with unchanged page sets. Both rejected. Inline patch, stack patch.
- Early static-builder scratch release: rejected after ZOR/PHOBIC regressions without a page-fee saving; tiny Ribbon gains did not justify the package. The intermediate `8f8ea9d8` measurements remain distinct in the evidence packet.
- [Slot preflight notes](experiments/indexed-notes.md) and patch: deferred. Dense reuse reduces read calls, but scattered reuse copies substantially more data; no IC speed claim is made.
- [Counting notes](experiments/counting-notes.md) and [Aeris notes](experiments/aeris-notes.txt): design, preflight/ownership proofs and focused native traffic checks.

Full audit summary pins the candidate raw audits and reused baseline proofs. Native checks record 382 Rust tests and 16 Node tests passing, with one existing ignored native benchmark. Runtime dependency reuse proves the actual Nyxus/Hylix RRT closures and qualified artifacts unchanged; it is not a new Heavy16 run. New runtime changes require fresh RRT qualification.

The compact evidence preserves the selected and intermediate executions, placement experiments, singleton additions, artifacts and receipts. The earlier baseline packet is referenced by exact hash instead of copied. Raw/debug/source wrappers, build caches and server executables are explicitly excluded; derived traces omit only repeated top-level modules and retain original hashes. Compilation work, cycle debits and host elapsed diagnostics remain separate from guest complete instructions.
