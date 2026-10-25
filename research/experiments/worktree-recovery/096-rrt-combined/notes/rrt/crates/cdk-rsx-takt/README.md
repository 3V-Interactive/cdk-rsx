# cdk-rsx-takt

Typed durable graph execution for RSX. Graphs are generated from Takt JSON by
`cdk-rsx-takt-generator`. Attach each workflow's opaque `memory::v1::MemoryHandle<D,E>`
to its module, and bind its engine to one canister-wide Takt runtime using the
same Reactor scheduler as the transport and Rechain cleanup.

```rust,ignore
let runtime = Rc::new(Runtime::new(saved.runtime, reactor_runtime.scheduler.clone()));
let purchases = Engine::bind(saved.purchases, runtime.clone());
```

Within an ordinary `root::with`, construct the generated definition with its
scoped operations and call `engine.send(&definition, input, now, inline_steps)`.
The graph may finish its synchronous prefix before admission returns. Remaining
work is durable; the shared scheduler adapter calls `run_one`, passes owned
launch tickets to transport, and never keeps a Store view across await.

`send` returns `StoreResult<Result<ExecutionId, Problem>>`: storage faults and
expected admission backpressure have different meanings. Likewise, operation
`Known::Err` is a confirmed application rejection, while `Reply::Unknown` keeps
uncertainty. Public recovery methods must authenticate authoritative evidence.
Never expose a public callback accepting arbitrary `Reply` values.

Execution, visit and attempt identities are separate. Request preparation runs
once; the exact envelope and bytes survive retries and upgrades. Absolute
nanosecond deadlines survive reconstruction. Private prepared requests use an
immutable ValueSlot rather than a separately identified Cell; their containing
Task has a new recursive retained contract. Old Task layouts fail the root
contract check before typed access. The [combined qualification](../../research/persistent-request-origin-mapper-2026-10-19.md)
covers fresh-layout KEEP, maximum arguments, original addresses and late replies.
Logical timeout does not release
a native callback slot. `physical_exit` releases the exact attempt once, even
if its result has already expired. Reactor delivery owns physical batch calls;
its addressed Takt task consumes only a logical slot.

Call `recover` once in startup runtime restoration. It refuses outstanding
native calls, compares saved version and generated graph signature, reconstructs scheduling indexes, and returns saved external addresses
to restore Reactor watchers. Do not run startup scans on client operations.

Status: this is an in-progress semantic port. See
[the source inventory](../../research/takt.md) and
[friction notes](../../research/notes-takt.md). Typed workflow-definition migration and child coordination are implemented
and under qualification. The shared read-only inspector supports authorization, graph/status/paging and current snapshots. Revision archives and rich historical traces remain
incomplete;
there is no claim of all-source-tests or performance parity. The native tests use
real RSX persistent modules and collections, not a heap-only replacement engine.


Register a workflow once during hidden startup, including nested module engines:

```rust,ignore
cdk_rsx_takt::reactor_workflow! {
    pub mod send_driver {
        root: crate::root,
        engine: |app| app.send().engine(),
        reactor: reactor,
        definition: |app| app.send().definition(),
        send_error: |error| crate::send::error(format!("{error:?}")),
    }
}
// Reactor's startup hook invokes send_driver::start_from_root after binding.
```

Generated `nodes` and `ports` are the typed authoring boundary for
`migration::Plan`. A root/owner upgrade calls `migration::transition` with the
frozen source definition and target definition, then attaches the returned
handle. Failed preflight leaves source execution memory untouched; unresolved
transport or event identities require their original definition to finish.
