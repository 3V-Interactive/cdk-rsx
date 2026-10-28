# Hylix empty-slab reuse implementation

Date: 2026-10-27. Owner: `/root/kernel_hylix_reuse`.
SDK worktree: `/srv/shared/code/newstack/playground/kernel-prep-20261027/worktrees/hylix`.
Branch: `kernel-prep/hylix-20261027`; starting commit: `6b78ed3680314abff2bc7556d9c84885b22376a8`.
Implementation/testing status below distinguishes authored tests from execution. Root is the sole build, cache and IC-run owner; this agent has run no Cargo, rustc, compiler, server or runtime commands.

## Problem and intended behavior

The old allocator attached all freed blocks permanently to their original size class. Capacity could therefore approach the sum of historical class peaks. The confirmed bounded example was a provider capped at `3 * 65536`: allocate and free 60,000 bytes, then allocate 120,000 bytes. The second allocation failed although a fresh provider could satisfy it. The new allocator returns completely empty slabs to reusable extents, merges adjacent free extents, splits them for another class, and rewinds an empty logical tail. Live allocation bytes never move except through explicit resize. Shrinking retains the original allocation class and identity; capacity returns to other classes only when its slab becomes completely empty.

Small allocation geometry remains unchanged: a slab is `max(power_of_two(len + 16), segment_bytes)`, with all `slab_bytes / slot_bytes` slots available. The 16-byte Block and 16-byte allocation header remain unchanged in width. There is no 64-KiB minimum per small class and no reserved class-sized slot taken from small slabs.

## Selected representation

The new `RSXBUF02` anchor has a logical frontier, physical-chain tail, protected-descriptor cursor/limit/free pool, free-bin bitmap, partial-slab heads and free-extent heads. Opening reads its bounded anchor and optional root; it does not scan or reconstruct a heap.

A protected descriptor is 64 bytes: extent base/span; physical predecessor/successor; shared partial-list/free-bin predecessor/successor; first/current allocation counters; class, live count, unused-slot cursor and slab-local free-slot head. Slot counters are u16, including 2,048 slots in a 64-KiB segment with 32-byte slots. All supported segment sizes, 512 through 65,536, remain supported.

Descriptor batches occupy permanently protected segment-sized metadata islands. They never become application payload. Islands separate physical chains, so neighbor coalescing cannot absorb metadata. Inactive descriptors are pooled and reused without resetting their counters. Split extents and new slab peaks consume descriptors, while merged or retired ordinary extents return their descriptors to the pool.

Size bins are indexed by floor(log2 free extent bytes); requested slabs are powers of two. A masked first nonempty bin therefore always contains a fitting extent, without a per-operation scan. Physical-order links identify both neighbors directly. Empty release merges at most two neighbors; allocation splits at most once. Partial lists and local free-slot chains avoid unlinking every freed object when a slab becomes empty.

## Stale identity proof

A copied legitimate Block must not trust an in-band slab header: after coalescing, that address may be ordinary user payload, and a valid new payload could reproduce all old bytes. The implementation instead packs a protected descriptor address into the high forty bits of Block.generation, in 16-byte address units. The low 24 bits are a nonwrapping counter belonging to that descriptor.

Every normal access first resolves the protected descriptor and checks that it is active, admits the counter under its current incarnation floor, owns the current extent/class and contains the exact slot address. It then checks the object header's exact generation/LIVE/class/length. The fused read_with path follows the same protected admission. len/read/write/resize/deallocate/copy/Plain access all use this authority. Exact old object-header bytes inside a new large payload cannot resurrect a retired or reassigned descriptor.

When a counter reaches `2^24 - 1`, the partial slab is sealed against further allocations, while all existing live blocks remain valid. An empty exhausted descriptor remains usable as free-extent authority until allocation replaces it with a fresh descriptor identity; the exhausted identity is then inactive forever and never enters the descriptor pool. This retains 16-byte Blocks without a per-object global index or a larger carrier throughout Collections.

The address encoding permits protected descriptor starts through `(2^40 - 1) * 16`, approximately 16 TiB. Descriptor starts are additionally aligned to 64 bytes. The limit is checked before a new metadata island is published; payload addresses remain full u64 offsets. Tokens no longer have a globally monotonic temporal order: consumers must compare complete identities, not sort generation values as a clock. Existing public consumers were read-only reviewed by the Store agent and compare/encode full opaque Blocks.

## Cache, mutation and rollback

All descriptor and object writes pass through the same coherent WorkingSet. Stable bytes are the committed authority. A one-entry decoded-descriptor cache amortizes repeated access to one slab, with no per-object allocation or global map. Each descriptor write replaces that cache with the newly coherent descriptor. Query/unwind discard clears it along with decoded allocator state and segment backing; provider extraction drops it.

The decoded anchor publishes changed common fields and changed bin heads at frame completion, preserving bounded batched publication. Writable frame finalization still flushes stable bytes, and queries discard without flushing. Free-list/neighbor/pool operations after mutation use aborting read/error handling. Failed backing writes abort even when the failing write itself partially modified bytes. There is no local journal, savepoint or continuing a partially mutated native arena. Native failure tests restore a separately cloned full snapshot; the IC supplies production whole-message rollback.

## Costs and limitations to measure

A cold allocation access now reads a protected metadata segment in addition to its object/payload segment. Repeated accesses to the cached descriptor avoid this lookup. Descriptor writes can touch a second segment distinct from the object's payload. The default 4-KiB descriptor island holds 64 descriptors, or about 1.56% metadata per minimum-size payload slab at an otherwise fully occupied high-water. A 512-byte geometry holds eight descriptors per metadata segment, making the minimum-slab overhead larger. Ordinary object headers, slot counts, size-class rounding and small payload segment locality remain the same.

Metadata islands are permanent. Their placement follows descriptor high-water and can separate reusable runs; the allocator does not promise that any sufficient total count of free bytes will satisfy one contiguous request. Like the provider itself, physical stable high-water never shrinks. Logical-tail rewind and free extent reuse reduce future growth but are not compaction or physical-page return to Minima. Sealed descriptor identities retain a 64-byte descriptor after approximately 16.7 million allocations on that one identity; live allocations are never evicted to reclaim this space.

Actual instruction counts, charged pages, latency and RRts behavior require root's exact matched IC runs. No microbenchmark or source argument establishes a performance win here. The implementation should be selected only after those results, including capacity and small-record costs, are reported.

## Authored verification

`tests/slab_reuse.rs` contains:

- The exact 3-page 60,000-free-120,000 case, both fresh and with a pinned small prefix, including reopen.
- Repeated historical class peaks under a finite cap.
- Both-neighbor coalescing followed by exact split/reuse while preserving live prefix/suffix bytes.
- Old headers from interior slots in two former slabs imitated inside one coalesced large payload; old read/write/len/resize/deallocate/copy/read_with calls reject without changing live bytes.
- Descriptor-island churn beyond one 64-descriptor batch and repeated cross-class reuse without increasing physical capacity.
- Complete tiny-slot geometry for 512, 1024, 4096 and 65536-byte segments.
- Sparse native addresses near 499 GiB, high-offset read/write/reuse/reopen, finite 500-GiB cap refusal and host snapshot restoration without a huge native allocation.
- Every IO fault across a both-neighbor release, including partial failing metadata writes; any mutation before failure must panic and the native host restores its complete snapshot.
- A deterministic mixed-class allocation/free/resize model with prefix verification, stale handles, query discard and repeated reopen.

Private arena tests cover counter-max sealing with live owners, replacement of an exhausted free-extent descriptor, old-header imitation against the permanently retired identity, and decoded descriptor cache discard/reassignment/reopen.

Existing exact byte-access tests were adapted to separate protected metadata admission from their exact payload-segment fill assertion. The Plain cold-read assertion records both metadata and payload reads. The persisted reuse test checks that all actual free slots are reused with different complete generations; it does not preserve the superseded global free-block LIFO ordering across slabs. The old raw-global-counter fixture was replaced with oversized-request rejection without any byte changes; the new private counter test checks the actual packed-counter boundary.

Commands ready for root under the repository's pinned environment/cache discipline:

```
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-engine-hylix --offline --locked
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-engine-hylix --features working-set-profile --offline --locked
```

Compilation, execution, formatting, dependent Store/Collections checks and actual matching-target install/KEEP/trap rollback remain root-owned at this draft checkpoint. Read-only IC reviewer has reviewed the protected descriptor/physical chain design and draft source without finding a blocker; final diff and runtime gates remain necessary.

## Root-owned native checkpoint

Read the completed `logs/hylix-native.log`: 71 native tests plus four compile-fail doctests passed (75 total); no failures. This includes all nine new focused tests and both new private allocator tests. Earlier root logs preserve the old exact cold-read assertions that failed; root updated them to include protected metadata admission while preserving the warm no-read assertions.

Checkpoint source/log SHA-256 values (not a final IC artifact receipt):

- `ver1/crates/cdk-rsx-engine-hylix/src/arena.rs`: `07cb71b30240dec2c022834b85b4efff5d2050ce38f95238a540a6491c2a3624`.
- `ver1/crates/cdk-rsx-engine-hylix/src/lib.rs`: `a942de8526224d06e648cf29bead3b2bf4b011ac45e07e0b5cc95246cf8efc35`.
- `/srv/shared/code/newstack/playground/kernel-prep-20261027/logs/hylix-native.log`: `7ad3f49ecda3df8d13d55032ec93e5f42b39c25e725a20f66b9621aa762f7c1c`.

The working-set-profile and dependent native cohorts, followed by actual candidate install/KEEP/rollback and performance measurements, are still root-owned pending gates at this checkpoint. The implementation agent only read root evidence; it did not execute these tests.

## Committed isolated candidate

Commit: `73fed5d` (`Reuse empty Hylix slabs across allocation classes`). Six engine-owned files changed; no Store, Minima, PocketIC, harness, migrations or compatibility code was edited by this lane. Root supplied formatting and truthful exact cold-read fixture corrections before the commit.

Read the completed root-owned `logs/hylix-native-profile.log`: 72 native tests plus four compile-fail doctests passed (76 total), including all new reuse/generation/failure/model cases. The default cohort was 71 plus four (75 total). `git diff --check` passed before commit. No builds or runtime tests were executed by the implementation agent.

Profile log SHA-256: `5d1d1d4e4df81d77bdfb6abc89181e4d5c65bc4b881bc3bec55f6e4027548e8f`.

IC and consumer source reviews reported no correctness blocker. Root remains responsible for integrated dependent cohorts, maintained kernel/engine documentation, matched candidate canister install/KEEP/trap rollback, and actual workload performance/capacity qualification. The isolated branch is frozen and ready for integration; the implementation is not itself a claim that those remaining gates passed.
