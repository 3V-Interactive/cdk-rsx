# Native ownership degree and first-edge allocation bounds

The single inline ranked-target idea has a useful but workload-dependent
population. It is not, by itself, a solution for hot owning-payload replacement.
No storage layout was changed or implemented in this investigation.

## Source and method

The isolated base is combined `38a2a499c6578acd79050c6714b8d139e0d292da`:
bounded ValueSlots, the Takt parity repairs and ranked-target reverse-index
removal. The [probe](experiments/owning-degree-probe) is a native-only diagnostic
patch plus three standalone executables. Production SDK files were restored
after recording the patch; the research commits contain no active SDK changes.

Both `CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true` and
`CARGO_BUILD_FINGERPRINT=content` were verified, with one exclusive target in
`worktrees/takt-owning-degree/rrt/tmp/target-owning-degree`. No local-package target
was shared between worktrees. The pinned compiler, patch, source and binary
hashes are in the [receipt](qualification/owning-degree-2026-10-19/receipt.json).

Hooks record successful resource descriptor publication, exact target/count
changes, physical allocation identities and incarnations, graph leaf/branch
allocation, freeing and payload writes. They change no persisted bytes,
validation decisions or ownership operations. Their elapsed time is not a
performance result. The analyzer checks every committed checkpoint against
ACTIVE/RETIRED resource counters, descriptor distinct-target counts and the exact
`2*n-1` live trie blocks for positive degree n. Shared-metadata allocations have
nil resource identities and are counted separately by event ordinal.

The sequential cases reuse the earlier cost fixture at 16 workflows with eight
transitions, in control and local modes. The external case has a 304-byte slot
including 96 owned bytes; fallback has a 1 KiB slot. A four-branch case completes
four workflows with three rounds and ordered joins. The Reactor case uses two
real native peers and eight durable Takt requests, external immutable inputs and
request bytes, exact addresses and typed results. Every workflow snapshot and
cleanup assertion passes. Both peers reclaim to their initial 26 resources; the
single-actor cases return to 31. A copied unused `reopen` helper emits one build
warning; no semantic test was skipped.

## Distinct targets and aliases

These are lifetime peak degrees for resources created **after initialization**.
Existing root/module/index sources remain included in the allocation table
below. Control/local sequential traces have identical structural counts; each
row describes either mode separately, not their sum.

|Workload|Work-created sources|Peak 0|Peak 1|Peak 2+|Committed singleton but transient 2+|
|---|---:|---:|---:|---:|---:|
|Tiny sequential|48|16|32|0|0|
|External 304 B sequential|208|160|16|32|16|
|Fallback 1 KiB sequential|208|160|16|32|16|
|Four-way parallel|260|140|96|24|0|
|Eight Reactor roundtrips|72|40|16|16|0|

For each external/fallback sequential case, all 16 reused Node Cells have one
target at committed boundaries but reach two between retaining the new payload
and releasing the old one. These 16 Node Cells alone allocate 144 leaves and 128
branches: 69,632 cumulative extent bytes **per case**, not across both cases.
Their current native `ReferenceChanges::apply` attaches all positive deltas
before applying negative deltas. A source histogram only at message boundaries
would miss the promotion trigger.

The parallel case contains 48 child Node Cells and 48 StoredOutcome Cells that
remain singly linked for their entire observed lifetime. Reused parent Nodes,
execution maps, node maps and result maps have multiple distinct targets.

In the Reactor case, eight Node Cells hold two aliases of the same original
external input, so maximum multiplicity is two. That is one distinct target,
alongside their separate request/result targets. The trace observes those aliases
through retirement and removes them during bounded reclaim. Repeated aliases
must not be mistaken for separate trie leaves; their exact count still governs
liveness. All conservative single-target candidates in these fixtures have
ranked targets. This does not characterize arbitrary unrestricted plugin graphs.

## Allocation traffic and conservative bound

Every current graph leaf requests 64 payload bytes, a branch 48, and each occupies
a 256-byte allocator extent including its 64-byte header. The table counts
cumulative **allocation traffic**, including setup; it is not final live bytes
or a whole backing reservation. The eligible column includes only observed
sources whose complete trace never exceeds one distinct target, always ranked.
It is therefore a
conservative eligible population for one-way promotion, not a full policy
simulation or an instruction-savings estimate.

|Workload|All allocation extents B|Graph leaves/branches|Graph extent B|Always-single-ranked extent B|Share of graph extent|
|---|---:|---:|---:|---:|---:|
|Tiny sequential|153,600|78/39|29,952|8,704|29.1%|
|External 304 B sequential|297,472|254/199|115,968|4,608|4.0%|
|Fallback 1 KiB sequential|583,680|254/199|115,968|4,608|4.0%|
|Four-way parallel|367,872|294/167|118,016|25,088|21.3%|
|Eight Reactor roundtrips|223,232|138/91|58,624|5,120|8.7%|

Setup contributes 13,824 graph bytes to each single-actor case and 22,528 to the
two-peer case. Removing setup from the tiny case gives 8,192 eligible work bytes
out of 16,128 operational graph bytes: 50.8%. The external case instead remains
4,096 eligible bytes out of 102,144 operational graph bytes: 4.0%. These different
figures demonstrate why a source count or one favorable workload is insufficient.
Some root sources survive the trace and could acquire more targets in future;
all bounds describe this finite observed workload.

Graph payload publication is counted separately from allocated extents: 8,640
bytes tiny, 28,448 external/fallback, 33,696 parallel and 16,880 Reactor. Those byte
counts exclude allocator zeroing, headers, descriptor/counter writes, reads,
reclamation work and compiled-wrapper costs. They must not be called total
graph traffic. Full checkpoint and per-type details are in the compressed
[summary](qualification/owning-degree-2026-10-19/summary.json.gz), and raw events
are replayable with the committed analyzer.

## Interpretation and safety boundary

An inline first edge should help immutable request/result and short-lived child
records, as well as scalar execution heads and singleton node maps. In the
owning sequential loop, plain one-way promotion misses the hot Node replacement
path after its first transient second target. A typed batch that knows it removes
all of A and adds only ranked B could avoid that promotion, but that is a
separate atomic replacement design. Independent public `retain`/`release` calls
must preserve their existing intermediate ownership semantics.

The [source proposal](graph-allocation-2026-10-18.md) still needs an explicit
descriptor mode and deliberate format bump; exact slot/serial/rank checks,
checked multiplicity and inbound arithmetic; cache/revision invalidation; and
complete promotion, removal, disposal and budget-one reclaim cases. Unrestricted
targets still require real reverse-link identities. Native tests must exercise
detach/reattach, shared aliases, stale reuse, rank boundaries and failure paths;
actual IC rollback and fresh-format KEEP remain separate gates. No new pointer
or sentinel shortcut is justified by these traces.

These cases are source-derived library workloads, not the complete Fourcans or
Chat graph. They exclude rich retained tracing, unresolved timeouts, errors,
upgrades and actual IC scheduling/wire wrappers. A selected layout must be tested
against those behaviors and unchanged SDK/application workloads before a speed
claim. Removing unnecessary head resources and reducing fixed ValueSlot footprint
are independent representation hypotheses; this report does not select them.
