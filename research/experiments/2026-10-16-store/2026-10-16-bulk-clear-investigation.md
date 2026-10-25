# Bulk clearing without repeated tree deletion

Status: read-only investigation of the frozen collection API benchmark source, 2026-10-16 21:11 UTC; evidence links reconciled after publication of the full suite. No production, test or benchmark source was changed, and no builds were run for this investigation. The proposed changes below are not implemented or measured. [Independent review](2026-10-16-collection-api-benchmark-review.md) of the final benchmark publication passed.

The current Map clear is expensive because it performs ordinary B+ tree deletion once per entry. It preserves correct ownership and alias behavior, but repeatedly repairs and rewrites a tree that the caller is discarding. The immediate improvement should remove that unnecessary work. It does not require a journal, a garbage collector, or an extra indirection on every lookup.

## What the current measurement establishes

These are the three completed, verified trials for `map/clear_all_bounded1024` in the [final merged results](../../archive/benchmarks/results/2026-10-16-205256-parallel/merged/api.json). All three trials have identical counters for each row. They were investigated while the full suite was running and remain unchanged in the [published complete report](../../archive/benchmarks/reports/bench-2026-10-16-205256.md). This table covers only clear, not the other operations in that report.

| Placement | Starting entries | Messages | Body instructions | Inner instructions | Body instructions / removed entry |
|---|---:|---:|---:|---:|---:|
| Retained | 100 | 1 | 10,372,043 | 10,274,623 | 103,720.43 |
| Stable | 100 | 1 | 10,753,249 | 10,655,281 | 107,532.49 |
| Retained | 10,000 | 10 | 1,928,476,046 | 1,927,501,846 | 192,847.60 |
| Stable | 10,000 | 10 | 1,970,810,228 | 1,969,829,511 | 197,081.02 |
| Retained | 100,000 | 98 | 25,076,030,377 | 25,066,447,499 | 250,760.30 |
| Stable | 100,000 | 98 | 25,663,089,844 | 25,653,477,911 | 256,630.90 |

The [case generator](../../../bench/runner/src/api_cases/map.rs#L740) removes at most 1,024 entries per call; the final 100,000-entry call removes 672. The [service](../../../bench/common/map_api.rs#L367) times the scoped clear and its small result construction. It does not independently clear the map before the measured operation. Body includes root scope admission/finalization; inner includes module access and the collection operation. Candid and host verification are outside these counters.

At 100,000 stable entries, the body-minus-inner difference is 9,611,933 instructions, **0.0375%** of the total. This does not attribute every remaining instruction to a particular Store function, but it rules out root-scope admission/finalization as the main explanation. Stable is only **2.34%** more expensive than retained for this case. A fix confined to stable memory copies would therefore miss most of the measured cost.

This benchmark uses scalar `u64` keys and values. Its entries contain no durable references. Reference release and descendant disposal cannot explain the scalar result.

The stable case reduces Store `allocated_block_bytes` from 6,890,496 to 20,224 and `allocated_blocks` from 9,176 to 16. These are canister-wide Store counters, including the other benchmark attachments, not exclusively the main Map. `group_reserved_bytes` falls from 6,946,816 to 196,608. The remaining group reserve is available for reuse by the surviving empty map; it is not a measurement of live entry payloads. Committed Wasm and stable capacities remain unchanged, as expected when freed bytes return to Store's allocator rather than shrinking the IC memory.

There is no per-function instruction profile, allocation-traffic measurement or dirty-page profile in these rows. Attribution below is based on the executed source paths; percentages for individual helper functions would require additional instrumentation.

Provenance for the selected stable 100,000-entry trial 1: canonical JSON (`sort_keys=True`, compact separators) SHA-256 `ad9d6b400eb8bda209181e6b4f941923e24488e999a974637eddd89bf4b69cf3`. This identifies the sample object within the final merged `api.json`, not the complete file. The hash was rechecked after merging and matches the original investigation's sample. The [merge provenance](../../archive/benchmarks/results/2026-10-16-205256-parallel/merged/merge-provenance.json) preserves the selected serial/parallel cohort origins. The transient JSONL journal is not a durable citation.

## The work currently repeated for every entry

[`Map::clear`](../../../ver1/crates/cdk-rsx-collections/src/map/bulk.rs#L212) loops over the statically selected minimum-entry deletion. This avoids a preliminary key lookup and does not decode removed values, but each iteration still executes the ordinary deletion machinery:

1. [`remove_entry`](../../../ver1/crates/cdk-rsx-collections/src/map.rs#L723) reads metadata and descends from the root.
2. [`delete`](../../../ver1/crates/cdk-rsx-collections/src/map.rs#L1048) decodes index nodes and removes one leaf entry. Reference-bearing entries release each retaining occurrence; scalar entries skip that work.
3. [`save_with_slab`](../../../ver1/crates/cdk-rsx-collections/src/map.rs#L1335) gathers the surviving leaf's payload and ledger bytes, repacks them, rebuilds the encoded leaf and writes it. Avoiding application value decoding does **not** mean avoiding reads and copies of surviving value bytes.
4. On the return path, deletion reloads each child, checks occupancy, may borrow or merge siblings, and saves the ancestor even when the clear will soon remove the next key through the same path. [`rebalance`](../../../ver1/crates/cdk-rsx-collections/src/map.rs#L1109) can perform additional leaf repacks and block frees.
5. `remove_entry` loads the root again, possibly collapses it, decrements length and calls `set_meta`.
6. Each [`publish_blocks_checked`](../../../ver1/crates/cdk-rsx-store/src/storage.rs#L2364) publication validates its ranges and advances the revision. [`free_member`](../../../ver1/crates/cdk-rsx-store/src/storage.rs#L2171) separately unlinks an allocation, saves its resource descriptor/revision and returns its bytes to the allocator.

The result is roughly ordinary deletion work multiplied by the number of entries, with repeated payload copying and ancestor repair. The bounded-call wrapper controls latency per call but does not make the aggregate algorithm a bulk deletion.

## First fix: separate full-content disposal from prefix editing

The existing `clear(limit)` contract removes at most `limit` smallest entries. If fewer than all entries are removed, a valid searchable map must remain after that call. Keep that meaning if retaining this API; do not replace it silently with whole-map logical emptiness.

Two optimized paths cover the actual requirements:

- **Whole clear:** when `limit >= len`, discard all backing content without preserving or rebalancing the old tree. Keep the public Map identity and its incoming attachments.
- **Bounded prefix drain:** otherwise, remove entries in leaf-sized groups. A fully consumed leaf can be freed without repacking its payload. A partially consumed boundary leaf needs one payload rewrite, with structural repair performed for the affected leaf/subtree boundary rather than once per entry. Fully consumed branches can be discarded as their children disappear. The stored tree has no subtree cardinalities, so a proposed subtree fast path must account for how it determines the entry budget; do not assume that count is already available.

For scalar keys and values, the compile-time contracts `K::REFERENCE_DEPTH == Some(0)` and `V::REFERENCE_DEPTH == Some(0)` prove that no payload references need releasing. A full subtree discard need not decode application keys or values. For reference-bearing entries, a partial prefix must release exactly the removed occurrences; it must not release a target's aggregate count when that target also appears in the surviving suffix. Batched reference debit may help later, but correctness cannot be inferred from key order.

A collection-only whole-clear implementation can walk its own nodes and slabs once and call the existing checked `free` operations. That is a useful minimal experiment and needs no Store format change. It still needs reference accounting, and it duplicates generic ownership information already kept by Store. A small shared Store operation may provide a cleaner implementation and benefit other collections.

**The benchmark distinction matters:** the current 100,000-entry case uses 98 calls. A whole-clear fast path guarded by `limit >= len` would run only for its last 672 entries. The existing 25.7-billion-instruction case needs prefix batching too. A one-call whole clear should be added as a separate benchmark, not substituted under the current bounded case's name.

## Minimal shared-layer candidate: synchronous content reset

A proposed trusted collection-author primitive, provisionally `clear_contents(resource, empty_metadata)`, can finish synchronously inside one Store mutation without changing normal lookup representation:

1. Admit the resource and validate generic identity, kind/schema and the absence of a stale replacement root before destructive work. The statically compiled collection wrapper supplies and validates its own empty-layout semantics; Store does not know concrete collections. Reject the actor-root anchor; ordinary attached collection resources are allowed.
2. Drain its outgoing reference tree by **distinct target**, using the existing aggregate edge counts. [`remove_edge(all=true)`](../../../ver1/crates/cdk-rsx-store/src/storage/graph.rs#L300) already unlinks a source-to-target pair and subtracts its complete multiplicity. This avoids decoding or visiting every entry when many entries refer to the same child.
3. Consume the resource's tracked allocation list, including grouped blocks, private-pool slabs and controls. Reuse the existing checked backing-free and group accounting machinery. Private-slab reclamation already accounts for every live slot from slab metadata without visiting each slot: [`account_pool_backing_free`](../../../ver1/crates/cdk-rsx-store/src/storage/pool.rs#L310).
4. Clear freed pool/group references and publish the collection's empty root/length/auxiliary metadata with a new revision.
5. Preserve resource identity, incoming edges/counts, owner/kind membership, placement, schema, reference rank and disposal policy. Every durable alias continues to address the same now-empty collection.

This primitive resets **one resource**. A composed collection chooses which constituents to clear: for example, NodeStore can clear its backing Map while preserving its namespace anchor and Store-issued monotonic node identities. Configuration and sequence semantics remain the collection wrapper's responsibility. A Cell or Object whose valid state requires an allocated payload may need reconstruction; a no-root empty state is not automatically valid for every resource.

This is **O(backing blocks + distinct outgoing targets + free group fragments)**, with bounded allocator/edge-tree factors. It is not O(1). It does not require a persistent content-generation layer or an extra lookup indirection. IC deterministic time slicing may spread the synchronous call across rounds, but does not reduce its instruction count or eliminate the total execution limit. Actual PocketIC measurement must establish which population sizes fit.

Implementation requirements established by the Store audit:

- Do not call `retire` on the public resource. It rejects nonzero inbound references, removes kind membership and eventually recycles the identity.
- Do not copy the whole retired-resource reclaimer blindly. In particular, **do not request descendant disposal unconditionally**. Ordinary Map removal releases references; the existing target disposal flag determines whether the final release schedules its retirement. Preserve that policy and the ability to reattach a returned handle within the same write scope.
- Do not restore a descriptor snapshot taken before edge/allocation draining: it would resurrect freed heads or stale graph state. Preserve identity fields while updating from current state.
- Reset the resource's `private_pools` cache as well as persistent pool heads. Existing `free_raw` invalidates checked block/object caches; freeing a resource's pool controls also requires invalidating the cached pool directory before a same-scope insertion.
- Group controls must outlive their members. Existing allocations are prepended, so newer group members precede the control in the resource list. Reuse `group_control_ready` to drain reserved fragments before freeing the control.
- Empty auxiliary metadata is collection-specific. For example, an append log must preserve its absolute next position; a ring may preserve capacity and next sequence. Store must not blindly zero every collection's semantic counters. The statically compiled collection supplies its empty layout.
- Finish before returning and invoke no application callbacks while draining. A trap restores the IC execution. There is no local undo journal. A partially drained active resource must never become observable to another application operation.

Start by reusing the existing validated free paths. After measurement, a Store-internal bulk drain could amortize repeated descriptor publication and scalar accounting further. That is a general allocator improvement, not a reason to bypass ownership checks or expose allocator internals in applications.

## Why O(1) deferred clearing is a larger, separate change

Current public APIs do not provide identity-preserving **deferred** content retirement:

- `retire(resource)` requires no inbound attachments; `dispose(resource)` leaves the resource usable until the last attachment disappears.
- Allocation groups are locality pools, not independent lifetimes. `trim_group` releases already-free fragments, not live nodes.
- A resource descriptor has one allocation list, outgoing reference tree and private-pool list. Checked blocks embed the owning `ResourceId`.
- The source of an incoming reference edge is recovered from that edge allocation's owner header. Clearing only the outgoing root would strand incoming counts. Moving the edge tree to a different resource would fail ownership checks.

A durable detached-content cohort or internal content resource could eventually make **logical** whole clear constant-time while cleanup proceeds in bounded steps. That design must distinguish active graph edges from deferred cleanup holds, avoid stale pool caches, survive reopening and keep old cleanup separate from newly inserted data that references the same targets. Otherwise old edges can cause false cycle rejection or their later cleanup can remove new references.

That mechanism is not necessary to remove the repeated tree-deletion cost identified here. It should be considered only if measured synchronous bulk reset is still too costly or the product requires a strict small foreground latency. Compare total reset plus cleanup instructions, backlog and memory pressure; a fast foreground call that merely postpones all expensive work is not a complete performance result.

## Qualification after an implementation is authorized

Use the existing frozen run as the baseline. Measure whole clear and bounded prefix drain separately at 100, 10,000 and 100,000 entries in both placements, including total instructions, per-message maxima, allocated blocks/bytes, group/pool reserves and committed capacities. Add reference-rich workloads with repeated aliases and many distinct children; scalar timings do not qualify reference cleanup.

Required behavioral checks include:

- Same collection ID and multiple aliases still work after clear, insertion and reopening.
- Prefix deletion preserves the correct suffix and boundary navigation through leaf/branch merges.
- Old cursors, freed blocks and old group identities reject use; same-scope reset then private allocation cannot use a stale pool control.
- Repeated references release exact multiplicities; another parent's reference keeps a shared child alive.
- Final release of a disposal-marked child occurs at the correct scope boundary, and reattachment before that boundary keeps it alive.
- Mixed grouped, ungrouped and private-pool allocations return accounting to an independently established warmed baseline.
- A trap during cleanup restores both arenas under the IC/native snapshot test boundary.

No Store correctness bug was established during this investigation. The confirmed issue is excessive algorithmic work in the current clear path. The cache, graph and ownership hazards above constrain proposed reset implementations; they are not claims that the current implementation violates those invariants.

Source fingerprints used for this investigation:

- `map.rs`: `8b1162ff4ee12a9406483a3567ec6fb4aece4debe99f7f96ed35e3093f82ae10`
- `map/bulk.rs`: `65411973547bcf7b6fcb5be07da49f635075cafea5b4178d0fb2f7006e69a58b`
- `storage.rs`: `c703510d1a6e06577e4bb2b4eeea6ea6f8ad684e1179718a723901b71153e74d`
- `storage/graph.rs`: `06079ce80646f9141bcf1cd2c65860a6d2155605b79a8ee3ec752b9d3e71a038`
