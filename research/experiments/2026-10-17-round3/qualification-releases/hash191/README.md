# Round 3 collection qualification

This standalone fixture qualifies the selected Radix value-pooling and adaptive
Hash node changes through the ordinary cdk-rsx lifecycle. It does not modify
timed benchmark canisters or the prior qualification artifacts. Results belong
in a new directory under `research/artifacts/2026-10-17-round3/`.

The two Wasms select retained or stable placement. A declarative root attaches
one opaque probe module. Its saved Radix values contain two counted references
and variable bytes, with complete encoded allocation sizes of 256, 2,048 or
2,049 bytes. Both encoded size and exact reference multiplicity are checked.

The host checks ordinary→pooled→ordinary→pooled transitions and their private
slot counts/capacities. It then traps after replacing ownership and moving a
value, checks unchanged logical state, reference counts, Store statistics, IC
memory capacities and the full stable image, and retries successfully. A
same-artifact KEEP upgrade verifies the persisted pooled payload and rebuilt
bindings. Bounded clear and reclamation release all map-owned references and
private slots. Retained payload evidence is logical state and Store counters,
not a full Wasm-memory image. This is restoration of the same contract, not a
type-changing upgrade.

A temporary HashMap uses 191 deliberately selected hashes to exercise every
supported child capacity and leaf→branch conversion below both root and private
parents, including the 64→65 group boundary if the 64-group candidate is selected.
It also exercises deletion, bounded clear and reuse. Nonempty child extents do not physically
shrink. Exact-hash collision chains and broader collection APIs remain covered
by the separately rebuilt collection qualification/native/benchmark suites.

Run only after the measurement owner grants `bench/target` and freezes the
selected implementation. These commands create new output receipts; use a fresh
output directory for each attempt:

```sh
export RSX_ROUND3_QUALIFICATION_OUT="$PWD/research/artifacts/2026-10-17-round3/qualification"
bash research/experiments/2026-10-17-round3/qualification/build.sh
python3 research/experiments/2026-10-17-round3/qualification/run.py
```

The build records exact source hashes, both compiler dependency closures,
Wasm/Candid/memory-profile identities and toolchain information, and archives
the complete source closure before execution. The host verifies source/artifact
hashes before and after each case. The runner uses the pinned PocketIC 16 server
and the existing owned-process cleanup helper, with at most two workers. Failed
attempts retain their evidence; no receipt is rewritten to turn a failed test
into a pass. These cases measure correctness, not comparative performance.
