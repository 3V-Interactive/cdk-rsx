# Scoped Store resolution: rejected page-elimination experiment

The candidate removes repeated directory validation from already admitted module access, but **does not remove a charged heap region in the focused Minima layout**. Reject this freeze for the metadata-page objective. All corresponding accessed and dirty heap sets, all page-fee distributions, and all page-count distributions match across 1,024 measured physical executions. Four read rows improve by 9–257 complete instructions; SortedMap regresses by 3.5 instructions. The best read gain is 0.06066% (257 instructions on the distant-32 row). This conclusion applies to the tested fixture and current freeze; other layouts could place directory and live Data on different regions. No larger hot persistent header, provider repacking or collection layout experiment was attempted.

Main remains `b950f3e0be72f77ffaae2b8d6738e7b8511c789d`. The prototype commit is `885ba762` and lives only on `experiment/scoped-resolution-20261022` in `playground/scoped-resolution-20261022/worktree`; it is not an accepted SDK change. Frozen SDK/app controls and neighboring repositories remain unchanged.

## Exact experiment

The normal qualified control is `8cf05dfcdbea7b52f8fa62feb5c57536625dbe52abb9b65b7212cfe50db0bf17`, at the receipt-pinned core artifact in [source identities](source-identities.json). The candidate is `eef4dc3f817396402d0d5f705060bc12345f48f7d07c45b2b4d0d35e40ecd1c4`. Both use canonical wasm64 preparation, the pinned compiler, optimized debug/source artifacts, matched optimization/ABI flags and equivalent path remappings. The actual Wasm DWARF reports App growing from 216 bytes to 272; it remains inside the existing inline root-header limit.

The source comparison covers 8,314 identical normalized paths. All 25 Minima application files match exactly. Differences are the eight experimental SDK source/test files and an unrelated candid-probe README already changed in Main. [Source comparison](source-comparison.json), [source patch](source.patch) and [per-file identities](source-identities.json) preserve the exact change. Canonical building held the shared Wasm lease through the worktree environment, full locked offline metadata, content/checksum freshness, a fresh native Wire descriptor and before/after source capture. No mtime-only reuse or private compiler was used.

Both artifacts were freshly installed and populated using the unchanged 100 committed batches plus freeze. Each of eight rows had one warmup at key 431, followed by 64 consecutive fresh update calls with the same 64 varied keys. Preparation, codecs, business work, replies and cleanup remain in complete endpoint totals. Body Counter0, cycle debit and host time are retained separately; no no-op subtraction was performed. Neither population nor an upgrade was profiled.

Every timing trace used the unchanged accepted hardlink-based client and PocketIC SHA256 `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`. One owned server held coordinator slot 1 through its lifetime; it is stopped and the lease released. The earlier 48c diagnostic's numbers were not reused. Aligned page IDs remain artifact-local; in this pair the corresponding complete heap sets nevertheless match exactly at every measured key. All 16 raw traces are retained with checksums, completeness receipts, cycle boundaries and sequence ranges in [the trace index](trace-index.json).

| Row | Control complete instructions, mean | Candidate mean | Delta | Heap fees, both |
| --- | ---: | ---: | ---: | ---: |
| FixedVec one | 414705.84375 | 414696.84375 | -9 | 400000 |
| FixedVec distant 32 | 423683.84375 | 423426.84375 | -257 | 400000 |
| FrozenSortedMap one | 508594.9375 | 508598.4375 | +3.5 | 480000 |
| Hylix Map one | 1042856.421875 | 1042822.421875 | -34 | 960000 |
| Nyxus Map one | 669157.5 | 669148.5 | -9 | 653750 |
| FixedVec write | 652876.84375 | 652884.84375 | +8 | 480000 |
| Hylix Map write | 1311455.03125 | 1311439.03125 | -16 | 942500 |
| Nyxus Map write | 826084.703125 | 826092.703125 | +8 | 812500 |

[Comparison JSON](comparison.json) preserves exact totals, means, minima/maxima, body counters, cycle debits and host windows. These focused measurements do not establish latency or workload capacity improvements. Source and the historical read masks explain the failed hypothesis: the region first opened by directory validation also holds live Tables cell/inline descriptor bytes. Skipping its directory accesses still leaves an application access to the region. This is a source/layout inference, not per-pixel source attribution from a new profile. No additional profile was needed to reject the fee hypothesis.

## Proof implemented

A private, nonpersistable ModuleRef carries its admitted revocation epoch. Scoped access checks the healthy Store authority and namespace, then compares the shared epoch before using its admitted pointer. Mismatch runs the original generation, state, pointer and binding-epoch resolver. It never reads freed cell memory to validate a handle.

Native Store aliases share namespace, poisoning and epoch through Rc Core. Wasm places directory authority, namespace and epoch beside existing packed transient frame controls. Same-authority reopen preserves the epoch; only canonical new startup resets it, before old transient bindings can survive and new services bind. No persisted memory layout or raw-pointer cache is added.

The private update boundary stages a Slot copy. Changed pointer, generation, binding epoch or semantic/physical contract, and entry to CONVERTING/VACANT, require checked epoch advancement **before** publication. Exhaustion leaves the live slot unchanged and cannot wrap. Retirement revokes before destruction, and conversion revokes before moving source memory or calling either converter. Reuse follows prior vacancy invalidation. ATTACHED/DETACHED-only moves retain a live binding until normal frame retirement.

Copy ModuleRef keeps its original proof and safely remains on full validation after unrelated invalidation. A long-lived private service Memory refreshes a Cell epoch only after successful fallback. Rc aliases share it; Hylix delegates to the same checked native binding. Unchanged-epoch access writes no cache. A pure query's rare refresh is discarded on the IC, so it can repeatedly validate after unrelated committed revocation until a committed access refreshes it. This limitation was not changed to improve the result.

Binding captures the proof before the directory snapshot/owner physical-contract computation; create captures before bind_owner. Hook effects cannot stamp an older snapshot with a new epoch. Conversion returns its new reference only after callbacks, owner destruction and final ready-state publication. Existing private keys, dynamic borrows, frame loans, conversion poisoning, ownership, Hylix publication and IC rollback fences remain.

The [independent proof review](proof-review.md) found no outstanding must-fix safety issue in this freeze. Its original working copy is `playground/scoped-resolution-20261022/review/review.md`; later source changes require a review delta.

## Verification and limits

The exclusively leased pinned native target passed 20 Store unit tests, 14 Hylix integration tests and 13 compile-fail doctests; [the complete log](native-store.txt) is retained. New cases hold the directory's exclusive borrow through first bound reads/updates, verify unrelated invalidation and shared-service refresh, preserve Rc read/write conflict rejection, reject old cached bindings inside both converter callbacks, and keep the slot intact on epoch exhaustion. Existing detach/reuse, stale identity, namespace, same-size conversion, loan and poisoned-converter tests pass.

Actual wasm64 trapped replacement rollback, exact-artifact KEEP and fresh restored access passed for both artifacts; [lifecycle receipts](lifecycle.json) preserve sampled state. Candidate KEEP follows its measured committed mutations. The control lifecycle used a separately fresh population after the valid control timing run ended at a host snapshot-concurrency error. No cross-SDK KEEP claim is made.

The following remain **UNQUALIFIED** because the candidate was rejected before expanding gates: actual Wasm same-authority reopen after invalidation; actual Store-module dynamic detach/retirement/slot reuse with saved service refs; actual same-frame converter callback invalidation; dedicated Hylix field-cache refresh after unrelated retirement; owner physical_contract callback invalidation; complete Shop/allocator-affinity recovery; complete RRT/RRts Heavy16; broad Minima collection/operation qualification. Minima's collection SlotArena reuse is not claimed as Store-module slot-reuse evidence. Native passing cases do not fill these actual-Wasm gaps.

The workspace formatting check encountered preexisting unrelated rustfmt differences (first in Hylix probe qualification code); no broad formatting was applied. `git diff --check` passes. No further performance or lifecycle gates were run after rejection.

## Preserved failures and rejected alternatives

[Failed attempts](failed-attempts.json) records every harness failure. Attempt 01 stopped before install because a current unrelated README differed from the frozen control receipt. Attempt 02 stopped before install while the new archive verifier used relative archive paths incorrectly. Both are preflight-only, with no business measurements. Verification was corrected to check all exact archived source contents against every canonical source record and all actual output hashes, preserving the selected candidate's live-build freshness checks.

Attempt 03 completed all eight valid 64-call control rows, then a mistaken parallel group of snapshot queries returned HTTP 409. Those complete raw timing traces were retained and reused by exact hash; they were not silently rerun or discarded. Attempt 04 serialized all PocketIC operations, measured the candidate, and completed both lifecycle checks. [Reuse receipt](reused-control.json), separate control/candidate host receipts and both server shutdown receipts make this scope explicit.

Rejected designs include validating once per message (still pays the first directory access), unchecked pointer caching, checking generations in freed memory, resetting an epoch during same-executable reopen, and writing a cache on every normal access. Further placement changes were not layered onto this failed hypothesis. SDK archives, binaries, Wasm, caches, targets and live server state are intentionally outside this bounded publication; their exact local artifact/source identities remain pinned in the receipts.
