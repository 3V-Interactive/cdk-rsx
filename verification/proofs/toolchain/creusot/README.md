# Creusot frontend fixtures

From the repository root:

```sh
python3 verification/tools/creusot.py setup
python3 verification/tools/creusot_frontend.py
```

The [enum fixture](enum_casts.rs) qualifies the
[pinned frontend extension](../../../docs/creusot-toolchain.md), rather than an
allocator algorithm. Thirteen positive proof files pass. Symbolic inputs use
zero, nonordinal, implicit and maximum-byte discriminants; independent literal
expectations test executable, logical and ghost paths in integer and bitvector
modes.

The [loop fixture](continue.rs) adds two ordinary/nested-continue proofs with
renamed loop labels and checked termination variants. Changed operation kind
and changed target-loop controls must fail erasure. In total fifteen positive
proof files and eight expected rejections pass.

The runner also checks a false literal expectation, an altered erased body and
unsupported enum representations/constructors/logical targets. Every other
enum function must still prove in the wrong-tag control. Tool identities,
source hashes and dependency locks are checked; output stays under ignored
`verification/tmp/`. The runner owns a separate cache, with target directories
keyed by the installed verifier identity.

These tests exercise the patch and catch the selected bad cases. They do not
formally prove the verifier's translation code or remove the trusted frontend
boundary.
