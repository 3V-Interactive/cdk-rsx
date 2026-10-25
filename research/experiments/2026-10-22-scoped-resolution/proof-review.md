# Independent review: scoped Store resolution

Reviewed the experiment worktree only; no source edits, builds, measurements,
targets, locks, viewers or PocketIC instances were changed. Main and neighboring
repositories remained read-only. This reviews the first eight-file prototype
freeze from Main `b950f3e0`, with candidate Wasm
`eef4dc3f817396402d0d5f705060bc12345f48f7d07c45b2b4d0d35e40ecd1c4`.
Later source edits require a review delta. Performance qualification is pending.

## Safety conclusion

The shared revocation-epoch proof is sound for the audited safe API, provided all
future invalidating publications keep going through the same checked boundary.
Equality establishes that an admitted cell/type is still current; it does not
establish borrowing, ownership or frame lifetime. The implementation retains
those independent fences.

The first reviewed draft stamped `bind` with the epoch *after* the slot snapshot
and owner-supplied `physical_contract()`. That could certify a stale snapshot if
contract code caused an invalidation. The owner fixed this by capturing the epoch
before the snapshot. `Scope::create` similarly captures before `bind_owner`.
Higher-ranked closures prevent references escaping; they do not prove callback
purity or absence of effects. No remaining safety blocker has been identified in
the reviewed freeze. There are no outstanding must-fix safety findings; this is
not performance or lifecycle qualification.

## Audited invariants and paths

| Path | Required invariant / review result |
| --- | --- |
| Fast access | `Context::resolve_cached` checks healthy authority and namespace before comparing the private proof. Only proof equality returns the saved pointer. Mismatch runs the original generation/state/pointer/binding-epoch validation before dereference. |
| Service refresh | The private `binding::Memory` Cell is refreshed only after successful full validation; its identity/pointer/type never change. Copied raw ModuleRefs retain their original proof and safely stay on fallback after revocation. Hylix now delegates through the same native binding rather than maintaining an independent unchecked cache. |
| Native aliases / multiple Stores | Clones share `Core` namespace, epoch and poisoning. Separate Stores receive separate namespaces. A nonowning ref cannot resurrect a dropped Core because no access Scope for that authority remains. |
| Wasm aliases / reopen | Executor hot controls hold the admitted directory address, namespace and epoch. Same-authority reopen preserves the existing epoch; an inconsistent authority rejects. Reset occurs only at checked executable startup, when transient service bindings must be rebuilt. |
| Invalidating Slot changes | `Store::update` stages a copy, compares pointer, generation, binding epoch, semantic/physical contracts and entry into CONVERTING/VACANT, then checked-increments the shared epoch before publishing. Exhaustion leaves the live Slot unchanged. All production update closures audited are short assignments with no user callbacks. |
| Retirement / pointer reuse | `remove` publishes vacancy and revokes before `destroy` can invoke user Drop. Reuse only fills a previously vacant slot, whose prior refs have already been revoked; generation also changes. Same-address conversion is rejected by binding epoch after fallback. No check opens a freed cell to validate its identity. |
| Conversion / reentry | CONVERTING plus pointer zero is published with revocation before moving source Data or invoking either converter. Old raw refs and service caches then fall back to Borrowed. Target pointer/type publication revokes again while state remains CONVERTING. Target refs are unavailable to callbacks and are returned only after the final noncallback state publication. |
| Native conversion failure | Every fast path first checks poisoning. ConversionGuard quarantines failed native conversion; Core Drop skips guessed destruction of poisoned cells. The existing outer-owner unwind check remains. |
| Move / detach | Parent and ATTACHED/DETACHED-only transitions preserve a live cell and intentionally do not revoke. Detached refs remain usable within the frame. Final orphan release revokes before freeing, including subtree retirement through child Drop. |
| Last native Core Drop | This direct destruction path has no epoch bump, which is safe because the last owning authority is already gone and no Scope borrowing it can coexist. Remaining ModuleRefs are nonowning and cannot open a scope. |
| Borrow / async / query boundaries | RefCell exclusion in write frames, read-only checks, module/frame loans, Active nesting exclusion and query write rejection remain. Guards/views cannot escape the HRTB frame. Owned ModuleRefs/services can cross await and require fresh access plus epoch validation on resumption. |
| Persistence boundary | ModuleRef fields and service proof Cells are private and have no NyxusData implementation. Hylix Memory wraps the transient native binding. None of these pointers/proofs are added to PhysicalDirectory, Slot or retained module schemas. Unsafe custom admission still must exclude transient pointers. |

Exact source points in the reviewed worktree:

- [Authority admission](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/backend.rs:204), [epoch validation](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/backend.rs:222), [checked revocation](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/backend.rs:242).
- [Staged Slot publication](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/backend.rs:341), [vacancy publication](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/backend.rs:413), [admission capture order](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/backend.rs:424), [last-Core destruction](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/backend.rs:80).
- [Fast/fallback/cache boundary](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/scope.rs:107), [conversion](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/scope.rs:237), [release before destruction](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/scope.rs:344), [fresh creation](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/scope.rs:467).
- [Private ModuleRef proof](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/lib.rs:144), [native binding cache](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/binding.rs:75), [Hylix reuse](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/hylix.rs:294), [packed executor authority](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-executor/src/hot_control.rs:186).

## Page-fee conclusion

Removing directory resolution does **not yet establish a complete-execution page
fee reduction**. `ModuleRef::{read,write,children}` still opens the retained cell;
application descriptors still need their ordinary reads. Child reference lookup,
structural changes, root open/contract inspection and fallback validation still
use the directory. A global invalidation makes each service validate once; raw
ModuleRefs can require repeated fallback indefinitely.

The historical `48c5543e` FixedVec diagnostic has 96 distinct H33 read bytes in
`playground/segments/bulk-recovery/main/fixed-vec-get/reads.json`. Directory-shaped
ranges cover 56 bytes at `0x210220`, `0x210250`, `0x210898`, `0x210908`; another
40 bytes are read at `0x212020`, `0x212030`, `0x212060`, `0x212168`. These latter
ranges are consistent with the module cell/inline descriptors sharing H33, so
the page could remain accessed after its opening directory read disappears.
This is a layout/source inference, not individual read-pixel source attribution.
The exact old artifact and first-fault provenance are pinned by
`research/experiments/2026-10-22-sdk-entry/bulk-recovery/diagnostic/README.md` and
`playground/segments/bulk-recovery/main/source-attribution-receipt.json`.

H33/H34/H120 and the 80,000/160,000/80,000 fee observations belong only to that
`48c5543e` diagnostic artifact. They must not be relabeled as the pinned
`2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`
qualification. Added transient widths also need an App-inline/overflow check.

## Recommended qualification

- Keep focused native proofs of the admitted first access without any directory
  borrow; unrelated revocation and one-time shared-service refresh; stale raw
  refs; conversion callback reentry; native poisoning; detach-until-finalization;
  namespace isolation and nonwrapping epoch exhaustion. Most now have direct
  tests in the freeze. The owner reports 20 native unit tests, 14 Hylix tests and
  13 doctests passing; this reviewer did not run them or touch their targets.
  Existing namespace, move/retire, address-reuse and poison cases remain, and
  [the four new tests](/srv/shared/code/icrustmem/playground/scoped-resolution-20261022/worktree/ver1/crates/cdk-rsx-store/src/tests.rs:527)
  exercise directory bypass, service refresh, converter reentry and exhaustion.
- Add a regression for invalidation during `physical_contract` admission, and
  cover Hylix whole-record plus nested field cache refresh after unrelated
  revocation. Same-authority reopen after revocation needs Wasm coverage because
  native clones do not exercise the executor's singleton authority cell.
- On the pinned qualification server, use matched complete gets and complete
  Heavy16/recovery checks with exact source/artifact receipts. Compare accessed
  and dirty regions for the whole execution, then use first-fault/source and
  complete read masks to explain any surviving page. Include startup/KEEP/
  conversion rejection/rollback and query behavior.
- Reject the candidate for this page-elimination objective if only check CPU
  falls while the same regions remain charged. A separate provider-header or
  retained-descriptor placement experiment may target a real extra region;
  copying descriptor snapshots needs its own mutation/ownership proof. Do not
  remove borrow/lifetime checks or assume a directory-opening fault is a
  directory-exclusive fee.

No web research was needed: this review concerns current local implementation
and receipt-pinned local evidence, not uncertain external platform facts.
