# Root authoring probe

The ordinary `root-authoring-lifecycle.mjs` fixture covers compiled admission,
declared owner conversion, KEEP and rollback after a restore callback error.
Its root module is private, so the canonical builder must link the generated
native descriptor symbol. Its unused `(u64,)` constructor has a one-byte encoded
budget: normal installs pass `[0n]`; the valid two-byte encoding of `[128n]` must
reject before copying or decoding. Native metadata reports the same tuple and
limits. After the rejected installation rolls back, that canister accepts the
normal one-byte input.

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
