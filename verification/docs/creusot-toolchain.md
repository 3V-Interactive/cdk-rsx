# Creusot frontend qualification

The production page authority uses `#[repr(u8)] Owner` casts. Upstream Creusot
0.14.0 does not support these enum casts in its logic and program backends.
Its MIR translation also drops discriminant reads intended for constructor
switches, while a numeric enum cast needs that read's value. The allocator
source remains unchanged; a small, reviewed verifier frontend patch supplies
the missing translation.

## Patch boundary

The [enum-cast patch](../tools/patches/creusot-enum-casts.patch) is applied to
upstream revision `65349025c67e69fcd7479f1f420fa5904f69bc27`. Its SHA-256 and
the installed frontend binaries are pinned in [creusot.toml](../tools/creusot.toml).
The [Nix override](../tools/creusot.nix) applies the immutable patch list to the
frontend derivation, leaving the upstream checkout clean and the solver
dependencies unchanged. No product toolchain is modified. Translation caches
are keyed by the resulting Nix installation identity.

One shared helper translates a nonempty enum with unit constructors and an
explicit unsigned eight-bit representation. It matches the actual Rust
constructors and emits their actual rustc discriminant values, rather than
their declaration positions. The operand occurs once. Numeric literals use
the verifier's existing target-typed literal machinery in both integer and
bitvector modes.

The helper covers ordinary logical terms, logical verification conditions and
program expressions. Supported MIR discriminant reads become explicit numeric
values before any subsequent ordinary integer conversion. Direct logical enum
casts support `u8`, `u64` and `usize`. Runtime casts may reach other integer types
through that intermediate `u8` and the existing integer-conversion support;
those are not blanket rejections.

A second reviewed [patch](../tools/patches/creusot-erasure-continue.patch) adds
`continue` to the erasure check's ANF representation
as a distinct operation, retaining the target loop's existing alpha mapping.
It neither ignores the operation nor conflates it with `break`. The tag is
appended to the encoded operation set, and all dependencies/erasure metadata
are rebuilt in a fresh installation-identity cache. This is a correspondence
checker change; runtime control-flow verification retains the existing MIR
translation.

A [for-annotation patch](../tools/patches/creusot-for-erasure.patch) changes
only the proof macro expansion. It uses the compiler's outer iterator match,
None-before-Some arms and a statement-valued inner match. Snapshot initialization
is inline and the erased marker is direct. The runtime match keeps the original
pattern; an erased Option-to-sequence snapshot precedes it, including an empty
append for None, so names in the user pattern cannot shadow ghost tracking.
This preserves iterator evaluation, borrowed-temporary lifetime and loop labels without relaxing ANF equality.
Earlier proposed checker changes for uninitialized ghost declarations and
empty-block markers were superseded and are not part of the pinned tool.

The [closure patch](../tools/patches/creusot-erasure-closures.patch) compares
closure kind, signature, ordered capture types/modes/initializers and body.
Captured expression reads remain explicit operations; writes cannot move across
them. Each body gets a fresh variable/label namespace and a checked HIR-owner
relationship. Only constructor-paired closure IDs may be renamed, injectively.
Unknown runtime variables and complex parameter/body patterns fail closed.
The [literal patch](../tools/patches/creusot-erasure-typed-literal.patch) retains
both exact ScalarInt bits and target type for compiler-generated literals.
It never replaces a zero-sized constructor representation with a HIR zero.
New encoded variants are appended; dependencies and metadata are rebuilt with
the immutable installation identity. Neither extension changes MIR algorithms.

The [tail-loop patch](../tools/patches/creusot-erasure-loop-coercion.patch)
retains the enclosing loop scope through Rust's `NeverToAny` coercion. The
normalizer already erases that coercion; previously it missed the loop label
when a never-returning loop occupied a value position, rejecting identical
`continue` bodies. Only a chain of those coercions may be traversed; other
scopes remain distinct, and jump targets still require the exact established
label correspondence. Labels print their numeric HIR identity because an
expression need not name a binding; this also fixes a diagnostic-only panic.
Independent source review found no relaxation of body or target comparison.

The seventh extension, the
[builtin-index patch](../tools/patches/creusot-erasure-index.patch), retains the
indexed place and each ordered bounds check before subsequent index effects.
It distinguishes reads, writes, compound assignment and overloaded calls.
The [index scope and controls](workstreams/index-frontend.md) record the two
evaluation-order defects found in an earlier candidate and the corrected
qualification. Array/slice support is not general raw-reference or lifetime
equivalence.

The eighth extension, the
[immediate permission-place patch](../tools/patches/creusot-erasure-perm-place.patch),
recognizes only the pinned permission intrinsic immediately beneath a
dereference with an immutable local/parameter pointer. It preserves callee,
pointer and permission-argument effects in order. Let-bound/escaping references
and computed/mutable pointer bases retain their existing rejection paths.
The [permission-place scope](workstreams/perm-place-frontend.md) records the
callee-effect repair, logical permissions, compiler refusal and native controls.
Erasure correspondence never supplies the permission being required, and this
extension does not establish general Rust alias/lifetime soundness.

Other enum representations and non-unit constructors remain outside the added
feature. The old constructor-switch handling remains for unsupported enums
when the discriminant read is the last statement consumed by the same switch.
The patch does not establish the soundness of that existing switch translation
or of the verifier itself.

This is an explicit extension to the trusted verifier frontend. It adds no
allocator axiom, trusted ownership algorithm or source normalization. Production
shadows still pass `--erasure-check=error` against the true original bodies,
including the inline enum casts.

## Regression qualification

With the separately provisioned, authenticated installation, run the
[fixture suites](../proofs/toolchain/creusot/README.md) sequentially in one
checkout so their mutable cache has one owner:

```sh
python3 -B verification/tools/creusot_frontend.py
python3 -B verification/tools/creusot_closures.py
python3 -B verification/tools/creusot_index.py
python3 -B verification/tools/creusot_perm_place.py
```

Component runs do not install or update tools. The current eight-patch pin
selects immutable installation
`6jsb7a72jzazhdgzpil4sh0w75lk8a70-creusot-wrapped`. The
[repaired fixture checkpoint](workstreams/index-frontend.md#repaired-fixture-qualification)
records qualification at factory `a9fc1fa8` and the later native-admission
refresh at `2e40898c`. These are identity-bearing historical results, not fresh
batch-14 executions. Index, immediate-permission, existing frontend and closure
suites retain separate logical, translation-only and designated-rejection
populations. None qualifies the verifier/compiler or whole allocator generally.

The descriptions below preserve the earlier enum/loop/closure progression.

The fixture uses symbolic enum arguments with discriminants 0, 17, 18 and 255.
Declarations are deliberately out of numeric order, and 18 is implicit after 17.
Expected results are independent literal matches. Rust const evaluation also
checks every declared tag and target. Comparing two translated cast expressions
alone would not detect a common translation error.

Qualification passes 13 enum proof files covering `u8`, `u64` and `usize` in ordinary,
bitvector, logical and ghost-program contexts, including source-body erasure.
The wrong-tag control leaves exactly the designated function's obligation open
while all other twelve functions prove. Other controls require an erasure
failure for an altered body and compilation rejection for unsigned-16-bit,
signed-eight-bit, payload and unsupported direct logical-target cases. A
generic compiler failure does not satisfy a designated control.

Two additional source-erasure-linked loop proofs check ordinary and nested
`continue`, including renamed loop labels and checked decreasing variants.
They pass for arbitrary native `usize` inputs. Mutating a continue into a break,
or changing its target from the inner loop to the outer loop, must fail erasure.
The original enum/continue subset checks fifteen positive proof files and
eight expected rejections. Three further literal proofs check explicit and
implicit discriminants, with two negatives separately altering the NamedConst
variant and the scalar offset. Two for-loop proofs establish the exact iteration
count and single evaluation of an effectful iterator expression. Four controls
change a body, iterator, tuple field use or a shadowed pattern value and must fail erasure. Five additional for functions check borrowed
temporaries, nested labeled flow, tuple-array nesting, patterns named `produced`
and owned non-Copy tuples by strict translation only. The complete frontend
command originally passed twenty logical proof files and fourteen expected rejections.
The [tail-loop fixture](../proofs/toolchain/creusot/tail_loops.rs) adds two
logical proofs for value-position loops, including nested renamed targets.
Its scalar countdown checks termination; the nested proof checks partial
correctness. Three controls change a jump kind, nested target or body and must
fail strict erasure. The target control enables debug diagnostics and also
checks that rejection does not panic. The historical command passed **twenty-two
logical proof files and seventeen expected rejections**, plus the five separate
translation fixtures. That suite and the closure suite below passed with
immutable installation `vh7k7r6hq1mxnba9hi589ajg1ciliw3c-creusot-wrapped`.
The later eight-patch qualification above also inventories the previously
omitted generated `Clone<Tag>` report; these older counts must not replace its
complete report population.

Run `python3 verification/tools/creusot_closures.py` for the separate closure
correspondence suite. Ten positive functions pass strict erasure translation;
eleven negatives reject changed bodies, capture choice/order/mode, read-before-
write timing, effect order, binder types/counts, nested changes and unsupported
complex parameter/body patterns. Callback-driving helpers are trusted fixture
scaffolding; these are correspondence checks, not logical helper proofs.
Independent review caught lost captured-read timing and lossy body patterns in
the draft extension; the final feature retains reads and rejects those patterns.

The dedicated suite and page-authority proofs are the qualification performed
here. The Nix override disables the frontend package's upstream check phase;
dependency and prover package checks remain enabled. This is not a claim that
the complete upstream verifier test suite or the compiler has been formally
verified. Creusot, rustc, Why3, their library specifications and the SMT solvers
remain trusted components.
