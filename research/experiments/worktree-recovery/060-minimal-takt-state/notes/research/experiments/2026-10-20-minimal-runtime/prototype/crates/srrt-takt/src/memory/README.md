# Scoped retained Takt state

`v1.rs` owns the complete persisted State/Execution/Node/Task graph, exact saved
requests, shared runtime accounting, cumulative metrics and tracing defaults.
It imports retained container contracts and fixed CDK principals, never live
engine or public DTO declarations. This is one typed module per workflow and
one shared Runtime module, with no per-execution module or legacy reader.

`Workflow<D,E>::create(scope)` and `RuntimeMemory::create(scope)` return detached
opaque owners for root attachment. Keys stay private. Engine/Runtime bind those
ModuleRefs once; `view(access)` borrows the existing actor frame. Read methods
accept Access; mutation exists only on the actual Scope view. Store errors use
the common Memory error. No ordinary stored row gets an ownership header/check.

All saved buffers/map/set/queue nodes and payload Rcs use the explicit retained
allocator. `StoredOption<T>` and payload enums have explicit checked C/u8 tags;
nullary enums have explicit u8 tags. Borrowed projections never cast to ordinary
Option. The private versioned Cell contains the actual RefCell field. Its guards
keep the raw borrow and kernel Loan private, dropping the borrow before the
loan. A forgotten guard fails frame finalization; read scopes cannot write.
Immutable retained Rc aliases may outlive a module view as ordinary Rc ownership,
without pinning that module. Services must still validate their ModuleRef.

Required unsafe `PayloadContract` implementations hash the application's frozen
Data/Error declarations and interpretation dependencies. The library frames
those digests with its exact v1/cell source. Definition business code is separate.
PhysicalModule contracts use compiler-reflected complete layout closures and
cold alignment digests. Native scalar workflow/runtime graphs have 237/39 types;
the ABI builder is bounded at 512 and emits only actual descriptors.

Public Request stays transient. Initial `retain()` captures route/argument bytes
once before task publication. PreparedRequest is an opaque immutable ticket;
retry clones share its retained request and args, and transport uses them directly.
Only inspection snapshots copy back to DTOs. Saved byte/child arrays use sized
Rc<Vec<T>>, preserving elements and saved-clone sharing with a Vec header/capacity.
Global buffers are copied at initial capture, never relabeled; separate captures
of the same Global Rc do not claim shared retained storage.

Scheduler readiness/steps receive the existing ReadScope/Scope. DefinitionFactory
projects bind-once services into a borrowed graph view for each turn. Ordinary
operation signatures stay unchanged and no borrowed view crosses await. Only
owned native/handler callback paths open a fresh Image frame after awaiting.
Reactor wakes receive the current Scope; Takt's transient queue wake ignores it.
No synchronous driver, adapter or coordination method opens a nested Image frame.

The exact retained/transient boundary matches the frozen baseline: Runtime
pending/logical/physical counts, all seven cumulative metrics and tracing map
persist. Permits, leases, transport bindings, Coordinator bindings and event
readiness indexes remain transient. Reactor retains original event/completion
bytes. Full drain and explicit static inventory remain the old-code teardown
contract; unknown statics/forgotten owning aliases are outside that guarantee.

## Native evidence and limits

The [guarded receipt](binding-evidence/receipt.json) records 52 Takt native tests,
six focused state/source tests and two expected compiler rejections, all passing
with 512 unchanged guarded source files and pinned content freshness. The native
suite covers synchronous local commit, FIFO, limits, retries, uncertainty,
deadlines, physical callback accounting, completion/event authentication,
subscription ordering, exact delivery retention, history and tracing. A native
service-rebind check preserves terminal results, all seven metrics and tracing
defaults. This is not actual IC upgrade or callback qualification.

The source fixture directly includes this memory/DTO source and depends on the
actual scoped Reactor library. Its compile negatives reject query writes and
guard escape. Earlier alignment/capacity failures and a stale fixture module
reference were fixed; failed attempts remain in external experiment output.
Compressed final logs and exact input pins are beside the receipt. Locked offline
metadata resolves both complete workspaces; formatter/diff checks pass.

Actual wasm64 application/lifecycle/callback behavior, complete app contract
catalogs and Heavy16 are integration gates. The earlier state-only receipt is
historical evidence for `51fbbabe`, not evidence for this expanded binding port.
