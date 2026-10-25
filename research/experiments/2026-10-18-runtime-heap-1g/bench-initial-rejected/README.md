# Rejected first 1 GiB allocator arrangement

This frozen run used one general allocator with a permanently allocated block
covering the fixed bootstrap. It passed all 432 observer intervals / 3,852
measured updates and source/artifact/business-state checks, but regressed whole
endpoint instructions by up to 36.34% across the 144-row matrix. It was rejected
for performance; subsequent implementations must use separate fresh packets.

[Exact comparisons](comparison/comparison.json), [raw counters and oracles](results.json.gz),
and [compiled-input patch](candidate-build-inputs.patch) retain this result.
The unchanged fixture/observer and baseline-artifact lineage are recorded in
[baseline-reuse.json](baseline-reuse.json). The physical profile is format 2,
with a 1 GiB runtime span and retained data at 1026 MiB. Higher reported main
capacity is reserved address geometry, not a 1 GiB live payload or leak.

Only metadata/DID receipts are committed; actual original and instrumented
Wasms remain at the ignored paths in controls.json. Baseline raw results are
[the prior selected codec32 packet](../../2026-10-18-candid-allocation/bench/codec32).
No no-op was subtracted, no call was omitted, and cycles remain separate.
