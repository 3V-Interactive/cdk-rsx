# Private LOS reusable runtime

Source owner: `crypto/algo/private-los/{Cargo.toml,src/lib.rs,src/program.rs,src/runtime.rs}`.
Compiler, geometry fixtures, benchmark, workspace/lockfiles and all builds have
separate owners. This runtime owner has invoked no Cargo or build command.

The crate is `no_std + alloc`, has no IC imports and acquires no entropy. Its
online path executes immutable static programs emitted during the build. It
does not compile geometry, construct LOS visibility masks or register incoming
programs. `PackedBits` borrows LSB-first packed bytes: normal LOS declares eight
Alice and eight Bob bits; the separate synthetic selector declares 256 Alice
and eight Bob bits. The fixture-only plaintext evaluator and local Bob label
selector require `fixture-label-selection` (the plaintext evaluator is also
available to crate unit tests). Neither operation is OT.

## Stages and allocation

Construct these owners once for a specific `&'static Program`:

- `RandomMaterial`, `AliceWorkspace`, `AliceQuery`, `GarbledRequest`;
- `BobLabels`, `BobWorkspace`, `OutputLabel` (the last takes no program argument).

`RandomMaterial::fill(&PrgSession, query_id)` separately creates and fills the
existing GC garbling stream. It refuses to overwrite prepared material.
`garble_into` consumes that readiness, builds labels and tables with the existing
`Delta`, `WirePair`, `GateHasher` and half-gates implementations, and wipes raw
random bytes and garbler scratch. No allocation occurs in this stage after the
owners have been constructed. Reusing an earlier seed/session/query domain
would still recreate identical bytes; unique domains remain the host's duty.

`evaluate_into` accepts either an owned `GarbledRequest` or a checked borrowed
`RequestView`. It writes one active output label, wipes evaluator scratch and
does not allocate. XOR is free; complemented edges swap Alice's pair meanings
and leave Bob's active label unchanged. Adjacent independent ANDs use the
existing paired garbling and evaluation functions. Tweaks use unique sequential
AND ordinals within each fresh garbling. The evaluator never reads plaintext
Alice inputs or plaintext Bob choices.

Buffers retain their original lengths/capacities across queries. The garbling
and evaluation timing intervals include scratch wiping. Frame encoding writes
into caller-owned exact-sized byte buffers; parsing returns borrowed views with
no allocation. Caller-owned plaintext, returned labels and encoded byte buffers
require the host's own erasure policy.

## Party boundary and cleanup

Alice's owners expose no Clone, Debug or Serde implementation. `AliceQuery` alone
retains the output map and live Bob wire pairs. `decode(&mut self, &Label)`
compares both complete candidate labels in constant time and consumes the map
on success or rejection. It drops the map in its retained slot rather than
moving it out of an Option and leaving deliberate residual payload storage.

`ot_sender_inputs` borrows exactly the live Bob input-index list and matching
wire pairs for an external sender adapter. `BobLabels::receive` admits exactly
the corresponding active-label batch. No actual OT backend, transport or
malicious-party check is implemented. The explicit feature-gated
`fixture_select_bob` helper performs local label selection only.

Bob's request owns only live Alice active labels, an optional constant-false
active label and half-gate ciphertexts. It contains no delta, pair, output map
or unselected Bob label. All owned secret buffers, input-label buffers and
retained workspaces implement explicit best-effort drop wiping. Nested active
label arrays are flattened to byte slices before zeroizing, preserving reusable
vector storage. This source-level guarantee excludes compiler-generated spills,
registers and copies made by callers.

## Exact bytes and frame checks

Request payload order is live Alice labels, the constant-false active label if
live, then `tg || te` for every AND. Its exact size is
`16 * live_alice + 16 * needs_constant + 32 * AND_count`. A reply is exactly one
16-byte active label. Public framing reuses the existing 84-byte GC `Header`.
Request and output parsers check bounded exact lengths, context, phase,
direction and sequence before returning borrowed data. The host must
authenticate the envelope and bind its suite/session/query to the exact static
program; framing supplies no authentication or program registry.

The generated zero-wall circuit is constant true: declared Bob bits remain
eight, optimized OT count is zero, request payload is 16 bytes, reply is 16
bytes, and the two framed values total 200 bytes. Bob receives a freshly random
constant-false wire label; Alice's complemented output map recognizes it as
true. No public all-zero label or delta is sent.

## Verification handoff

Feature-gated native unit tests cover repeated-query buffer reuse, raw material
and scratch wiping, one-use randomness, pending query rejection, output-map
consumption after invalid output, static-owner mismatch, exact framing, rejected
routes without partial output, borrowed-view equivalence and the zero-OT
constant circuit. The independent reviewer owns exhaustive ordinary geometry
tests and sampled actual GC tests. Root alone runs these tests and the IC
qualification; their run logs determine qualification status.

Root's first build identified three unsupported nested-slice Zeroize calls;
they were changed to safe flattened-byte-slice wiping. No algorithm, gate hash,
PRG contract or existing primitive was edited.
