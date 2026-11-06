# Physical proof-leaf review follow-up

This follows two P3 observations from the Opus 5.5 maximum-effort source review.
Baseline factory: `af6f967362a299ec973c89d5b7cfaec813c1a678`; SDK:
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, unchanged. Product code, layouts,
allocator behavior and the runtime-fix counter are unchanged.

## Buddy projection premise

The [trusted constructor](../../proofs/allocator/creusot/buddy_owner.rs) previously
created whole-parent raw pointers, then created safe field references through
`image` again. The revised leaf creates both field references through the
existing parent-derived raw fields. Header and payload still belong to one
actual aligned PageImage, with the actual repr(C) size/offset/alignment asserts.
It returns the original whole-parent-derived pointers, not narrower pointers
produced by the permission constructors. The [native helper](../../proofs/allocator/shared/buddy_owner_source.rs)
executes the corresponding reference-to-pointer erasures before the actual SDK
allocator runs. Full-body source audits reject both the former image reborrow
pattern and mismatched native projections.

This narrows the trusted source premise. It does not prove a universal Rust
aliasing model: the leaf still assumes that these temporary parent-derived
field references and Creusot permission conversions preserve the original raw
pointers for the specified disjoint accesses until the owner loan ends. The
header is initialized, payload elements are MaybeUninit, the allocation remains
live and unmoved, and no later image reborrow is allowed in the constructor.
No Miri or Stacked/Tree-Borrows qualification is claimed.

This distinction follows primary Rust documentation: [raw field-address
formation](https://doc.rust-lang.org/std/ptr/macro.addr_of_mut.html) avoids an
intermediate reference but still requires in-bounds field projection; converting
a raw pointer into a reference has additional validity obligations in the
[standard pointer documentation](https://doc.rust-lang.org/std/ptr/index.html).
The [Rust Reference](https://doc.rust-lang.org/reference/behavior-considered-undefined.html)
leaves exact aliasing rules unsettled. The UCG descriptions of
[Stacked Borrows](https://github.com/rust-lang/unsafe-code-guidelines/blob/master/wip/stacked-borrows.md)
and [Tree Borrows](https://github.com/rust-lang/unsafe-code-guidelines/blob/master/wip/tree-borrows.md)
are explicitly non-normative. The narrower pattern is a source-review inference,
not a new theorem about all those semantics.

## VecBounds derive admission

The query crate has 21 unproved original/derive files and 26 goals, including
its additional VecBounds Clone derive. Core-only exclusions remain 20 files and
25 goals. The [checked-Coma guard](../../tools/creusot_report.py) now includes
VecBounds among denied unchecked derived types. Ordinary Copy operations and
logical DeepModel declarations are distinct from a call to the unproved Clone.
A [mutation](../../tools/vec_bounds.py) inserts a real Rust `bounds.clone()` call
in the checked client; fresh translation must then be rejected at that client's
`clone_VecBounds` helper. The derive itself remains present and unproved.
No ResourceBacking implementation or payload authority is added to VecBounds.

## Qualification

Pending clean freeze and fresh results. Historical buddy/query proof identities
in their workstream notes remain unchanged. The new buddy TCB body requires fresh
source/layout/native and owning positive/control checks; unchanged query theory
inputs receive a byte audit plus fresh source-bound translation/inventory and
the exact derive-mutation rejection, without replaying unrelated query SMT.
