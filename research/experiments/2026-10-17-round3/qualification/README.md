# Round 3 collection qualification

This standalone fixture qualifies selected Radix value-pooling changes and
ordinary Hash growth through the cdk-rsx lifecycle. It does not modify
timed benchmark canisters or the prior qualification artifacts. Results belong
in a new directory under `research/artifacts/2026-10-17-round3/`.

The two Wasms select retained or stable placement. A declarative root attaches
one opaque probe module. Its saved Radix values contain two counted references
and variable bytes, with complete encoded allocation sizes of 256, 1,024, 1,025, 2,048 or 2,049 bytes. Both encoded size and exact reference multiplicity are checked.

The host checks ordinary→pooled→ordinary→pooled transitions and their private
slot counts/capacities. It then traps after replacing ownership and moving a
value, checks unchanged logical state, reference counts, Store statistics, IC
memory capacities and the full stable image, and retries successfully. A
bounded reclamation pass settles the retired old Cell before taking the
pre-upgrade baseline; exact values and reference counts are checked again. A
same-artifact KEEP upgrade verifies the persisted pooled payload and rebuilt
bindings. Bounded clear and reclamation release all map-owned references and
private slots. Retained payload evidence is logical state and Store counters,
not a full Wasm-memory image. This is restoration of the same contract, not a
type-changing upgrade.

A temporary HashMap uses 191 deliberately selected hashes to exercise growth and
leaf→branch conversion below both root and private parents, deletion, bounded
clear and reuse. The selected Hash implementation retains ordinary 16-group
leaves; both adaptive-layout candidates were rejected. The directed key sequence
also reached their larger boundaries during source review, but the final run is
not evidence that those layouts were selected. Exact-hash collision chains and broader collection APIs remain covered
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

## Separate variable-payload timing gate

The same canister has an independent, child-owned timing map. It prepares 32
records at one complete encoded width: 64, 512, 1024, 1025, 2048 or 2049 bytes.
The no-reference byte payload is that width minus the eight-byte Radix header.
One update replaces either one value or all 32 with different bytes at the same
width. Counter 0 surrounds exactly one ordinary `root::with`, including payload
construction and scope finalization. Argument validation, preparation, exact
readback and memory snapshots are outside the interval.

Each width/count/trial uses a fresh canister. Three trials, two placements and
two source variants produce 144 observations. The control uses the committed
`1f0076f` library source with byte-identical fixture inputs, compiler profile and
toolchain. It is compared with the selected combination, without attributing the
entire difference to Radix. Counts and widths stay separate in the summary;
memory statistics describe committed usage, not intra-call peaks.

For a combined timing run, use a fresh output directory and this build sequence
instead of the earlier standalone build. While holding the measurement owner's
target grant, build the control first at
the canonical committed baseline paths. The owner then restores the selected
sources before the second build:

```sh
bash research/experiments/2026-10-17-round3/qualification/build-control.sh
# Wait for the measurement owner to restore and freeze selected sources.
bash research/experiments/2026-10-17-round3/qualification/build.sh
python3 research/experiments/2026-10-17-round3/qualification/run.py --timing
python3 research/experiments/2026-10-17-round3/qualification/summarize-timing.py
```

Both variants compile at identical canonical crate and fixture paths, using the
same build script. The measurement owner controls source switching. The control
builder checks baseline identity and captures immutable source copies after
building, with separate source, artifact and compiler-input manifests. Those
copies serve later verification and are never compiler inputs. It does not check
out or change canonical sources itself.
Timing uses at most four owned PocketIC workers and separate execution receipts.

The final 1,024-byte correctness-boundary successor was applied only after the
matched width timing runs completed. Their byte-identical timing fixtures remain
preserved in `qualification-releases/timing-canonical-2048` and
`qualification-releases/timing-canonical-1024`; final correctness artifacts are
built separately and are not substituted into those comparisons.
