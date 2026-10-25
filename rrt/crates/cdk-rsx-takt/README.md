# cdk-rsx-takt

Typed durable workflow execution on one shared Reactor scheduler/runtime.
`memory/v1.rs` owns complete execution, node, saved-request, history and runtime
records. Each typed engine owns one module; executions and nodes use native
retained collections rather than individual Store resources.

Definitions, reducers and custom size functions run outside saved-row mutable
loans. Short callback-free commits edit existing rows directly. Payloads are
immutable after admission, and size functions must be pure and truthful.
Native and addressed callbacks preserve original request identity, attempt fences
and outcome certainty. Timeouts retain physical accounting; uncertain effects
require explicit reconciliation before a drained KEEP.

`PayloadContract` binds the application-owned data/error interpretation.
Physical catalogs independently certify every reachable saved representation.
The JSON generator emits typed definitions and source maps; it does not own
application memory or add a separate host queue.

See [RRT](../../README.md), the [memory contract](src/memory/README.md), and the
current native, callback and nested-upgrade fixtures. Historical receipts do not
qualify a newly compiled artifact automatically.
