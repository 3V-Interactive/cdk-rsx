# Author Takt workflows in Rust

Takt compiles `.takt.json` graphs into typed Rust. JSON owns stages,
connections, policies and operation references. Each workflow's handwritten
`memory/vN.rs` owns its complete persisted payloads, error, carrier and memory
contract. Generation supplies typed ports and wiring without a runtime registry.

## Start with a packaged app

Generate a community venue permit desk with the CDK RSX CLI.

```sh
cdk-rsx new venue-desk --example takt
```

Follow the generated README to check the workflow, build Wasm and rehearse a
populated KEEP in local PocketIC. The app binds a typed root and service with
the same Takt error type and uses `fn install(_: ())` for a unit constructor.
Its retained progress uses explicit tags and `arbitrary_self_types_pointers`
with the pinned compiler. The graph reviews applications in the submitting
update and keeps the resulting decisions in the workflow owner.

For a generated peer workflow with a driver on Reactor's shared scheduler,
see the [Chat fixture](../../../../tests/canisters/rrt-chat/README.md) in the
SDK source.

A graph with a timed `Wait` also needs a driver, even when it has no peers.
See [Schedule a local wait](timed-wait.md) for graph syntax, binding order
and a deadline check through KEEP.
Bind a Reactor owner and runtime, then attach the driver with the generated
workflow's `DefinitionFactory`. Rebind it on restore before arming the
scheduler. [Local-wait runtime](../../../../tests/canisters/rrt-pending-local-probe/src/runtime.rs) ·
[Pending-work KEEP](evolution.md#choose-the-supported-keep-boundary)

## Branch with ordered Choice selectors

In a fresh `venue-desk` prototype, give events with at most 50 guests and a
duration of up to two hours an express permit. Send other events with up to
500 guests through the starter's `ops.review` handler. Refuse larger events
that pass the endpoint's input checks.

Replace `src/workflows/permit/permit.takt.json` with this graph.

```json
{
  "FormatVersion": 1,
  "Workflow": {"Id": "venue.permit", "Version": 1},
  "Modules": {"M": "./memory/v1", "R": "./Rules", "O": "./Operations"},
  "Types": {"Memory": "M.Memory", "Data": "M.Progress", "Error": "M.Error", "Operations": "O.Operations"},
  "Progress": ["Application", "Decision"],
  "StartAt": "Route",
  "States": {
    "Route": {
      "Type": "Choice", "Input": "Application",
      "Routes": [
        {"Select": "R.express", "Next": "Record"},
        {"Select": "R.standard", "Next": "Review"},
        {"Select": "R.otherwise", "Next": "Refuse"}
      ]
    },
    "Review": {
      "Type": "Local", "Handler": "ops.review", "Capabilities": ["Read"],
      "Input": "Application", "Output": "Decision", "Next": "Record"
    },
    "Record": {"Type": "Succeed", "Input": "Decision"},
    "Refuse": {"Type": "Fail", "Input": "Application", "Error": "R.reason"}
  }
}
```

In `src/workflows/permit/`, add `mod rules;` to `mod.rs` and
`pub const OVER_CAPACITY: Error = 1;` beside the `Error` alias in
`memory/v1.rs`. Create `rules.rs` alongside `operations.rs`.

```rust
use super::memory::current::{Application, Decision, Error, OVER_CAPACITY};

pub fn express(input: &Application) -> Option<Decision> {
    (input.expected_guests <= 50 && input.hours <= 2).then_some(Decision {
        requires_staffing: false,
        requires_plan: false,
    })
}

pub fn standard(input: &Application) -> Option<Application> {
    (input.expected_guests <= 500).then_some(*input)
}

pub fn otherwise(input: &Application) -> Option<Application> {
    Some(*input)
}

pub fn reason(_: &Application) -> Error {
    OVER_CAPACITY
}
```

Each selector takes `&Input` and returns `Option<NextPayload>`. The target
state's `Input` determines the payload type. Takt tries `Routes` in order,
skips `None` and takes the first `Some`. Express permits reach `Succeed`
with a `Decision` even though `standard` would also match.

Keep the unconditional `otherwise` last. If every selector returns `None`,
the generated code panics. Here `Fail` calls `reason` with the remaining
application and records the error as `Failure::App`.

In `src/lib.rs`, add `OverCapacity` to `SubmitError`. In `submit`, raise the
last argument of `engine.send` from `2` to `3` so `Route → Review → Record`
can finish inline. Replace the snapshot check and trailing `Ok(Ok(id))`
inside `root::with` with this match. The inner error returns a normal refusal
to the client and commits the failed execution.

```rust
match engine.snapshot(id)?.map(|saved| saved.status) {
    Some(Status::Succeeded(Permit::Progress::Decision(_))) => Ok(Ok(id)),
    Some(Status::Failed(cdk_rsx_takt::Failure::App(Permit::OVER_CAPACITY))) => {
        Ok(Err(SubmitError::OverCapacity))
    }
    _ => Err(Error::InvalidInput("unexpected permit outcome")),
}
```

From `venue-desk/`, validate the graph with `check`. The starter's `build.rs`
regenerates bindings during `check-project` so Rust can check the selectors
and handler. Build the canister and updated Wire client together.

```sh
cdk-rsx takt check src/workflows/permit/permit.takt.json
cdk-rsx takt check-project
cdk-rsx build
```

Save this as `test/routes.mjs`. For two-hour events without a plan, the
50th guest still qualifies for the express route. Guest 51 triggers review.
The last two requests distinguish a workflow refusal from an invalid input
that never entered Takt.

```js
import assert from 'node:assert/strict';

export async function seed({baseline, call}) {
  const submit = expected_guests => call(baseline, 'submit', {
    expected_guests, hours: 2, plan_submitted: false,
  });
  for (const [guests, needsPlan] of [[50, false], [51, true], [500, true]]) {
    const {ok: id} = await submit(guests);
    assert.equal(typeof id, 'bigint');
    const decision = await call(baseline, 'decision', id);
    assert.equal(decision.some.requires_plan, needsPlan);
  }
  assert.equal((await submit(501)).err.tag, 'OverCapacity');
  assert.equal((await submit(1001)).err.tag, 'InvalidApplication');
}
```

With `POCKET_IC_BIN` set as in the generated README, run a fresh install.

```sh
npm ci --ignore-scripts --prefix test
cdk-rsx test --artifact artifacts/venue-desk.manifest.json \
  --scenario test/routes.mjs --output artifacts/routes.json
```

## Keep the inputs together

```text
src/workflows/local/
  local.takt.json
  mod.rs
  memory/{mod.rs,v1.rs}
  rules.rs
  operations.rs
```

Add `#[derive(cdk_rsx_takt::Progress)]` alongside the carrier's existing storage
derives in `memory/v1.rs`. Each stage is a tuple variant with exactly one payload:

```rust
#[derive(cdk_rsx_takt::Progress)]
pub enum Progress {
    Request(Request),
    Reply(Reply),
}
```

The derive adds compile-time payload metadata and preserves the enum's layout
and discriminants. Keep the complete engine-specific storage declarations,
`PayloadContract` implementations and payload bounds in the handwritten version.
See the [Nyxus example](../../../../benches/rrt/canister/src/workflows/parallel/memory/v1.rs).
`memory/mod.rs` selects `pub mod v1; pub use v1 as current;` for current consumers.
JSON selects the concrete version containing the enum and its derive metadata.

A graph lists stage names and declares operation ports directly:

```json
{
  "FormatVersion": 1,
  "Workflow": {"Id": "local", "Version": 1},
  "Modules": {"M": "./memory/v1", "R": "./Rules", "O": "./Operations"},
  "Types": {"Memory": "M.Memory", "Data": "M.Progress", "Error": "M.Error", "Operations": "O.Operations"},
  "Progress": ["Request", "Reply"],
  "StartAt": "Run",
  "States": {
    "Run": {"Type": "Local", "Operation": "ops.run", "Input": "Request", "Output": "Reply", "Capabilities": ["Read"], "Next": "Done"},
    "Done": {"Type": "Succeed", "Input": "Reply"}
  }
}
```

Generated ports project the payload types from the selected enum; the compiler
checks that JSON lists exactly its stages. Implement `generated::Bindings` on
the application's Operations value. `Types.Operations` checks the declared name;
the concrete `Ops` used with `generated::Workflow` is checked through that trait.
Pure predicates and mappings belong in Rules, and individual effects belong in
Operations. The graph owns their sequence, retries and recovery.

For a `Local` node, `"Operation": "ops.run"` binds a `LocalOperation`
adapter returned by the generated `Bindings` method. The generator calls its
`run(context, value)`. `"Handler": "ops.run"` calls the bound handler
directly with the context and borrowed stage value. Both return
`Known<Output, Error>`. Choose the JSON form that matches your implementation.
[Installed local handler](../../../../tests/canisters/rrt-pending-local-probe/src/flow/flow.takt.json)

For a `Remote` node with a declarative `"Call"` recipe, `Call.Request` receives
the borrowed stage input and `Call.Reply` receives that input and the decoded
peer reply. Neither receives `&Context`. When an outbound request must include
Takt's deterministic operation key (`context.key`), attempt number, or clock
(`context.now`), use `"Operation"` with a `RemoteOperation` implementation.

`Catch` routes only typed application errors (`Failure::App(Error)`).
`Failure::Timeout` and `Failure::Unknown` can match `Retry`, but never enter
`Catch`. When a matching retry cannot run, `OnExhausted` chooses whether to
pause (`"Pause"`) or continue to failure handling (`"Fail"`). An unresolved
non-read-only effect blocks before that choice, even with `"Fail"`.

The generated `settings(settings)` helper applies `Storage.MaxDataBytes` and
`Storage.MaxErrorBytes` and preserves the caller's `settings.trace_events`
unless `"Tracing"` is set explicitly in the JSON (`true` ensures at least 128
events; `false` configures 0). At admission, a saved namespace tracing override
still takes precedence. Regenerating the same workflow does not resize trace
buffers for existing executions.

Give each parallel branch its own states and terminal paths. A branch can
contain a nested `Parallel`, whose branches have their own states. Reuse Rules
and Operations when branches need the same behavior. The generator rejects a
`Branches[].StartAt` that enters another branch's states.

## Register and include

In the application's `build.rs`:

```rust
use cdk_rsx_takt_generator::{build_workflows, workflow};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    build_workflows([workflow!("src/workflows/local/local.takt.json")])?;
    Ok(())
}
```

This build-only macro embeds the JSON with `include_str!`, so Cargo tracks its
contents. It infers `crate::workflows::local` from the document's parent path.
Relative module segments become Rust module names: `./memory/v1` selects
`crate::workflows::local::memory::v1`, `./Rules` selects `::rules`, and
`./Operations` selects `::operations`. Parent-relative paths are supported;
paths escaping the crate are rejected. Use `.scope("crate::jobs::local")` for
other layouts and `.module("Api", "crate::api")` to override a declared alias.

In `src/workflows/local/mod.rs`, the runtime macro supplies the generated module:

```rust
pub mod memory;
pub mod operations;
pub mod rules;
cdk_rsx_takt::workflow!("local");
```

`build_workflows` checks all graphs, bindings and output-name collisions before
replacing generated files in `OUT_DIR`. Keep generated Rust, source maps and
source descriptors under generator control. The [Chat build script](../../../../tests/canisters/rrt-chat/build.rs)
and [Fourcans registration](../../../../benches/rrt/canister/src/workflows/build.rs) show
single-graph and batch setup.

## Return typed admission refusals

`EngineView::send` returns a nested `Outcome`. Its inner `Problem::Busy`
means the workflow owner or the shared runtime has reached its pending
execution limit. `Problem::PayloadTooLarge` means the input exceeds the
configured data limit. Both checks run before the engine assigns an execution ID.
Expose these outcomes in the endpoint's Wire error type so callers can handle
them as ordinary replies.

For a purchase, validate the buyer and the listing first. Then admit the
workflow and reserve the lot in the same synchronous write scope. Use zero
inline steps when the workflow needs the reservation in place at its first
step.

```rust
use cdk_rsx_takt::{Error, Problem};

let execution = match engine.send(definition, input, now, 0)? {
    Ok(execution) => execution,
    Err(Problem::Busy) => return Ok(Err(PurchaseError::Busy)),
    Err(Problem::PayloadTooLarge) => return Ok(Err(PurchaseError::PayloadTooLarge)),
    Err(_) => return Err(Error::InvalidInput("unexpected workflow admission outcome")),
};
reserve(execution)?;
Ok(Ok(execution))
```

Keep outer engine and Store errors on the endpoint's trap path so the IC can
roll back failed writes. Fill the owner in a local test and check that a busy
reply leaves the lot available. Free one slot and retry through the same
client. [Admission implementation](../src/engine.rs)

## Check and scaffold

From the application's directory, use its resolved generator through the
[CDK RSX CLI](../../cdk-rsx/docs/consumer.md):

```sh
cdk-rsx takt check src/workflows/local/local.takt.json
cdk-rsx takt check-project
```

`check` validates JSON syntax, schema, references and graph structure.
`check-project` runs native `cargo check`, including registered generation and
Rust binding checks. It maps generated-code diagnostics to the original JSON
file, line, column and pointer. `cdk-rsx build` also shows those locations for a
failed build when the selected generator supports diagnostic formatting.
Handwritten Rust diagnostics keep their source locations. In a workspace, use
`--manifest-path` or `--package` to select the canister. Use the same feature
flags as `cdk-rsx build`.

Write a new graph first, then draft its missing source files:

```sh
cdk-rsx takt scaffold src/workflows/notify/notify.takt.json
```

Scaffolding writes beside that document and keeps every existing file. It drafts
module declarations, Rules imports and typed Operations method stubs. The
selected `memory/vN.rs` starts with an authoring `compile_error!`; write its
complete schema yourself. Required adapter types and participant contracts also
remain explicit authoring work. If the graph lives outside the selected crate's
`src/` tree, pass its module path with `--scope crate::workflows::notify`.

Compilation checks names, carrier coverage and typed connections. Custom size
estimators must still be pure and truthful; type checking does not prove those
properties. Build and recovery tests remain necessary for behavior and durable
effects. Keep workflow definition versions, memory versions and the library's
memory version separate. [Workflow evolution](evolution.md)
