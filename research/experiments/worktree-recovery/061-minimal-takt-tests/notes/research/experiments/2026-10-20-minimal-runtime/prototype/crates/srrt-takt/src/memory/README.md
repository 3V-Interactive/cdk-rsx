# Takt retained state contract

`v1.rs` owns the complete saved State/Execution/Node/Task graph and all saved
value declarations. It imports retained container contracts and fixed CDK
principals, never the live engine or public DTO definitions. `state.rs` aliases
the selected `current` version. This is a fresh development layout with no old
reader or representation conversion.

All stored buffers, map/set/queue nodes and shared payloads use `srrt-arena`.
Saved optional values use `StoredOption<T>` with explicit `repr(C,u8)` tags;
other payload enums use the same source-controlled representation and nullary
enums use explicit `repr(u8)` tags. Borrowed optional projections return ordinary
transient `Option<&T>`/`Option<&mut T>` without a cast. The complete state is
recursively admitted as `RetainedData`.

`Cell<T>` is defined in this version, including its actual `RefCell<T>` field.
Its capability-gated methods and private guards live in `memory/cell.rs`.
`read` requires `Access`; `write` requires an actual write `Scope`. The guard
keeps the raw borrow and the kernel's allocation-free `Loan` token private,
releasing the borrow before the loan. Forgetting a guard fails frame finalization.
The library keeps Cell and all mutable stored containers out of public DTOs.
Service entry must still validate its ModuleRef before reaching these cells;
there is no added owner header or ownership check per ordinary map/queue row.

Public `Request` stays transient. `Request::retain()` captures route/argument
bytes once into `SavedRequest` before publication. Subsequent attempts must
clone the saved retained Rc and use its fields directly. Only inspection calls
`SavedRequest::snapshot()` to construct a public DTO. Saved argument and child
arrays use retained `Rc<Vec<T>>` rather than unqualified DST Rc. This preserves
exact elements and sharing among saved clones but adds a Vec header and capacity;
Global buffers are copied into Retained at initial capture, never relabeled.
No claim is made that separate captures of the same Global Rc share a retained
allocation.

The first frozen state slice (`51fbbabe`) [focused fixture](../../tests/state-contract/README.md) passed seven native
checks and two negative compiler checks. Its receipt describes that exact source,
not the ongoing full binding port. It establishes representation/admission,
request capture, sharing and access behavior only. ModuleMemory/key binding,
generic Data/Error semantic contracts, a complete physical certificate, engine
integration, actual IC lifecycle behavior and Heavy16 are still integration
gates. There is deliberately no fake or size-only production physical hash.

## Required engine integration

1. Add private `mod memory;` in the library and a normal `srrt-arena` dependency.
   Keep application callbacks/futures/scheduler Rc values on ordinary Global;
   switch only saved data and its collection carriers to the retained facades.
2. Bind one owner-private ModuleRef/MemoryKey for each typed workflow state;
   instantiate its complete ModuleMemory semantic/physical contract. Add
   `RetainedData` bounds to saved Data/Error and their stored generic users.
3. Replace saved Map/Set/Queue/Rc constructors with arena constructors. Inner
   maps/trace queues use `Cell::new`, `read(scope)?`, and `write(scope)?`.
   Project a scoped Engine/service view once; ordinary methods should reuse that
   capability rather than accept Store arguments or build per-execution modules.
4. Stored optional fields accept `StoredOption::Some/None` or `.into()` from a
   transient Option. `as_ref`, `as_mut`, `as_deref`, `as_deref_mut` and `take`
   return transient Options. Whole-field comparisons, matches and owned clones
   need an explicit stored variant or `into_option()` projection.
5. After original request validation, capture exactly once with
   `Rc::new(request.retain())` before saving/publishing the prepared task.
   Call tickets/transport should carry that saved Rc and args directly; only
   snapshots call `snapshot()`. Update the Reactor saved-byte carrier to the same
   retained sized Vec recipe, avoiding a per-attempt buffer copy.
6. Parallel children use `Rc::new(retained Vec::from_transient(children))`.
   Cloned Nodes/Executions share payloads, tasks' saved requests, child arrays,
   result maps and trace queues; do not clone their complete collections.
7. Register transient aliases/controllers in old-code teardown and preserve
   callback/effect quiescence. Ordinary Rc aliases may outlive a module view;
   they neither create module ownership nor bypass scoped mutation. Unknown
   statics or deliberately forgotten owning clones remain outside the explicit
   registered-inventory teardown guarantee.

## Binding-port checkpoint (work in progress)

The library now defines opaque `Workflow<D,E>` and `RuntimeMemory` owners with
private keys and complete compiler-reflected PhysicalModule contracts. Required
`PayloadContract` digests come from frozen application Data/Error declarations;
the library frames them with its version/cell source contract. Executable graph
business code is separate. Explicit saved tags use the checked ABI Tagged derive.

Engine and Runtime bind once, then lend `EngineView`/`RuntimeView` to the existing
Access. Mutations exist only on the actual Scope view. The one retained Runtime
record preserves pending/logical/physical counts, all seven cumulative metrics,
and each namespace's tracing override. Coordinator bindings/readiness remain
transient, matching the frozen baseline; Reactor owns original event bytes.

The scheduler supplies the outer ReadScope/Scope to each driver call. A
DefinitionFactory projects a frame-borrowed graph/service view, with ordinary
operation signatures unchanged. Synchronous driver/adapter/coordination calls
never open nested Image frames. Only owned async native/handler callback paths
use the image to enter a fresh frame; no borrowed definition/view crosses await.
PreparedRequest is opaque and immutable, and its retry clones share the captured
retained request and args.

This checkpoint has formatted source and partially ported native harnesses; it
is not ready for a main merge. Actual full Workflow<u64,u32> ABI compilation
currently reaches the checked 192-type builder bound (after consuming the
kernel's concrete PhysicalCell fix); the smaller RuntimeMemory contract compiles.
The ABI owner is expanding the bounded builder. Whole-Takt compilation awaits
the coordinated Reactor implementation checkpoint; transport/native tests and
IC/Heavy16 remain required. No receipt from the earlier state-only slice is used
as evidence for these new bindings.
