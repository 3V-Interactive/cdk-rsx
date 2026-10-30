# Time reuse research — no implementation

Current local IC source supports reusing one successful `ic0.time` value within
one physical execution, including its uninterrupted DTS continuations. This is
source research, not qualification of a new SDK cache or a statement that the
current checkout built frozen PocketIC `6a9a75ad`. The source HEAD is
`49a94778`; the checkout is modified, so exact file hashes are recorded in
`time-reuse-source-proofs.json`. The frozen profile separately observes 761
`time` calls costing 380,500 I in one timer executor. It does not prove the
safety or complete-workload saving of an optimization.

`rs/embedders/src/wasmtime_embedder/system_api.rs:3337` implements `ic0_time`
by returning the stored `ApiType` timestamp. It increments its API counter but
does not sample a progressing host clock. Update/task `OriginalContext` at
`execution/call_or_task.rs:401` explicitly retains time across DTS;
`PausedCallOrTaskExecution::resume` resumes the stored Wasm execution and original
context. Response `OriginalContext` at `execution/response.rs:935` separately
retains its response execution's timestamp. Its `call_context_creation_time` is
a different field: callbacks must not reuse the initiating request's timestamp.
`tests/hypervisor.rs:10732` tests equal repeated `ic0_time` results for update,
replicated query and nonreplicated query. These source/tests are read, not run.

| Current API execution | Time behavior / future-cache constraint |
| --- | --- |
| Update, timer/heartbeat/system task | Stored entry timestamp; refresh for each new entry |
| Reply/reject callback and cleanup | Stored callback/cleanup timestamp; refresh independently of initiating request |
| Query/composite query and their callbacks | Stored API timestamp; refresh at actual entry and preserve discard/query restrictions |
| Init, pre-upgrade and post-upgrade initialization | Supported entry timestamp; do not inherit an old actor/entry cache |
| Wasm `Start` | `ic0_time` rejects; an eager global read or stale cached value could change behavior |
| Outside an instrumented executor entry | Preserve the raw API path and its original availability/errors |

SDK `MethodContext` is the wrong cache lifetime. Its `MethodHandle` deliberately
survives await and is reused by `in_callback_executor_context_for`; migratory
tasks can switch logical method IDs within one physical execution. A later
experiment would need a transient dynamically scoped physical-entry lifetime
covering update/query/callback/cleanup/system entry hooks, restoration on all
exit/trap paths, and a raw-API fallback outside that scope. It must not retain
the timestamp in workflow memory, by method ID, across await or across actor
upgrade. `hot_control::Control` is transient placement infrastructure, not an
existing proof that these entry boundaries are covered. Actual hook coverage
and canonical Control bounds would need review before any implementation.

There is also a narrower research surface in Reactor's IC adapter:
`Controller::run_turn` passes `api::time` into synchronous `Scheduler::run`,
whose loop calls it for reconciliation, steps and publication. A fixed timestamp
at that IC adapter boundary could be investigated independently of a generic
SDK cache. Keep the scheduler's injectable clock contract unchanged: native
callers/tests may intentionally supply a changing clock. Never cache
`performance_counter`; it measures progressing work and enforces budgets.

No runtime change, native test, canister call or benchmark is performed for this
research. Any future experiment needs current/frozen runtime contract validation,
entry/callback/init/query/DTS/trap coverage, exact behavior and full matched
instructions/cycles/page/latency qualification. The observed 380,500 I is an API
bucket, not a promised saving after cache checks and memory costs.
