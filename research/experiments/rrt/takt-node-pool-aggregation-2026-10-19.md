# Node ownership aggregation: source decision, 19 October 2026

**Recommend a nodes-only NativeMap geometry/counting kernel before changing the
engine.** Sharing the existing private-slot pool across executions could remove
many resource/control allocations and improve sparse packing. It also replaces
small indexes with one larger tree, changes owning-edge locality, and removes a
useful disposal boundary. Neither a runtime win nor a complete engine design is
established. Global result storage and a new shared-slab/forest collection are
larger alternatives, not part of the first experiment.

This is a source audit, with deterministic geometry arithmetic only: no runtime
change, build, new timing, IC run or allocator trace. Source is qualified
`d117e8519c62a00faffe3370cae05663273db7d8`, identical to selected main `8b239b71`
in production code. Eleven of twelve pinned source files are byte-identical;
`storage.rs` differs only in native test coverage. Exact hashes are in
[`takt-node-pool-aggregation-2026-10-19.json`](takt-node-pool-aggregation-2026-10-19.json).
It includes result pooling and cache306, without the unselected fence, discard,
TinyVec, projection, compact-slot or e210 changes. The
[qualified result-pool packet](qualification/takt-join-results-full-ic-2026-10-19/README.md)
is the current behavior/performance evidence; it is not evidence for this proposal.

## Actual allocation geometry

Store private slots are owned by one resource. A slab is 4,096 bytes, with a
64-byte allocation header and 64-byte slab header; usable slot space is 3,968
bytes. Stride rounds to eight bytes with a 64-byte minimum, rather than rounding
each value to a power of two. Each used resource/stride class adds a 64-byte
control payload in a 256-byte ordinary allocation. Excess empty slabs are freed;
one empty slab remains warm while its resource lives.

The existing [compiled head sizes](compact-value-feasibility-2026-10-19.md)
and allocator formulas give:

| Stored value | Slot / stride | Slots per slab | Unused payload at full occupancy |
| --- | ---: | ---: | ---: |
| Node | 1,632 B | 2 | 704 B |
| Execution | 968 B | 4 | 96 B |
| Outcome | 392 B | 10 | 48 B |

An empty NativeMap creates one resource and a 144-byte index directory in a
256-byte allocation. Its compact B-tree has degree eight and fifteen entries
per node. The value index is `Map<K,u64>`; it does not put the 1,632-byte head in
each B-tree entry. With `u32` keys its leaf/branch strides are 184/248 bytes. A
proposed `#[repr(C)] { execution: u64, node: u32 }` key is 16 bytes, giving
364/428-byte strides. Thus the first index leaf allocation rises **256→512 B**;
larger global indexes also have more levels than a one-leaf execution tree.

One populated execution map with one or two Nodes currently needs at least
256 directory + 256 first leaf + 256 class control + 4,096 slab = **4,864 B**.
This excludes its 240-byte persisted resource descriptor, amortized descriptor
page allocation, owning-edge metadata, and the Execution's attachment to it.
Descriptor bytes are not a separately allocated 240-byte block.

For 128 executions, dense initial Node-slot packing alone predicts:

| Live Nodes per execution | Separate slabs / bytes | Shared slabs / bytes |
| --- | ---: | ---: |
| 1 | 128 / 524,288 | 64 / 262,144 |
| 2 | 128 / 524,288 | 128 / 524,288 |
| 13 | 896 / 3,670,016 | 832 / 3,407,872 |

These are lower-bound packing calculations, not measured backing or allocation
traffic. Allocation order and lifetime fragmentation matter: a long-lived parent
paired with a short-lived child can leave one live value in each slab even in a
global pool. A global map also retains its B-tree segment high-water capacity
and one warm value slab until its engine detaches. Segment reuse bounds growth
by peak simultaneous occupancy, rather than monotonically increasing Node IDs,
but that claim needs a long-loop/churn check. Fewer bytes do not establish fewer
IC tracking-region charges.

## Nodes-only semantics and the count tradeoff

Node identities already consist of logical execution/node keys. Physical handler
futures hold owned input/context; their independent CallIdentity ledger remains
after completion, TTL and forget. NodeMap handles/private addresses do not escape
the ordinary Takt API. Therefore a typed engine-owned
`NativeMap<NodeKey,Node<D,E>>` can reuse current NativeMap lowering, current-index
resolution, reference visitors and bounded reclamation. No new arena, value
identity, lifetime counter or application raw-offset API is needed.

All reads and writes must add the execution key; inspector, recovery and
migration ranges must use an inclusive execution prefix, including the largest
execution ID without upper-bound overflow. Existing namespace, definition,
visit, status and producer checks remain. Running and DefinitionChanged both
retain every Node and unresolved address. Child/result publication and removal
order must remain unchanged. No borrow may cross lowerer reentry, growth or await.

The main unresolved ordinary-path cost is `max_nodes`. It is currently an O(1)
per-execution `len()` read at a fork, before branch effects. Settings enforce
`1 <= max_nodes <= 128`; historical allocated `next_node` is not a live count.
Two honest alternatives must be compared:

1. Count the selected execution prefix **only at forks**, using existing
   `keys(low,high,max_nodes+1).len()`. It materializes at most 129 small keys and
   no Node/Data value. Keep the original saturating count-plus-branches admission
   comparison and all payload checks before creating children. A count-only tree
   traversal might later avoid this temporary Vec; it is not currently a
   NativeMap API and is not assumed free in the first measurement.
2. Maintain `live_nodes` in Execution. Selected NativeMap has no narrow field
   update API; generated module Bindings cannot edit an individual Execution
   entry. This currently adds a whole 968-byte Execution replacement on each
   child completion, where `save_progress` deliberately skips it. Even if the
   scalar fits existing layout padding, publication and owning-reference work
   are real costs. A future qualified field API could change this comparison,
   but the unselected projection implementation cannot be silently assumed.

Normal structured completion removes every Node before terminal retention, and
forget rejects Running/DefinitionChanged. The
[terminal ownership audit](takt-terminal-node-ownership-2026-10-19.md) found no
supported nonempty terminal producer. This permits terminal operations to avoid
a Node scan in valid states. It does **not** justify leaking a prefix if malformed
terminal state is encountered: the current independent owner disposes it when
forgotten. An engine prototype must explicitly preserve bounded disposal or
document/review the invariant-failure handling before dropping that boundary.
Root detachment must still use normal budgeted resource cleanup.

Migration preflights all live prefixes/topology/bounds before allocating its
destination, preserves sorted outcomes and namespace, and still rejects physical
calls, unresolved addresses and nonempty terminal sources. A new target would
construct one fresh global map, then publish its converted entries. The saved
private contract changes; no old-layout KEEP reader or migration adapter is
proposed. Same-candidate changed-binary KEEP and typed workflow conversion remain
required if the experiment is selected.

The global resource would aggregate the exact owning-edge multiplicities from
all slots. It does not remove Data/Error references or their full large-value
fallback. Collapsing arbitrary public owners can introduce artificial cycles;
the Takt-specific proof must establish that private NodeMap identities cannot
escape, including through authored Native lowering and opaque module references.
Existing public Engine/root cycles must remain rejected rather than being hidden
by aggregation. No per-command finalization or trap boundary may move.

## Why not global results or shared SDK slabs first

A join's current result-map identity provides independent detachment when its
parent advances, catches a failure or completes. Global results require explicit
deletion of each branch outcome. Reusing `(execution,parent,branch)` across parent
visits is safe only if old cleanup is complete before the next visit; deferred
cleanup needs a visit/unique-join key and an exact bounded cursor. A 24-byte
visit-bearing key increases leaf/branch strides again to 484/548 bytes. Long
loops, sorted first-error selection, payload aliases and publication/liveness
order make this a larger experiment. Keep per-join result ownership initially.

Generic shared Store size-class slabs would preserve each existing per-execution
map/count/index but save only slab/class-control duplication, leaving descriptors,
directories and resource-edge work. Current allocation headers and pool controls
have one owner; the owner's ordinary allocation list is also its retirement
list. Sharing requires authenticated slot owner/serial links, bounded per-owner
retirement, slab lifetime while other owners remain, and safe immediate slot and
resource-serial reuse. Stale private addresses must never gain authority. Any
new per-slot metadata must preserve the previous maximum supported slot or use a
fallback. This is a substantial Store format/safety change, not merely changing
the pool cache key.

A **forest-like collection** is a distinct longer-term option: one typed owning
resource and shared value slabs, with compact `u32` per-execution B-trees and
per-tree counts. It avoids 16-byte Node keys and could retain O(1) fork admission.
It still needs a safe private tree/control identity, reuse and tree retirement
rules, a way to find/admit the right tree, and the larger aggregate owning graph.
Keeping one owner does not itself provide independent per-execution disposal.
Do not implement this collection before comparing the simpler existing-map kernel.

## Smallest useful mechanism screen

Use exact selected8b SDK/cache sources and the existing NativeMap, with real
1,632-byte heads and separate reference-free/owning/aliased payload cases.
Compare local `u32` maps against a global 16-byte-key map for 1/64/128 executions
with 1/2/13 live Nodes. Include dense population **and** interleaved parent/child
birth, waiting and removal; run multiple graph rounds to expose fragmentation
and high-water retention. Measure create, read/update, removal, bounded cleanup,
live resources, allocated bytes/blocks, private slots and pool reserve separately.

Add the fork-only bounded prefix count and the maintained-count/full-Execution
publication alternatives to the same matched logical workload. Preserve actual
write-scope boundaries and finalization; do not hide count maintenance outside
the timed work. Check exact outputs, immediate owning multiplicities, last
detach/reattach, serial reuse, terminal retention, root detach and budget-one
complete cleanup. At this source checkpoint no prototype or heavy build has run.

The [fresh selected-runtime diagnostic](selected-coarse-profile-2026-10-19.md)
supports investigating NativeMap/index/ownership work, not a savings percentage:
its read/write spans contain private-value operations and nested index sessions;
14.8768% probe overhead changes 18 rounds to 20. The rejected
[counted-ownership IC screen](../../ver1/research/experiments/counted-ownership/ic-short/README.md)
also shows why large native mechanism savings and high ownership shares are not
sufficient selection evidence. Require useful ordinary workflow gains before
another canonical IC build.
