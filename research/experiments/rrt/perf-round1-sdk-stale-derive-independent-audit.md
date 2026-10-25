# Independent audit of the integrated value-slot failure

The integrated `6f6faa9a` focused run passed seven value-slot tests and failed
two pure `same_references` assertions: `Links` at test line 72 and the generated
Document slot at line 143. This follow-up made no production changes or builds.

Comparing that revision with passing SDK source `28d45999` found all required
proofs present: the Retained array implementation, both derive generators,
Cell identity equality, and ByteSlot/NativeSlice identity equality. The relevant
source differences only change the Cell/NativeSlice schema calculation. That
calculation does not enter either boolean proof. The unaccepted `26504194`
cache commit changes storage/pool behavior, not these proofs; it is not a
missing proof prerequisite.

Independent read-only inspection of the original failing executable established
a compiled/source mismatch. Its path was
`rrt/tmp/perf-round1/sdk-cache-test-target/x86_64-unknown-linux-gnu/debug/build/cdk-rsx-store/83106f2f472fe906/out/inline_values-83106f2f472fe906`;
SHA-256:
`33f6f35918a7c8bb5ddea30d9b4ffed7fa6e5b9a1d52609c07fae1be8ad2c4b7`.

`addr2line -f -C -i` at `0xf8253` resolves the inlined
`<Links as Retained>::same_references` to the integrated source's
`retained.rs:175`, followed by ValueSlot's `inline.rs:194`. At `0xf8a1c` it
resolves the generated Document slot to the same default trait implementation
and wrapper call site. The disassembled inline branches copy their typed
values, then compare two constant `Option<u32>` values; they never compare the
child identities. The `.rodata` operands are `Some(1)` at `0x23ea8`
(`01000000 01000000`) and `Some(0)` at `0x23d38`
(`01000000 00000000`). This is precisely the conservative default
`REFERENCE_DEPTH == Some(0)`, explaining both false results. It is not the
override emitted by the checked derive source.

The SDK lane independently reported that a fresh target built from exact
`6f6faa9a` passed all nine tests. It also traced the reused proc-macro artifact's
DWARF compilation directory to `ranked-edges/ver1`, whose older derive lacked
the proof methods, and preserved its binary, proc-macro library, fingerprints
and fresh verbose build under
`rrt/tmp/perf-round1/integrated-valueslot-cache-audit`. Those fresh execution and
cache-origin observations are the SDK lane's evidence; this lane independently
checked the failing executable and compared the source. No wrapper source fix
or cache-commit dependency is established by this failure.
