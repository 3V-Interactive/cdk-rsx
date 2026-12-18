# Platform scratch ranges

The [runner](../../tools/platform_scratch.py) stages the
[Platform scratch module](../../../cdk-rsx/crates/cdk-rsx-platform/src/scratch.rs)
with a private [Kani proof module](../../proofs/platform-scratch/kani/ranges.rs).
The [manifest](../../tools/platform_scratch.toml) pins the SDK module, the
[page profile](../../../cdk-rsx/crates/cdk-rsx-platform/src/profile.rs) and
the harness source. The runner checks the source, suite inventory, complete
stage, tool installation, diagnostics and original Kani report. Each authored
assertion must be reachable and each named cover must be satisfied.

## Contract and bounds

All three harnesses use a logical cap of four bytes. A fixture pre-reserves a
single page and initializes every byte in the cap before inspecting any bytes.
It models recycled storage with a known zero prefix and a potentially dirty
suffix. No proof reads the rest of the reservation. The loop unwind bound is
eight, with unwinding checks enabled.

| Action | Checked execution |
| --- | --- |
| `ranges` | Arbitrary native `usize` endpoints, zero-prefix lengths 0 through 4 and arbitrary remaining byte values. Check refusal without callback, exact length and nonempty origin, zero entry, busy reentry, returned business error, restored bytes, untouched neighbors and exact prefix advancement. |
| `bridge` | Borrow byte 3 on a dirty reservation, then byte 0, then bytes 1 through 3. Check that the gap stays dirty until the bridge, the callback sees zeros and all four bytes are zero after return. |
| `negative` | Grant and restore only byte 3. Require a witness with a dirty first byte and require failure solely at `NEGATIVE_CONTROL_SCRATCH_ISLAND_CLOSES_GAP`, the false claim that the known zero prefix reaches byte 4. |

The bridge and negative actions use the SDK's full 65,536-byte page. For
symbolic offsets, CBMC expands writes over the whole allocation. The ranges
action therefore specializes the page size and alignment to eight bytes.
All function bodies, including `Workspace::with_range`, `Restore::drop` and
the native `restore_bytes`, are unchanged. The symbolic result is limited to
that geometry. The harnesses rely on the pinned Kani native64 models for
allocation, pointers, `Vec`, `RefCell` and slice operations. They exclude
allocation failure, uninitialized memory tracking, arbitrary-length histories,
panic unwinding, Wasm SIMD, IC rollback and secure erasure.

The [native fuzz target](../../../tests/fuzz/src/targets/scratch.rs) separately
checks the public API at actual page boundaries and lengths 127, 128 and 129.
It compares only live loans against an independent byte vector, exercises
nested workspaces, refusals and ordinary errors, and reborrows the dense
prefix. Only the private formal fixture directly observes the dirty gaps.

The [packaged SDK consumer](../../../tests/tools/pq-consumer/src/lib.rs)
first lends a full prefix, then writes and reborrows the three lengths at
offset zero and seven bytes before the page boundary. That sequence observes
the previous clear without fresh initialization. Its
[checker](../../../tests/tools/pq-consumer/check.sh) executes the consumer on
Wasm32 and Wasm64 with SIMD128 disabled and enabled. These are execution tests.

## Reproduction

Run the audit and runner tests from the repository root. Both work without
a verifier installation.

```sh
python3 -B verification/tools/platform_scratch.py audit
python3 -B tests/verification/run.py test_platform_scratch
```

For solver runs, use a clean checkout with the
[authenticated Kani installation](kani-provenance.md) and its private proof
toolchain. Run the full suite or replace `all` with an action from the table.

```sh
python3 -B verification/tools/platform_scratch.py all
```

A successful run reports two positive results and one expected
counterexample. The negative action requires verifier exit 1 and the exact
authored failure site. Its runner exits successfully only if those requirements
and the reachability checks hold.
