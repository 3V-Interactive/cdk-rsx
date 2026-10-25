# Native domain adapter and private-head audit, 2026-10-19

`NativeMap<K,T>` is a thin typed adapter over reviewed `IndirectMap<K,T::Slot>`
from `b0cf7ebd`. Ordinary domain-value get/put/insert/replace/remove, range and
key-only scans have scoped Binding/MemoryField projections. Lowering, lifting,
Store capabilities and private addresses stay in Collections. There is one
storage implementation. Its saved contract, rank and reference graph describe
the complete Native slot, following the existing Native Cell convention.

Put and replace lower once and never lift an unused old value. Insert/remove
lift a requested old value inside the mutation scope, while detached children
remain available for reattachment. `replace` returns false for a missing entry,
without recreating it. Lowering precedes index lookup: a safe custom Native
lowerer may itself mutate the map. Key scans avoid lifting all wide values just
to snapshot keys before a traversal. No new borrowed-entry or field-edit API is
introduced.

The focused 16-job content-mode native gate passes **10 tests: three adapter
tests and the seven primitive tests**. New tests cover scoped domain values,
exact 2,000,000-byte immutable fallback, repeated owning aliases, partial removal
and replacement across reopen, zero/maximum keys, missing-entry replacement,
absence of unused lifts, and custom lowering that removes/reuses private slots
in the same map. The [receipt](evidence/native-adapter/receipt.json) and full log
identify source and content fingerprints. This provides no new performance or
actual IC claim.

The Takt audit is against exact `3a2c1606`. Node and Execution are crate-private
in memory/v1.rs; their only persistent owning head Cell locations are
Execution.nodes and Memory.executions. MemoryHandle.inner is pub(crate), and
Engine.memory is private. save_node/save_execution and definition migration are
the only head-Cell creation sites. Public snapshots, results, contexts and
tickets expose no head Cell identity.

engine.rs has no await. execution_entry/node_entry and locate_entry capture
Cells only inside synchronous engine/control operations. complete_saved removes
a completed child and updates its distinct parent; the existing removed flag
suppresses the old child's final setter. Root completion removes its node too.
save_progress skips an unchanged running Execution; this exact publication rule
must remain. Captured setters must replace only an existing entry, rather than
unconditionally recreate a removed head. Intentional admissions/new children
still insert. Execution and dynamic node IDs use checked monotonic counters.

Persisted work, wakes, physical ledgers, parent/child links and Reactor addresses
use logical execution/node/visit/version keys. CallTicket holds Context and an
owned Request; HandlerTicket holds Context and a static node number. driver.rs
moves these tickets and an owned handler future across await. prepare_handler
lifts owned input before returning the future. Completion re-resolves its key
and validates the current visit/attempt. Deadline-first processing must preserve
that re-resolution. Physical slots and callback permits are separate machinery.

Forget rejects Running/DefinitionChanged. Result pruning and expiry use logical
execution IDs. Definition migration rejects active physical calls/unresolved
effects, prepares owned conversion records, then constructs destination heads.
The adaptation must preserve those checks, saved-execution publication elision,
request/result Cells, immutable ValueSlot fallback Cells, complete payload bounds
and exact bytes. NativeMap does not preserve arbitrary public Cell identities:
this audit applies only to these private heads with no other saved/public alias.
Engine behavior tests, a matched native workload and actual IC lifecycle and
performance checks remain necessary before adoption.

Motoko's shared native records motivate removing a resource per private head.
Rust still performs exact typed ownership changes and bounded cleanup. Aggregate
map graph degree and an extra key lookup may offset savings; the primitive's
singleton scalar regression remains visible in its earlier report.
