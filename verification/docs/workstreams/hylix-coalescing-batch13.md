# Hylix complete release/coalescing kernels — batch 13

Lane H starts from factory `a2f73e0b`, SDK
`16bbcc1f2f4a312631cad3ce74c6b2f044d09cd3`. It advances the
[batch-12 relink frontier](hylix-histories-batch12.md) and
[coalescing risk](../../../research/verification/experiments/2026-11-07-after-batch12-risk-priorities/stable-engines.md).
No product implementation changed; runtime-fix counter **2** is unchanged.
The reviewed original qualification below retains its precise bounded scope.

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
The complete deallocate caller's prior header-cache invalidation and final-owner
consumption are supplied boundaries; this lane does not re-establish them.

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

## Reviewed original cohort

Qualified producer `a396f847a2a9b04d2ffd3b12989cc2568cef24a8`, SDK at the
unchanged pin above. Root independently reconsumed all five original artifacts,
including canonical source/receiver reconstruction, source-authored obligations,
complete tool/stage/profile/environment/command/process records and delegated
native compiler/executable/dependency identities. A second read-only reviewer
checked source and valid fixture histories with no material correction. This
review did not rerun proofs or native cases.

| Original suite | Outcome | Seal SHA-256 |
| --- | --- | --- |
| `133909Z-body-control-1ba994d5` | Resealed changed tail repair rejected | `1177151682d629888628fde7062c96b632d5ed0942b0edb25049892054c0f50c` |
| `133910Z-native-1fa2558f` | Six full-SDK native histories pass | `b4b76aa3f9526946b586747cdd3021fffbe06a69ff2ec48b923a0fb0af1329d3` |
| `133928Z-rebin-5462b4e9` | Complete two-sided kernel and exterior coherence pass | `cecf5563aa6592d9f43226ba389223d1804b408d3ba024682639bb7853c5c84c` |
| `133941Z-tail-95f286c8` | Valid tail-retreat kernel and exterior coherence pass | `c171c0a303d86bc738c0b5ddf04aed8761fd33c841a165dffe061f7a1e61ede9` |
| `133951Z-negative-b17321f0` | Only false old-bin-head assertion fails | `5631357d8adb7e2be77166a4f68688e93efe428b7f67ff38d2dc0ccb43784a31` |

Original directories begin `verification/tmp/hylix-coalescing-20261107T`
under `playground/verification-20261107-13/h-extents/`; native uses
`hylix-histories-20261107T`. Original cohort map
`verification/tmp/hylix-coalescing-20261107T133955Z-cohort-433dfce4/map.json`
has SHA-256 `743c1c02a57b7af23324566e8d3f82432ee098e7bd003cef27f83ce470fb874c`.
The positives admit 1,740 checks including 52 assertions/four reached covers.
Original proof times were 5.083 and 3.525 seconds; the negative took 0.569 seconds.
Twenty-six combined admission tests passed. These timings are bounded proof
execution, not runtime measurements. General geometry/history, public cache
admission, future issuance and physical authority remain open. Reviewed generated
output is removed after preserving these authored findings.
