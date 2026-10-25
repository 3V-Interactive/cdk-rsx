# Source-guided hypotheses before instruction results

These are inspection findings to test, not measured bottlenecks or proposed
production changes. The instrumented and outer-only artifacts must establish
which costs matter on the matched workload.

| Observation in the native implementation | Evidence the profile should supply | Candidate only if measured worthwhile |
|---|---|---|
| `Actor::update` opens a fresh `Store::write` for each driver command, checks the cached actor catalog revision, reclaims up to eight units, and finalizes disposals. The `Write` owns fresh descriptor/block/object/private-pool caches. | Existing root entry/body/exit, plus nested reclamation/finalization and complete timer/self-call totals. | Reuse a scope or cached admissions within a bounded synchronous driver batch. Preserve priority fairness, total cleanup progress, one ownership graph, and release the scope before future polling or sending. |
| The bound actor does **not** decode/re-encode the root record on each command. Individual `self.memory.get()` calls still decode that module's immutable handle/settings envelope. | Module-get/projection span counts and cost per interpreter item. | Cache immutable module handles/settings during binding, retaining normal scoped access and runtime resource identity checks. |
| An interpreter item loads an execution through Map→Cell and a node through Map→Cell; save helpers find their Cells in the Maps again. | Execution/node read/save totals, nested Map session and Cell costs. | Carry the already resolved Cell identity through one synchronous item when the engine's private mutation rules guarantee it remains valid. |
| `process` calls `save_execution` even on transitions that leave its status, next-node number, history metadata and immutable handles unchanged. Trace-disabled executions still receive that save. | Execution-save count and exclusive/native/reference cost relative to completed visits. | Publish the execution head only when its fields changed; keep cumulative runtime metrics independently correct. |
| `Cell::set` lowers a native head and collects/coalesces its old/new outgoing references even when most handles are unchanged. | Cell-set, native-lower, reference-collect/apply, and actual retain/release costs. | Improve shared unchanged-reference handling, rather than removing ownership accounting or introducing untracked native handles. |
| `queue_call` lifts a saved Request to inspect its transport. The actual adapter later copies request arguments into Reactor admission. | Native lift/dynamic read and complete launch spans, with slot-byte counts and transport conversion spans. | Keep fixed request metadata directly accessible and share immutable exact-byte payloads with typed owning handles. |
| Payload bounds fall back to `Codec::to_bytes(value).len()` when the type's maximum exceeds the workflow budget and no custom estimator is supplied. Native storage does not remove this admission/transition serialization. | Workflow-payload-bound count/cost inside admission, local steps and reply handling. | A truthful structural size estimator shared by codecs/generated bindings; keep exact bounds and avoid a temporary encoded buffer. |
| A parallel branch owns separate node and payload Cells, and grows native child/result collections. | Resource-create/allocation and reference cost during parallel entry versus ordinary transitions. | Revisit compact head placement or batching only after these costs dominate; preserve per-module ownership and stable effect identity. |

Native payload-handle preservation for unchanged waits/replies is already in the
qualified implementation; this list does not assume the older encoded or
re-copying implementation. Likewise, the current priority candidate launches
eligible saved effects before selecting new local-ready work. Its behavior and
source receipt must stay fixed throughout profiling.
