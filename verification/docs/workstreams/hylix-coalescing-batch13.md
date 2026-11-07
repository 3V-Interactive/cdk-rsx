# Hylix complete release/coalescing kernels — batch 13

Lane H starts from factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It advances the
[batch-12 relink frontier](hylix-histories-batch12.md) and
[coalescing risk](../../research/experiments/2026-11-07-after-batch12-risk-priorities/stable-engines.md).
No product implementation changed; runtime-fix counter **2** is unchanged.
Final qualification is pending independent review at this initial scope commit.

The [runner](../../tools/hylix_coalescing.py) selects complete unchanged actual
release_slab, remove_list, insert_list, retire_descriptor, link_extent, free_bin,
validate_slab and must bodies, with actual Allocator/Slab/Block declarations and
source constants. Actual RefCell<Option<Allocator>>::get_mut remains. The
receiver is an exclusive seven-key descriptor-table context: reads/writes are
checked direct value operations and successful metadata IO. No already correctly
coalesced output or list/retirement algorithm is supplied in place of the source.

## Checked contract and bounds

Two initially coherent fixed-geometry cases execute the entire source release:

- Two 512-byte free neighbors share bin 9 around the released one-slot slab.
  A live right guard prevents tail reclamation. Removing the first neighbor
  changes the second's list predecessor; the actual later read must consume
  that producer state. Their exact 1536-byte union is relinked and inserted in
  bin 10, preserving both live outer token identities.
- A free left neighbor precedes the final one-slot slab. Their exact union is
  reclaimed from the logical frontier; the left live guard becomes tail and its
  outgoing edge clears. A canonical completed state does not contain an already
  free rightmost neighbor ending at allocator.end, so that impossible input is
  deliberately absent from the tail fixture.

An unrelated 2048-byte free extent lies behind a live barrier, retaining bin 11,
its mask bit and complete descriptor. Descriptor keys 4096–4480 are inside the
protected 4096–4608 metadata island. The affected payload begins at 7168, and
every active extent remains outside metadata, within the new logical frontier
and disjoint. Arbitrary in-bounds row/bin/pair observations check the entire
seven-row graph, 53 partial heads and 64 free heads, including reciprocal
physical-order links, bin/mask agreement and exact touched dirty flags.

All valid 24-bit counters are symbolic; live one-slot counters are nonzero and
first equals counter. Retired-neighbor and final-tail descriptor stacks preserve
each counter and push only nonexhausted descriptors. Existing free-list suffix,
descriptor cursor/limit, live outer metadata, namespace label and unaffected
free bin stay framed. Required covers include exhausted and reusable counter
branches. Actual validate_slab accepts the old live token before release and
refuses it afterward; live exterior tokens remain admitted.

This is immediate canonical-descriptor refusal. No claim_slab issuance,
take_descriptor replacement, future reuse/header admission, whole deallocate or
header-cache invalidation theorem follows. The old token is a nonowning value;
the caller supplies consumption of the final allocation before passing its
pending live-zero Slab. The source release itself derives all new metadata.

The descriptor table is not the real cached byte provider. Numeric origins and
IDs grant no physical permissions. Actual WorkingSet/cache coherence, physical
payload/metadata authority, constructor/history induction, arbitrary geometry or
graph cardinality, failure IO and IC rollback remain explicit lower frontiers.
Rust/compiler/stdlib/Kani/CBMC models are trusted. No annotations or runtime
bookkeeping enter production. Global unwind 16 retains default checks and the
ordinary 90-second harness cap; there is no repeated whole-8KiB SAT pilot.

## Reproduction and controls

```sh
python3 -B verification/tools/hylix_coalescing.py all
PYTHONPATH=verification/tools python3 -B -m unittest test_hylix_coalescing
```

The semantic negative reaches the real two-sided merge and falsely retains the
old bin-9 head; only that designated assertion may fail. A separate source
control changes the actual tail repair to the retired descriptor and must fail
canonical reconstruction even with a resealed local receipt. Source-authored
assertion/cover inventories are fixed before execution. Complete deterministic
environments, commands/cwd, actual exits and original seals support `audit
--output PATH --seal-sha256 HASH`.

The fresh native complement delegates to the existing Hylix histories runner's
six complete-SDK cases: exhaustion/stale refusal, split/coalesce/live bytes,
metadata-island protection, mixed resize/reopen and fatal post-mutation IO with
test-host snapshot restoration. That finite actual-provider execution is
distinct from these formal metadata contracts and from IC rollback. The SDK's
one product-compiler link is preprovisioned read-only; no tool installation or
shared mutable target is used.

An initial six-row two-sided caller at `dd2415209` passed. The seven-row tail
caller at `1e457745a` passed with nonzero unrelated free-bin state; final added
global reciprocal/interval/head assertions require the final fresh cohort.
Those pilot identities do not qualify later source. Ignored original evidence
is preserved for root review and removed afterward; generated evidence is never
committed.
