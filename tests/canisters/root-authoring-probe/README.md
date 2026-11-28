# Root authoring probe

The ordinary `root-authoring-lifecycle.mjs` fixture covers compiled admission,
declared owner conversion, KEEP and rollback after a restore callback error.
Its root module is private, so the canonical builder links the generated
native descriptor symbol. The unused `(u64,)` constructor has a two-byte
encoded budget, including the sparse Wire root. The two-byte encoding of
`[0n]` succeeds. The valid three-byte encoding of `[128n]` rejects before
copying or decoding. Native metadata reports the same tuple and limits.
After the rejected installation rolls back, that canister accepts `[0n]`.

The typed `put_text` update caps the complete IC Wire frame at 132 bytes and
keeps the default allocation, node, and depth allowances. On PocketIC, the
largest key and 120 UTF-8 text bytes fit exactly. An overlong string with a
short key still fits the frame cap and returns a domain error. The runner
also sends a valid 133-byte frame using the same schema with a larger
test-only encoder allowance. The canister rejects it before copying or
decoding. Both refusals preserve the score and last recorded key.

The scores owner uses an explicitly tagged Nyxus enum for the last recorded
key. The fixture declares both the engine and memory ABI crates as direct
dependencies and enables `arbitrary_self_types_pointers` at the crate root.
The generated Wire client sees `Option<u64>`. The lifecycle runner checks
the unset case at install, a recorded payload across KEEP and root conversion,
and a new payload after upgrade. [Versioned memory](src/scores/memory/v1.rs) ·
[Owner projection](src/scores/mod.rs) · [Manifest](Cargo.toml)

Build the fixture on wasm64 from the repository root after preparing the
[toolchain and dependency seed](../../../docs/testing.md#prepare-the-environment).
Point `CARGO_HOME` at your prepared private cache.

```sh
probe=$(mktemp -d "$PWD/tmp/root-authoring.XXXXXX")
export CARGO_TARGET_DIR="$probe/target" TMPDIR="$probe/temp"
source tools/env.sh
python3 cdk-rsx/tools/build-app.py \
  --manifest-path tests/Cargo.toml --package root-authoring-probe-canister \
  --name root-authoring --out-dir "$probe/artifacts" --offline --locked
```

`tests/pocketic/transient-recovery.mjs` adds a separate quiescent Runtime-recovery
check. Build the normal artifact and the `trap-after-save` feature with the
canonical builder, then pass their stems as `--normal=...` and
`--trap-after-save=...`, together with explicit `--source-root`, `--pocket-ic`
and a fresh `--output` below `tests/tmp`.

The fixture deliberately forgets one ordinary byte `Vec` and one byte `Box`.
Its nonowning old-instance TLS witness checks their actual Runtime ownership
and every byte after a rejected or rolled-back upgrade. Successful KEEP must
clear that witness, return Runtime page ownership to its prior baseline,
preserve all retained values and reuse capacity over repeated cycles. A late
restore failure must restore the old executable, ownership and payload before
a later KEEP succeeds. Skipping old teardown must still reject.

This tests byte-only transient leaks. It does not recover retained reference
counts, synthesize destructors, or permit callbacks, tasks, loans or unpublished
Hylix state to cross the handoff. The existing callback/timer and Hylix lifecycle
fixtures qualify those independent fences on the exact candidate binary.
