# First-read opportunities and falsifiers

The pinned IC source [checks untouched 4 KiB granules](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L632)
and [selects a first-read helper](https://github.com/dfinity/ic/blob/ee8086a9773725fd1058832a9400297cf0990112/rs/embedders/src/wasm_utils/system_api_replacements.rs#L731) for the requested window.
Untouched concerns execution history, not zero data; reads need not fill 4 KiB.
See [measured pricing and source/binary scope](page-pricing.md). Copying, `20+n`, heap tracking and provider work still cost.

The selected dense working set already [fills an aligned segment on a cache miss](../../../ver1/crates/cdk-rsx-stable/src/working_set.rs#L353).
Default segments are 4 KiB; [header validation](../../../ver1/crates/cdk-rsx-stable/src/arena.rs#L208) and payload requests share resident fills.
The [partial diagnostic](../../../rrt/tmp/stable-round4/page-reuse/final-summary.json) observes 1,020×4,096-byte reads:
**all 1,020 are novel 4 KiB granules in their controller-turn intervals**, zero overlap/unknown.
Its 825 repeated **64 KiB region** occurrences involve different 4 KiB granules. This early
subset establishes neither Heavy16 traffic/cost shares nor whole-execution bypass eligibility.

Next measurement only: eight preselected late turns/canister (e.g. IDs 64–71), at most
128 records/16 cells, no full trace. Report actual IDs, near-500M versus short turns,
calls/bytes, 4 KiB overlap and overflow; missing windows stay missing. Keep diagnostic
overhead separate from ordinary performance. Early ratios/heap fees imply no later cost shares.

1. **Remove repeated encoding work before adding buffers.**
   [Edit publication](../../../ver1/crates/cdk-rsx-collections/src/stable/mod.rs#L140) and [module flush](../../../ver1/crates/cdk-rsx-store/src/stable.rs#L43)
   zero/encode a workspace, then copy it into initialized working-set bytes. An object-safe
   `write_with` could zero exactly the selected span and encode there. Queue pushes,
   Vec insertion, Cell creation and structural Map writes also allocate encoding Vecs.
   Keep header/generation/range/write-context checks, exact zeroed Codec input and a
   synchronous span; exclude reentry, retain panic rollback, specify once/invalid-span behavior.
   [WorkingSet::edit](../../../ver1/crates/cdk-rsx-stable/src/working_set.rs#L416) retains
   mutations on callback Err: match defaults/overrides or use an infallible encoder.
   Forward wrappers and actual publication sites. The standalone result is below;
   crossing spans may retain scratch/copy costs, and physical prefill remains.

2. **Move collection bytes with less bookkeeping.** [copy_bytes_in](../../../ver1/crates/cdk-rsx-collections/src/stable/sequence.rs#L14)
   allocates zeroed scratch and repeatedly checks/reads/writes shift or growth chunks.
   Under the existing exclusive provider operation, validate both ranges once and move initialized bytes. Preserve overlap direction,
   crossing fallback, allocation lifetime and ownership; never decode/retain/retire moved owners. Unmeasured.

3. **Reuse only a useful operation-local read window.** Repeated logical reads still
   resolve headers, hash lookups and decoded keys. A real owner/provider loan can bound
   reuse; [the synchronous provider read loan excludes mutation](../../../ver1/crates/cdk-rsx-stable/src/context.rs#L198).
   ContextLoan alone is not a pin. Release before callbacks/ownership changes; eager decoding can outweigh saved reads.

4. **Shared mutable carrier: selected.** [SharedCell<T>](../../../ver1/crates/cdk-rsx-collections/src/stable/shared_cell.rs#L1)
   replaces the former `Rc<Cell<NodeTable>>` compound with refcount+T in one block,
   removing one allocation, logical traversal and cold Box, not necessarily a physical read.
   Nonfinal share/retire remain legal during payload reads or a writer; final retirement
   acquires the exclusive payload loan before retiring nested owners once.
   Actual-main qualification is recorded below; the isolated result is not additive.

5. **Avoid a duplicate refcount read.** [Rc::retire](../../../rrts/crates/cdk-rsx-rrts-common/src/stable.rs#L204)
   reads the count, then `retire_bytes` reads it again. On the nonfinal branch no child
   retirement callback intervenes: reuse the count within the same exclusive provider
   operation, retaining checked decrement and final-edge disposal. Unmeasured.

6. **Reuse immutable typed payloads, if measurements justify it.** [Payload::decode/share/snapshot](../../../rrts/crates/cdk-rsx-rrts-common/src/stable.rs#L223)
   create cold per-alias caches; [each node visit](../../../rrts/crates/cdk-rsx-rrts-takt/src/engine.rs#L1138)
   reloads descriptors and first dereference Wire-decodes and boxes D/E again. Native
   [retained Rc cloning](../../../ver1/crates/cdk-rsx-collections/src/collections.rs#L303) preserves its typed allocation.
   **Unmeasured:** count repeated materializations by full identity/type, phase and bytes, including
   decode/Box versus unavoidable D cloning. A bounded service-owned immutable payload cache needs
   provider/root identity, generation and schema separation, current liveness validation or final-free
   invalidation, pinned eviction and clear-before-KEEP/query/rollback rules. It owns no durable edge;
   generic Rc<T> can contain stable children and needs separate proof. Resident byte fills do not avoid Wire decoding.

Sparse useful first reads through one already-paid heap workspace could avoid stable
64 KiB mapping charges where fresh retained-heap regions pay access charges. This is an
inference to test, not the established cause of old random-lookup wins or free host work.
Fuse useful header/payload bytes or reuse the first copy; full-4-KiB overreading is optional.
More calls/lost hits can reverse the gain. Writes still map/dirty destinations: skipping
a proven full overwrite's prefill saves copy/API work, preserving unrelated bytes/headers.
The early diagnostic proves no whole-execution fee or Heavy16 cost share; a non-heap
instruction remainder is not pure CPU. Judge complete instructions and exact work.

Selected actual-main [SharedCell+Inline4+fusion](../2026-10-20-stable-shared-cell/independent-review.md) passed
621,395,602,261 instructions/103 rounds versus previous Inline4+fusion 625,581,024,473/104;
SDK 176, RRts 187, both lifecycle 5/5 and unchanged native 105,264,785,076/49 passed.
Admission/receipt medians improve 1.2/1.8 s; p95/max stay unchanged. Heap fees rise 1.12112B;
the remaining instruction reduction is not pure CPU. [Static access](../../../rrt/tmp/stable-round5/static-access/heavy16/heavy16-audit.json) used 645,918,032,397/107:
1.10% fewer instructions, parked for latency/scope; lifecycle remains unqualified.
Isolated [direct encoding](../2026-10-20-stable-direct-encode/README.md) passed 644,814,880,329/109 and
lifecycle 5/5: 1.27% fewer instructions, all six latency quantiles worse; parked, its runtime API is not on main.
Isolated [SharedCell](../../../rrt/tmp/stable-round5/shared-cell/heavy16-api42653/heavy16-audit.json) passed 644,198,198,701/105 and
lifecycle 5/5: 1.37% fewer instructions versus dense; this is distinct from actual-main qualification.
