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

This early patch is **unqualified** until the integration owner reviews it,
builds a new immutable pinned frontend, and runs these controls plus the complete
existing logical and closure fixtures. Existing pins and installed tools are
unchanged. Further raw-permission/reborrow compatibility may remain a separate
blocker even after builtin indexing is supported. No product code changes.

The integration owner reproduced one related erasure-order defect with the
pinned production compiler: primitive assignment and primitive compound
assignment both execute an effectful RHS before the indexed destination (trace
21), while the old ANF normalizer visited the LHS first. The candidate corrects
that order for both primitive THIR nodes. Overloaded operators remain ordinary
calls. Positive RHS-first spellings and exact index-first negative controls
cover both forms. This is a verification-frontend defect; no SDK runtime code
was changed. Acceptance still awaits the new immutable frontend qualification.
