# Automatic allocation groups

Collections allocate logical resources, not IC memory-manager slot numbers. Directly addressed descriptor pages grow as resources are allocated; there is no fixed 65,536-resource table. Allocation groups are ordinary small allocations owned by those resources: there is no separate 255-group table. Neither a resource nor a group reserves a fixed fraction of memory.

A pluggable collection can separate its search index from its payload storage:

```rust,ignore
let resource = tx.create(MY_COLLECTION_KIND, MY_SCHEMA)?;
let index = tx.new_group(resource, AllocationRole::Index)?;
let payload = tx.new_group(resource, AllocationRole::Payload)?;

let keys = tx.alloc_in(resource, index, key_page_bytes)?;
let values = tx.alloc_in(resource, payload, value_page_bytes)?;
```

The role is descriptive. Every group owns separate free fragments, even when two groups share a role. Collection code chooses its byte layout, node size, split policy and which fields to fetch. `read_block(resource, block, offset, out)` reads a checked subrange, so a B+ tree can probe key metadata without copying unrelated values; an R-tree can instead pack bounding rectangles and child addresses. The kernel does not impose a map layout.

## Placement policy

A group control occupies one 256-byte allocator block. The first allocation obtains a 1 KiB extent unless the allocation itself requires more. Subsequent refills use 1 KiB until the group's assigned capacity reaches 4 KiB, then 4 KiB until 32 KiB, 16 KiB until 128 KiB, and 64 KiB thereafter. An individual larger allocation obtains an appropriately larger buddy extent. The maximum individual payload is one MiB minus its 96-byte allocation header; larger objects use chunks.

These extents come from the existing shared buddy allocator. They are not IC stable-memory slots and apply independently within the retained and stable arenas. A group always
uses its owning resource's persisted storage; role selection does not move it
between arenas. Small groups can share physical pages; growing groups obtain exclusive contiguous fragments. Alternating insertions into several collections therefore fill each collection's existing fragments before drawing more from the common pool. Allocations through `alloc` continue to use the ungrouped pool.

`allocation_capacity(minimum)` returns the largest payload fitting the selected buddy class, including the kernel header in its calculation. Collections can reserve that capacity without accidentally crossing a power-of-two boundary merely because of allocator metadata.

The policy improves the opportunity for locality; it does not guarantee one physical page per group, perfect key ordering in memory, or fewer page faults for every workload. Map splits still place related nodes in allocation order rather than continuously reordering a whole tree. A query also reads resource and allocator metadata, and IC mapping/page costs differ from requested byte counts. Comparing an A-only scan with mixed A/B/C queries can produce different results.

## Identities and ownership

The kernel mints each group automatically. Its opaque runtime token contains the owning `ResourceId` and a checked allocation incarnation. Resource identity includes the kernel's persisted namespace. Passing a group from a different resource or kernel to `alloc_in` or `trim_group` fails; recycled or aborted group controls cannot silently become a later group.

A collection's durable layout can store a group in two local words using `to_words()`. Reconstruct it with `AllocationGroup::from_words(resource, words)`, supplying the collection's resource from the same validated persisted record. This is explicitly scoped reconstruction, not validation of an arbitrary cross-kernel token. Those words alone are not a globally qualified identity; ordinary runtime tokens retain their resource qualification. Validation occurs before allocator metadata is accessed. A group control is allocator metadata, and public block writes or assigning it as a collection root are rejected.

Native kernel namespaces are generated with system entropy and persisted. The IC hybrid backings validate one configured namespace domain and both anchors when reopening. Importing the same image as two independently usable stores requires an explicit namespace/rekey policy; copying an image does not magically create fresh identities.

## Reuse and bounded cleanup

A freed allocation returns to its group and coalesces only with free buddies belonging to that same group. Fully free fragments of at least 64 KiB are returned to the shared pool during normal deallocation, with at most one such return per operation. When the group's last live allocation is freed, one free fragment is returned immediately. Smaller remaining fragments are retained for future locality until trimmed or reclaimed.

`trim_group(resource, group, budget)` returns at most `budget` free fragments to the common pool without moving live blocks. A group's free fragments may span many extents; there is no claim that every idle group immediately releases all capacity. Trimming is an explicit bounded maintenance operation.

Resource retirement reclaims member allocations before their earlier-created group controls. Each reclamation work unit releases one free fragment or removes an empty control; all free fragments are returned before the control is freed. Group metadata, free lists, counters and membership updates share the normal write scope. Mutation failures trap and IC rollback restores the execution; native tests provide their own host snapshot.

`Stats::allocation_groups` counts controls. `Stats::group_reserved_bytes` counts all extents currently assigned to groups, including live blocks and free fragments. It overlaps `allocated_bytes`, so the two byte counts must not be added. Descriptor pages remain available for reuse after resources are reclaimed.

## Validation

The placement regressions cover more than 255 simultaneous groups, kernel/resource mismatch, stale and aborted handles, control-metadata protection, reopen, rollback, bounded trimming and resource cleanup. Mixed global/group churn interleaves 1,500 operations with payload verification across reopen.

A deterministic allocation-layout test alternates 512 allocations into each of three resources. For an individual resource, grouping reduces distinct 4 KiB address regions from 384 to 130–131 and 64 KiB regions from 25 to 19 in that test. These are allocation-layout counts, not measured page faults or IC execution timings. The map locality benchmark separately includes complete metadata reads and index/payload ranges.
