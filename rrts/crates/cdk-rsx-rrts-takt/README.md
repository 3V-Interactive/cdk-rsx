# cdk-rsx-rrts-takt

Typed durable workflow execution on one shared Reactor scheduler/runtime.
`memory/v1.rs` owns complete execution, node, saved-request, history and runtime
records. Each typed engine owns one module; executions and nodes use stable
maps and fixed records. A node has no individual Store resource.

For JSON workflows, keep payloads and the complete carrier in the workflow's
handwritten `memory/vN.rs` and derive `cdk_rsx_takt::Progress`. JSON lists stage
names and explicit operation `Input`/`Output` tags. Register with the generator's
`build_workflows` and build-only `workflow!`, then include the definition with
`cdk_rsx_takt::workflow!("name")`. See [Takt authoring](../../../docs/takt-authoring.md)
for registration, type checks, diagnostics and create-only scaffolding.

Definitions, reducers and custom size functions run outside saved-row mutable
loans. Short callback-free commits edit existing rows directly. Payloads are
immutable after admission, and size functions must be pure and truthful.
`Definition::DATA_BYTES` and `ERROR_BYTES` select optional static size functions;
admission, transitions, callback capture and explicit resolution share them.
The scheduler driver binds these functions once during startup. A raw host that
reconstructs an engine calls `bind_definition::<ItsDefinition>()` before replying
to or resolving saved work. Bounds are transient function pointers, with no
persisted registry or per-reply allocation.
Native and addressed callbacks preserve original request identity, attempt fences
and outcome certainty. Timeouts retain physical accounting; uncertain effects
require explicit reconciliation before a drained KEEP.

`PayloadContract` binds the application-owned data/error interpretation.
Physical catalogs independently certify every reachable saved representation.
Each immutable payload is encoded once into a reference-counted stable Wire
blob; a handler or query decodes that payload into an owned transient value.
Queries do not retain stable owners or mutate reference counts.
The JSON generator emits typed definitions and source maps; it does not own
application memory or add a separate host queue.

See [RRts](../../README.md), the [memory contract](src/memory/README.md), and the
current native, callback and nested-upgrade fixtures. Historical receipts do not
qualify a newly compiled artifact automatically.
