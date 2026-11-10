# Physical proof-leaf review follow-up

This follows two P3 observations from the Opus 5.5 maximum-effort source review.
Baseline factory: `af6f967362a299ec973c89d5b7cfaec813c1a678`; SDK:
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`, unchanged. Product code, layouts,
allocator behavior and the runtime-fix counter are unchanged.

## Buddy projection premise

The [trusted constructor](../../../verification/proofs/allocator/creusot/buddy_owner.rs) previously
created whole-parent raw pointers, then created safe field references through
`image` again. The revised leaf creates both field references through the
existing parent-derived raw fields. Header and payload still belong to one
actual aligned PageImage, with the actual repr(C) size/offset/alignment asserts.
It returns the original whole-parent-derived pointers, not narrower pointers
produced by the permission constructors. The [native helper](../../../verification/proofs/allocator/shared/buddy_owner_source.rs)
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
25 goals. The [checked-Coma guard](../../../verification/tools/creusot_report.py) now includes
VecBounds among denied unchecked derived types. Ordinary Copy operations and
logical DeepModel declarations are distinct from a call to the unproved Clone.
A [mutation](../../../verification/tools/vec_bounds.py) inserts a real Rust `bounds.clone()` call
in the checked client; fresh translation must then be rejected at that client's
`clone_VecBounds` helper. The derive itself remains present and unproved.
No ResourceBacking implementation or payload authority is added to VecBounds.

## Qualification

The physical-leaf and derive-guard changes were frozen at factory
`aeb3338af6376bbd5748c8b4a87dd557fdc57e44`, with SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. Fresh owning runs passed the complete
source/staging/layout, strict erasure, tool/configuration, independently printed
goal inventory and native-producer admission gates. Each logical run refreshed
the numeric, bitmap and bin producers, their positive covers and designated
false controls under the existing caps. The complete unmodified SDK native
owning witness passed with its exact sentinel and recorded compiler/artifact
hashes. The two logical controls preserve their true claims and add the
independent false claim; unrelated compiler or prover failures are not admitted.

| Check at `aeb3338a` | Result | Ignored output ID |
| --- | --- | --- |
| Owning positive | 15 reports, 97 goals, 248 closed leaves | `buddy-owner-20261106T022317Z-positive-efc8a324` |
| False pointer offset | 15 reports, 97 goals, 252 closed leaves, exactly one open acquisition main leaf | `buddy-owner-20261106T022624Z-wrong-origin-74d69208` |
| False free complement | 15 reports, 97 goals, 351 closed leaves, exactly one open owning-client main leaf | `buddy-owner-20261106T022954Z-wrong-complement-ac743f13` |
| Changed count body | Exact acquisition shadow erasure rejection | `buddy-owner-20261106T023323Z-erasure-d564320a` |
| Complete SDK native witness | `BUDDY_OWNER_NATIVE_OK` | `buddy-owner-native-20261106T021911Z-5ee78896` |
| Query translation/inventory | 212 checked files/865 goals; 21 unproved original/derive files/26 goals | `vec-bounds-20261106T023325Z-positive-f9357bef` |
| Real checked `bounds.clone()` call | Exact `admitted_client.coma` rejection for `['clone_VecBounds']`, before proof search | `vec-bounds-20261106T023448Z-derive-d7ea7cf0` |

These original receipts, staged hashes, native artifact hashes, printed
inventories and proof reports were reconsumed after recovery. Their recorded
`aeb3338a` source identity is preserved. No query SMT was replayed for this
derive-guard change.

### Complete theory comparison

The [comparison helper](../../../verification/tools/physical_theory_comparison.py) was first
frozen at `49079c7286ad7447e2eedec4e6046f6b8e83efe5`. Its fresh comparison-only
invocation is `physical-theories-20261106T025155Z-dce6945c`. It reconstructs full
Git archives for historical buddy `67a75a12e6096ad82134513578579e67f6b03182`,
historical query `f9c97ac7d2a50e378b1b660585dbee1ce98162da`, baseline
`af6f967362a299ec973c89d5b7cfaec813c1a678` and its current invocation source.
Each snapshot receives the exact SDK Git archive above, with the factory
gitlink checked. Archive/tree identities and every snapshot file are recorded
and rechecked. Historical stage functions run from their own snapshots; current
pinned tools perform strict erasure translation and print every crate theory
through the current original/derive classification and checked-helper guard.
The helper invokes no SMT search and does not recreate the historical proof
receipts or relabel those builds as fresh proofs.

The comparison reads raw `.why` bytes across the union of all paths, including
support and original/derive theories, without path, whitespace or other
normalization:

| Comparison | Complete result |
| --- | --- |
| Historical buddy to current | All 15 theories byte-identical; 97 checked goals at both sources |
| Historical query to current | 231 to 233 theories: 226 identical, five changed, two added, none removed |
| Baseline query to current | All 233 theories byte-identical: 212 checked files/865 goals plus 21 original/derive files/26 goals |
| Original `aeb3338a` evidence to current comparison | All 15 buddy and all 233 query printed theories byte-identical |

The historical query inventory contains 210 checked files/853 goals and the
same 21 original/derive files/26 goals. The complete historical/current delta is
listed below, relative to `page_pool/proof/`. Every entry belongs to the core;
all **15 new query theories and all 16 selected support theories** remain
byte-identical to the historical query proof inputs, including their imported
contracts and generated obligations.

| Status | Theory |
| --- | --- |
| Changed | `claim/claim_committed_without_growth.why` |
| Changed | `claim/completeness/impl_Pool_B/claim_committed_proof.why` |
| Changed | `claim/fresh_store_admitted.why` |
| Changed | `provider/resource_admission/committed_claim_borrowed_image.why` |
| Changed | `provider/resource_admission/initialize_and_install_borrowed_image.why` |
| Added | `claim/chain_alignment_one.why` |
| Added | `claim/chain_singleton_run.why` |

The core comparison mode was frozen at
`cda1aac1f82ea9e681b916d41b7f5de57d095cb1`. Its separate comparison-only output,
`physical-core-comparison-20261106T025632Z-7161b541`, directly checks the query
context against the freshly qualified baseline full-core checkpoint
`core-proof/verification/tmp/creusot-20261106T020426Z-48876649`. All **197 checked
core theories and all 20 original/derive theories** are byte-identical. The
only query-context additions are its 15 new theories and its explicitly
unproved VecBounds Clone. Reconsumption of all core reports confirms **197
reports, 779 goals and 3,168 closed leaves**. Thus every changed/new core theory
above maps to that fresh full-core proof; the unchanged 31 selected query
theories retain their historical proof qualification. This closes the
transitive producer-input comparison without treating translation as proof or
allowing an unproved derived helper into checked clients.

All outputs remain ignored under this lane's `verification/tmp/`, including
the reconstructed snapshots, `comparison.json` path/hash inventories,
`physical-{theory,core}-comparison.log`, and
`physical-retained-evidence-comparison.json`. Original historical result paths
in the buddy/query notes remain historical; their removed worktrees were not
recreated as proof runs.

These comparisons retain their original physical-lane source identities. The
later fb claim-caller change creates one checked theory difference from af6;
the old zero-delta result does not qualify that combination. The
[final composition admission](composition-review-batch8.md) records the exact
af6/fb map, complete component checks, owner-pinned artifact seals and current
reproduction commands. It requires a fresh merged-source query positive;
historical f9 proof reports are not reconstructed after their cleanup. Trusted
Rust bodies may be absent from printed theories, so source/contract pins and
native/control qualification remain separate from byte comparisons.

All 62 focused buddy, VecBounds, report and raw-comparison tests pass, including
changes in imported contracts, byte-significant whitespace, added/removed
out-of-scope files and symlink rejection. Documentation navigation,
research-index and whitespace checks pass. The projection/alias premise above
remains trusted; this work adds no Rust alias-model, Miri, general allocator or
payload-authority theorem. There is no SDK/runtime change, and the confirmed
runtime-fix counter remains **2**.
