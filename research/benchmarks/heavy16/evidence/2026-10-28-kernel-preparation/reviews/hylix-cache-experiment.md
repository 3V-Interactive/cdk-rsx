# Hylix bounded descriptor-cache experiments

2026-10-27. Author: Hylix implementation lane. Changes are isolated in `worktrees/hylix`, based on `73fed5d`; the primary SDK and the frozen matched candidate were not edited. No Cargo, rustc, compiler build, server or native/runtime test was run by this lane. The pinned rustfmt executable was invoked directly without sourcing env.sh (which would execute rustc).

## Motivation and evidence boundary

Root reports the first integrated allocator candidate's complete RRts run used 500,999,899,017 instructions, about 35.57% above control, with 53.4-second latency versus 39 seconds. This is a rejected performance result for that candidate, not evidence for either experiment below.

Root's separate bounded external instruction diagnostic attributes substantial exclusive prepaid block cost to WorkingSet load/read/write/dirty bookkeeping and Arena slab/admission/read_with/allocation. Its lower turn budget makes it a diagnostic rather than the matched qualification run. Exact source/artifact and trace origins remain root-owned. The implementation changes below target the corresponding read/decode and repeated descriptor write work; their actual gain remains unmeasured here.

## Commit A: read-through cache and admission simplification

`c1c8a2939145abe81ae440dd9927ba429c6a5a2f` — `Reduce Hylix descriptor admission and decoding overhead`.

Arena SHA-256: `681cbb66ade6279f335b95c49b53444aa5aa7e777f98ec329267352f783fc974`.

- Sixteen directly mapped decoded descriptor entries replace the one-entry cache. The key is the protected descriptor address; each key has exactly one possible slot, and a colliding key must match exactly before it can supply authority. No heap map or dynamic index is added.
- The transient decoded class is u8. The explicit stable descriptor remains 64 bytes with the same encoder. Compile-time assertions require decoded Slab size 64 bytes and the sixteen-entry array at most 1,280 bytes on supported targets.
- Slot alignment/count/index use masks and shifts for the already proven power-of-two slot span. Existing class, generation, cursor, object-capacity and provider bounds checks remain.
- Header decoding accepts only the admitted class scalar, and the crossing read_with branch reuses its original descriptor admission rather than calling checked_address to admit it again.
- Descriptor saves remain write-through. All writes replace the keyed decoded entry, and query/unwind discard clears all entries.

A counted unscoped unit case checks all sixteen resident descriptor hits, a true direct-map collision, retirement/reassignment, nested immutable visits and discard/reopen. Root reports the snapshot at this commit passed the working-set-profile native cohort: 77 total including doctests (`logs/hylix-readthrough-native.log`). This lane has not executed that cohort. Root can qualify this commit independently of writeback.

## Commit B: bounded decoded metadata writeback

`56c7c4361b12caac9a46acbb1a96ebf190c1bb89` — `Batch Hylix descriptor mutations in the bounded decoded cache`.

Arena SHA-256: `3e03ad8a526ab0e16fa54c4570af9ce2595bbedc5e769257bf222d07efd63c0b`.

Only `arena.rs` changes in each commit. Commit B is based on A; both remain separate for independent qualification.

The old allocator batched common/bin changes in its decoded anchor, writing only the object header per ordinary allocation/free. The first reuse implementation additionally encoded and wrote a 64-byte descriptor through WorkingSet on every mutation. A larger read-through cache alone does not remove that write/edit/hash/dirty bookkeeping. Commit B batches those descriptor changes in the existing bounded cache, with a u16 dirty mask and no new persistent schema or journal.

The coherence rules are explicit:

1. A writable frame updates the keyed decoded descriptor and marks its slot dirty. Repeated updates to the same key do not encode/copy the descriptor into WorkingSet repeatedly.
2. An immutable miss cannot flush a dirty entry. If it collides with dirty metadata for another key, it reads the requested descriptor through WorkingSet without replacing the pending dirty entry. A read of the dirty key itself always gets its current decoded authority.
3. A mutable save for a colliding key flushes the old dirty descriptor into WorkingSet before replacing it. Future reads of that old key therefore see its current buffered bytes. A failing flush aborts before the replacement can proceed.
4. frame_finish publishes all dirty decoded descriptors, then the anchor, then calls WorkingSet.finish. A successful committed frame retains only clean decoded descriptors. Query/unwind discard clears both the dirty mask and every decoded entry without publication.
5. Unscoped saves persist synchronously and leave their decoded entry clean. A read-only frame rejects a descriptor save before changing the RAM entry or dirty mask. Active provider extraction retains the existing WorkingSet assertion; dropping abandoned cache state never flushes it.

The protected descriptor proof is unchanged: token address and exact key select permanently protected authority; current active incarnation/counter/class/slot admission precedes user payload-header interpretation. Dirty retirement/reassignment is immediately visible through the keyed decoded cache. An eviction publishes it before removing its only cached copy. Counter exhaustion still seals while live and permanently retires the exhausted identity. Metadata islands remain outside payload and coalescing.

Four additional unit cases cover 32 batched mutations followed by immutable/mutable collisions and successful finish/reopen; read-only rejection before RAM metadata change; a partial metadata backing write during finish followed by whole-image host restoration; and discard/drop without publication. The existing counter exhaustion case now exercises active-frame dirty descriptors before successful finish and reopen. Existing mixed-class, fake-header, coalescing, capped, high-address and fault cohorts remain required.

## Status and remaining gates

Commit B is frozen, formatted and passes git diff --check. Source and tests were reported to root for review before any new build. Native execution, matching-candidate install/KEEP/rollback, complete Heavy16 instruction/latency/capacity checks and final selection remain root-owned. No performance improvement is claimed until those results exist.

The cache still has direct-map collisions and permanently protected metadata overhead. No empty-slab reservation policy, cache statistics, public unchecked access, compatibility adapter, migration, persistent index or payload-cache increase was introduced.

## Root checkpoint after A+B

Root reports B's focused cohort passed 81 tests including doctests, full SDK native checks passed 1,008 with ten ignored, and the B source peer review found no blocker. A+B were integrated separately into the primary SDK, with maintained documentation and Store changes, and frozen for the canonical R2 paired qualification. This lane did not edit that primary or R2 source and did not run the checks. No matched performance result for A+B has been claimed here.

## Optional commit C: scalar read admission through a borrowed descriptor

`70c4a548a0020a7e0bffbc253ab70d0b3b7fdd0b` — `Borrow cached Hylix descriptors for scalar read admission`.

Arena SHA-256: `5888d50925c2554e50530a59689177437dd3b7da33782d50f2c1bffef4a947ac`.

This isolated commit is optional and stacked above B. It changes only arena.rs; no primary SDK or frozen R2 file was changed.

A pure shared validate_slab function takes a borrowed descriptor plus the current segment geometry and provider length, retaining every existing active/generation/counter/class/slot/capacity check. Mutators still obtain a full copied Slab and use this same proof. header/read_with instead ask admitted_class for u8: an exact decoded-cache hit validates through a reference to the resident Slab and returns only its class. The existing copied Slab fallback remains for misses, including immutable collisions with dirty slots.

Provider access finishes before borrowing the cache. The cache guard is local to admission and ends before object-header IO, payload visits or application callbacks. This avoids keeping a cache loan across nested visitors and removes the source-level 64-byte cached Slab return/copy on the read-admission hit path. Actual emitted memory.copy/instruction savings remain a codegen/measurement question; the cold fallback has an extra failed cache probe and should be checked with the complete workload.

One focused unit case exercises both a clean read frame and a dirty writable frame with nested payload visitors whose descriptors map to the same slot. It checks that the cache can be mutably borrowed inside each callback, that dirty canonical metadata survives the immutable collision, and that successful finish/reopen preserves the new Block. Existing stale imitation, counter, coalescing, snapshot-failure and full models remain required.

C is formatted, git diff --check passes, and the worktree is clean. No native test, build or performance run was executed by this lane. Root can evaluate C separately after the A+B R2 result; it is not silently part of that frozen qualification.
