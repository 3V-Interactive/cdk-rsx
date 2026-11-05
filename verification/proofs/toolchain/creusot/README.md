# Creusot frontend fixtures

From the repository root:

```sh
python3 verification/tools/creusot.py setup
python3 verification/tools/creusot_frontend.py
python3 verification/tools/creusot_closures.py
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
proof files and eight expected rejections cover that original subset.

The [literal fixture](enum_literals.rs) adds three proved functions and two
controls distinguishing an explicit enum discriminant from its implicit offset.
The [for fixture](for_loops.rs) adds two proved count/evaluation functions and
four erasure controls. Five further functions check borrowed temporaries, nested
labels, tuple-array patterns, name shadowing and owned non-Copy tuples by strict
translation only. The [tail-loop fixture](tail_loops.rs) adds two logical
proofs for loops wrapped in never-to-value coercions, including nested renamed
targets. Its three controls change a jump kind, target or body; debug rejection
also checks that expression-label diagnostics do not crash. In total twenty-two
logical proof files and seventeen expected rejections pass.

The separate [closure fixture](closures.rs) checks ten positive source erasures
and eleven designated rejections, including captured read timing and unsupported
patterns. These translate strictly; callback-driving helpers are not logically
proved. See the [toolchain scope](../../../docs/creusot-toolchain.md).

The runner also checks a false literal expectation, an altered erased body and
unsupported enum representations/constructors/logical targets. Every other
enum function must still prove in the wrong-tag control. Tool identities,
source hashes and dependency locks are checked; output stays under ignored
`verification/tmp/`. The runner owns a separate cache, with target directories
keyed by the installed verifier identity.

Logical cases first translate without proof search. The shared
[goal inventory](../../../tools/creusot_report.py) independently enumerates each
fresh Coma theory and its imported obligations before the prove-only stage.
Report admission checks exact relative file paths and complete goal sets,
including the twelve successful files in the wrong-tag control. The closure
suite and the five separate for-loop translation functions retain their explicit
erasure-only scope; they do not admit logical proof reports.

Current frontend logical cases inventory and prove the whole generated crate.
Both enum variants additionally require the generated `Clone<Tag>` producer at
`impl_Clone_for_Tag/clone/proof.json`, with main goal `vc_clone_Tag`. It must be
closed in the wrong-tag control as well. The earlier component counts above
describe the prior client scope; fresh qualification of this added producer is
pending.

These tests exercise the patch and catch the selected bad cases. They do not
formally prove the verifier's translation code or remove the trusted frontend
boundary.
