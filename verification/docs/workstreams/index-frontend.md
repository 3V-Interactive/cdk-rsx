# Builtin indexing in strict erasure

Factory source `430ec47887efde032f48b5e6735d3697017f0758`, SDK
`409a7176096c06c2dd9b7e491e8dc630951e83b4`. The first actual `set_free` annotation
probe was rejected by the pinned erasure frontend because builtin indexed reads
and places had no ANF representation. This is a tool-compatibility failure, not a
production allocator counterexample or a qualified allocator proof.

The candidate [patch](../../tools/patches/creusot-erasure-index.patch) records
builtin indexed reads with base/index operands in evaluation order, and indexed
places with a lifetime-bearing projection containing the normalized index.
Projection equality uses the checker's variable mapping through `equate_value`;
derived raw identifier equality would incorrectly compare local compiler IDs.
The read/store/RMW distinction and all existing assignment tags remain intact.
Bounds checks stay implicit in the same Rust indexing operation: no unchecked
access or range assumption is substituted by the erasure normalization. Overloaded
`Index`/`IndexMut` retains its ordinary call identity; it is not rewritten into a
builtin indexing operation.

The [fixtures](../../proofs/toolchain/creusot/indexing.rs) cover actual logical
read, write, RMW, nested indexing and selected-array frames. A separate explicitly
translation-only module checks side-effectful indices, order/multiplicity and
unchecked indexing correspondence. Its false preconditions establish no logical
producer guarantee. Qualification must reject changed indices, arrays, stores,
RMW operators, repeated/reordered effects and weakened bounds-failure paths.

At the initial checkpoint this patch was unqualified: it required owner review,
a new immutable frontend build, and these controls plus the complete existing
logical and closure fixtures. Raw-permission/reborrow compatibility remains a
separate obligation from builtin indexing. No product code changes.

The integration owner reproduced one related erasure-order defect with the
pinned production compiler: primitive assignment and primitive compound
assignment both execute an effectful RHS before the indexed destination (trace
21), while the old ANF normalizer visited the LHS first. The candidate corrects
that order for both primitive THIR nodes. Overloaded operators remain ordinary
calls. Positive RHS-first spellings and exact index-first negative controls
cover both forms. This is a verification-frontend defect; no SDK runtime code
was changed.

## Qualified indexing checkpoint

The first built candidate passed the five logical indexed functions and nine
preceding mutation controls, but **accepted** the changed assignment-order
fixture. That run was refused and is not a qualified result. A prior attempt
stopped at fixture type errors from unsuffixed machine-width literals; those
were corrected in `8f34038d`, without changing the executable targets.

The focused correction `f0b2ba55` preserves RHS-first evaluation for both
primitive assignment forms. Owner-built immutable tool
`/nix/store/savkdbfr09n4m9nk399b2hqfm17k1x7b-creusot-wrapped`, authenticated by
the current [pin](../../tools/creusot.toml), passes five logical reports/goals,
eight explicitly translation-only functions and all eleven exact altered-source
controls. The complete existing frontend suite passes 22 logical proof files,
17 designated rejections and five translation-only functions. The separate
closure suite passes ten strict erasures and eleven designated rejections.
No solver budget was enlarged or failed proof accepted. This qualifies the
indexed-syntax extension; allocator source consumers still need their own
qualification, and no escaping/broad raw-reference normalization is implied.
