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

From the app directory, inspect the declared steps before implementing
a change. Run `cdk-rsx takt view src/workflows/permit/permit.takt.json
--guide workflow-guide.json --focus Review --output /tmp/permit.html`
with a fresh output path. Update the explanations when the workflow changes.
Select a state to see routes and bindings. The [interactive view](../../cdk-rsx/docs/consumer.md#show-workflows-and-profiles-in-chat)
can also show matched checkpoints when an installed trace is available.

Follow the generated README to check the workflow, build Wasm and rehearse a
populated KEEP in local PocketIC. The app binds a typed root and service with
the same Takt error type and uses `fn install(_: ())` for a unit constructor.
Its retained progress uses explicit tags and `arbitrary_self_types_pointers`
with the pinned compiler. The graph reviews applications in the submitting
update and keeps the resulting decisions in the workflow owner. The state
named `Record` is a Takt `Succeed` node. To publish an action through
Rechain, [call a thunk from a local step](#call-a-thunk-from-a-local-step).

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
to the client and commits the failed execution. This starter traps if
work remains. When [sharing a scheduler with Rechain](#call-a-thunk-from-a-local-step),
let a driver continue admitted work instead.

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

The optional [dispatch recipe](#use-the-dispatch-recipe) also compiles to a
local step. Choose one binding per state.

If a control step repacks a value that exceeds the saved bound, the lane
fails with `Failure::Capacity`. This includes the successor input saved by
a Wait and the merged value from a Parallel. No task needs reconciliation.

**Recover a Local result.** Test the largest successful result and the
largest error against the saved payload limits. An action can commit
before Takt detects an oversized result. Takt retains the attempt's
continuation and blocks with `StorageLimit`. The current result is
unknown. Manual retry is refused, including for an idempotent operation.

1. Authenticate the operator and match the operation key to a durable
   business record. Check the original effect and any child binding.
2. If the record establishes success, construct the precise progress
   variant and value expected by the successor or terminal result.
   `resolve` checks the key and size. The application must validate
   the meaning. Drive the same execution. Takt consumes the supplied
   value and follows the saved `Next` without rerunning the action.
   A task without `Next` completes its lane.
3. Use a resolved error only with evidence for that outcome. It cannot
   reverse a committed write and can trigger a configured retry or catch.
   Protect retries against duplicate effects. If evidence is insufficient,
   keep the task blocked and investigate.

For applications installed before this fix, follow the
[predecessor recovery guidance](evolution.md#inspect-an-older-storage-limit-block).

For `ScheduleWorkflow`, verify the child was enqueued before supplying
success. Resolving the parent cannot create a missing child. A notice
that arrived while the parent was blocked can still be retained at
the coordinator. Once the matching `AwaitEvent` is registered, an
authorized recovery handler can call `CoordinatorView::resume_for_visit`
with that waiting visit's full key and the current time. Use the waiting
key, which differs from the original scheduling key. This scans outstanding
bindings, returns false for a missing binding and rejects ambiguous matches.
If you already have the exact address ID, use `CoordinatorView::resume`.
Both methods queue a delivery check. Verify acceptance against the original
producer and visit before declaring recovery complete.

For a [remote step](#resume-after-a-peer-call) with a declarative `"Call"`
recipe, `Call.Request` receives the borrowed stage input and `Call.Reply`
receives that input and the decoded peer reply. To prepare a saved request
using Takt's operation key (`context.key`) or clock (`context.now`), use
`"Operation"` with a `RemoteOperation` implementation. Its `prepare` runs
before the first launch, with `context.attempt == 0`. The first call uses
attempt 1. Retries reuse the exact saved request and skip preparation.
For several awaits inside one task, use an [async handler](#run-an-async-remote-handler).

**Bound remote preparation.** Keep the route within 128 bytes, the encoded
arguments within 65,536 bytes and the input plus complete request envelope
within `max_data_bytes`. If a request cannot be saved, Takt sends nothing
and fails the step with `Failure::Capacity`. No attempt starts. A failed
branch still waits for the other branches at the join. The pending slot
becomes available when the execution finishes. Check the execution's
status even when `send` returned an ID. Earlier writes can still commit.

Preparation can instead return an immediate reply. If its data or error
exceeds the saved limit, attempt 1 blocks with `StorageLimit` and keeps its
continuation. No peer call starts and Takt refuses manual retry. As for
a Local result, establish what happened before supplying a fitting
resolution. Starting a new execution could duplicate an effect.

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

## Call a thunk from a local step

An endpoint or a Takt handler can call the same synchronous application
method, often called a thunk. Give it scoped service views. It can read
selectors across owners, choose a business action and call the service
authorized to dispatch it. Each reducer sees only the action and its own
memory. Keep the workflow engine, peer calls and selectors of other owners
out of the reducers.

Consider a controller issuing numbered permits to close Pier Road. This
example combines parts of two fresh starters. Use the road register's
`notices` and `history` modules from `cdk-rsx new road --example rechain`.
Use the venue starter's `permit` graph and registration with the following
changes. These excerpts show the handler and call site. The app supplies
one root, the dependencies from both manifests and the owner bindings.

* Keep the `Application` and `Decision` variants of `Progress`. Replace
  their two payload structs with `pub type Application = u64;` for the
  permit number and `pub type Decision = u64;` for the block index.
  Keep the starter's `Error = u32` and update endpoint types accordingly.
* Keep `Review` as a `Local` state with `"Handler": "ops.review"`.
  Set `"Capabilities": ["Read", "Dispatch"]`. Listing a capability
  describes the step. The app must still authorize the caller.
* Keep the road starter's notices, history and Reactor runtime. Add
  separate slots for the Takt runtime, permit engine and Reactor's
  `ReactorMemory`. The [driver recipe](timed-wait.md#give-the-workflow-a-driver)
  shows how to create that last child. Keep this graph's two states.

On install and restore, bind the three services to one scheduler. In
the road starter's `bind`, keep `runtime` for Reactor's runtime.

```rust
let runtime_ref = children.runtime.reference(scope)?.ok_or(Error::NotFound)?;
let reactor_ref = children.reactor.reference(scope)?.ok_or(Error::NotFound)?;
let takt_ref = children.takt.reference(scope)?.ok_or(Error::NotFound)?;
let settings = cdk_rsx_reactor::Settings::default();
let scheduler = Scheduler::new(settings.scheduler)?;
let runtime = cdk_rsx_reactor::Runtime::bind(
    scope, runtime_ref, source, READER_VERSION, scheduler,
)?;
let reactor = cdk_rsx_reactor::Reactor::bind(scope, reactor_ref, settings, runtime.clone())?;
let takt = cdk_rsx_takt::Runtime::bind(takt_ref, Default::default(), runtime.scheduler.clone())?;
```

Pass `takt` as the last argument to the venue starter's `PermitEngine::bind`.
After leaving the read frame, call `cdk_rsx_takt::driver::attach` before
starting Reactor and Rechain. Follow the [recorded decision example](timed-wait.md#publish-a-recorded-decision-after-a-wait)
with `Rc` handles for the permit engine, notices, history and Reactor.
The `DefinitionFactory` builds fresh `Operations` from `self.notices.view(scope)`
and `self.history.view(scope)` on each turn. Keep the road starter's
guarded `reactor_turn` endpoint. Check that both runtimes have drained
before stopping the shared scheduler once at shutdown.

In `src/workflows/permit/operations.rs`, the generated handler delegates
to `issue`. The selectors return owned values so neither read loan
survives into publication.

```rust
use super::{generated::Bindings, memory::current::{Application, Decision, Error}};
use crate::{history::{CHAIN, ClosureNotice}, notices};
use cdk_rsx_rechain::DispatchError;
use cdk_rsx_store::Scope;
use cdk_rsx_takt::{Context, Known};

pub struct Operations<'a, 's> {
    pub(crate) notices: notices::View<'a, Scope<'s>>,
    pub(crate) history: cdk_rsx_rechain::View<'a, Scope<'s>>,
}

impl Bindings for Operations<'_, '_> {
    fn review(&self, _: &Context, input: &Application) -> Known<Decision, Error> {
        self.issue(*input).expect("road permit storage failure")
    }
}

impl Operations<'_, '_> {
    fn issue(&self, number: u64) -> cdk_rsx_takt::Result<Known<Decision, Error>> {
        let last = self.notices.last_number()?;
        let chain = self.history.stats(CHAIN)?.expect("installed chain");
        if !chain.recorded || number <= last {
            return Ok(Known::Err(1));
        }
        let action = ClosureNotice {
            number,
            road: "Pier Road".into(),
            reason: "Repairs".into(),
        };
        Ok(match self.notices.publish(self.history, &action)? {
            Ok(block) => Known::Ok(block),
            Err(DispatchError::App(_)) => Known::Err(2),
            Err(DispatchError::Rechain(_)) => Known::Err(3),
        })
    }
}
```

In the authorized update's existing `root::with` frame, replace the
stateless workflow construction. Keep the [admission checks](#return-typed-admission-refusals).

```rust
let workflow = generated::Workflow::new(Operations {
    notices: app.notices(),
    history: app.history(),
});
let input = Permit::Progress::Application(number);
let admission = app.permits().send(&workflow, input, cdk_rsx::api::time(), 2)?;
```

The `2` allows at most two inline steps. Reactor can yield before `Review`
starts to check higher-priority work such as Rechain certification.
`Ok(id)` means Takt admitted the execution. Return that ID even if the
review already failed. Remove the starter's immediate-success check.
`Problem::Busy` refuses admission and yields no ID.

`send` queues remaining work and notifies the scheduler through the
attached Takt driver. Reactor's IC controller uses a timer to continue
the execution. A status query alone cannot run it. Query
`app.permits().status(id, now)?` and distinguish `Status::Running` from
`Status::Failed(Failure::App(code))` and
`Status::Succeeded(Permit::Progress::Decision(block))`. The execution ID
and the Rechain block index are independent.

On a fresh chain, submit numbers 7, 7 and 8 in sequence. After each
admission, tick PocketIC and poll the ID with a bounded wait for a terminal
result. Expect block 0, application error 1 with no new block, then block 1.
Check the original action in each block. Test full history separately.

To observe queued work reliably in a local test, use zero inline steps
and [pause dispatch](../../cdk-rsx/docs/dispatch.md) before submitting.
Check for `Status::Running`, resume dispatch and poll the same ID.
Reactor wakes the driver. Takt's `engine.resume` is for eligible blocked
tasks, so leave a queued review to the driver.

The register's `notices.publish` checks the serial again in its own reducer.
It wraps its private Store reducer with `recorded::<RoadClosures, _>` and
submits the action. The same wrapper accepts an entire nested reducer tree.
Rechain stores the action in the chain's record format. The prepared Store
writes are transient. Replay uses the recorded inputs and reducer rules
without running the thunk or sending a peer request. A private operation
that needs no history can use Store's `reducer::dispatch` inside its owner.
Keep that path away from state reconstructed by replay.

### Handle a refusal and a trap separately

`Known::Err` is a workflow outcome. Takt can retry or catch it. Returning
it does not undo a successful dispatch. Put changes that must succeed
together in one Store tree under one dispatch. Propagate infrastructure
errors to a trap, as `expect` does above. A trap rolls back the current
message's writes, including an append in that message. It cannot reverse
an earlier message or a peer's effect.

Bound both result variants before issuing an effect. Takt checks a
`Local` result's size **after** the handler runs. An oversized result
can leave the action committed and the task blocked with `StorageLimit`.
Manual retry is unsafe. Check the original operation's receipt before
resolving it. Test the largest result and the largest refusal.

### Use the Dispatch recipe

For a step that just builds and submits one action, the generator can
perform the result mapping. Replace `Handler` with a `Dispatch` object.
For example, with `I` bound to an app module that exports `Action`,
use these fields inside the local state.

```json
{
  "Dispatch": {
    "ActionType": "I.Action",
    "Plan": "ops.plan",
    "Submit": "ops.submit",
    "Error": "ops.dispatch_error"
  }
}
```

`plan(&Context, &Input)` returns `DispatchPlan<Action, Output, Error>`.
`Done` and `Reject` skip submission. `Dispatch { action, on_success }`
passes the action to the app's `submit` and the accepted block index to
`on_success`. For state ID 0, for example, implement
`type DispatchError0 = cdk_rsx_rechain::DispatchError<Refusal>;`
on the bindings. The submit method returns
`cdk_rsx_takt::Result<std::result::Result<u64, Self::DispatchError0>>`.
Use the numeric suffix generated for your state. The generated
code traps on an outer error and calls `dispatch_error` for an inner
refusal. This transient Takt plan selects an action. Store prepares
private writes only inside the subsequent dispatch.

## Resume after a peer call

Use a `Remote` state for the peer operation and a following `Local` state
for the next business decision. Supply scoped operations through the
[definition factory](timed-wait.md#give-the-workflow-a-driver). Do not
reenter `root::with` inside the handler. Keep only owned data across the
wait. On resume, check the operation identity and any version, authority
or balance that could have changed. A delayed result can arrive after
another action, even when the original request succeeded.

* Bind the authenticated principal, business key and intended parameters
  at admission. A new execution can carry the same business request.
  Neither the attempt number nor a fresh execution ID deduplicates it.
* Preserve the destination and exact saved request bytes. A logical
  timeout leaves physical calls outstanding until they retire. An
  undecodable reply can hide a committed peer effect. Report
  `Reply::Unknown` and use `Safety::Reconcile` for mutations that lack
  a safe replay contract. A later refusal alone cannot settle an earlier
  unknown result.
* Keep the reply mapper pure. While the task still exists,
  [`receive`](../src/engine.rs) can run the mapper for an older attempt
  before deciding that its result loses. Writes or nested admissions by
  the mapper can survive that decision. Decode and validate the reply
  there, then apply the business change in the following `Local` state.
  Test a second successful attempt followed by the first callback both
  before and after the workflow consumes the winning result.
* Use `Safety::Idempotent` only when the receiver enforces the contract.
  For bounded retention, bind an immutable expiry into the transaction.
  Retain the receipt while the request can still be accepted and check
  expiry at the receiver before a fresh effect, including delayed
  delivery after eviction. A sender's `safe_until` limits new attempts.
  It cannot recall requests in transit.
* Takt checks an idempotent task's `safe_until` before running the step
  and again before dispatch. At or after that time, a task with zero
  attempts fails with `Failure::Timeout` even with `OnExhausted: Pause`.
  No Local operation, asynchronous handler or peer call starts. Request
  preparation may already have run. Keep preparation free of effects and
  handle earlier reservations explicitly. After an attempt has started,
  expiry prevents another launch and preserves any uncertainty about
  the original effect. Reconcile against business records. A known error
  follows the same exhaustion policy even if a scheduled retry runs late.
  After expiry, resolving a paused attempt with an error goes to failure
  handling. The same attempt cannot be resolved twice.
* In a local rehearsal, interleave a second action during the wait,
  lose or corrupt the first reply and deliver a duplicate late. Check
  each canister's state, the saved execution, the number of effects and
  the original recorded actions. Verify recovery with a fresh request.

### Match a native Call to a Wire endpoint

For a fixed-slot update `fn quote(order: Order) -> Quote`, declare both
Wire tuples in `rules.rs`. The generated native `Call` encodes `args` and
decodes `ReplyType` directly. Each tuple has one slot here. The workflow
output is the `Quote` inside the reply.

```rust
use cdk_rsx_takt::{Endpoint, MethodKind, RemotePlan, Reply};

pub type QuoteArgs = (Order,);
pub type QuoteReply = (Quote,);
pub struct Venue;
impl Venue {
    #[allow(non_upper_case_globals)]
    pub const quote: Endpoint<QuoteArgs, QuoteReply> =
        Endpoint::new("quote", MethodKind::Update);
}

pub fn request(book: &Book) -> RemotePlan<QuoteArgs, Quote, Error> {
    RemotePlan::Call { canister: book.venue, args: (book.order.clone(),) }
}
pub fn accept(book: &Book, (quote,): QuoteReply) -> Reply<Quote, Error> {
    if quote.order != book.order { return Reply::Unknown; }
    Reply::Ok(quote)
}
```

In the `Remote` state with input `Book` and output `Quote`, set `Call` to
the following object. Bind `R` to `./Rules` and declare the participant
`Contract` on the state. Check the request bytes against the generated
client's `quote.encodeRequest([order])` and exercise a real peer reply.
A decode failure returns `Reply::Unknown` before `accept` runs.

```json
{
  "Interface": "R.Venue", "Method": "quote",
  "RequestType": "R.QuoteArgs", "ReplyType": "R.QuoteReply",
  "Request": "R.request", "Reply": "R.accept"
}
```

### Run an async Remote handler

Suppose `Reserve` holds funds and produces a `Reserved(Order)` stage.
Poll five distinct witnesses for read-only risk decisions, then let a
`Local` state check the hold before crediting the borrower.

```json
{
  "Type": "Remote", "Handler": "ops.poll", "Contract": "R.WITNESSES",
  "Input": "Reserved", "Output": "Tally", "TimeoutMillis": 60000,
  "Next": "Settle"
}
```

In `rules.rs`, declare the contract for the whole handler. Use this
contract only when every peer operation is read-only.

```rust
use cdk_rsx_takt::{Evidence, ParticipantContract, Safety};

pub const WITNESSES: ParticipantContract = ParticipantContract {
    id: "treasury.risk.v1",
    safety: Safety::ReadOnly,
    evidence: Evidence::ReadOnly,
};
```

Implement `poll` in `generated::Bindings` on the scoped `Operations`.
The method takes an owned `Context` and stage payload. Read the five
configured principals in the current scope. Return a `'static` future
that owns its inputs. Keep `self`, views, loans and guards out of it.
Here `risk(order: Order) -> Vote` echoes the order and signer.

```rust
fn poll(
    &self,
    context: cdk_rsx_takt::Context,
    order: Order,
) -> impl std::future::Future<Output = cdk_rsx_takt::Reply<Tally, Error>> + 'static {
    let peers = self.desk.roster().expect("witness roster");
    async move {
        let mut yes = 0u8;
        for peer in peers {
            let vote = cdk_rsx::call::Call::bounded_wait(peer, "risk")
                .change_timeout(context.call_timeout_millis.div_ceil(1000).max(1))
                .with_arg(&order)
                .await.ok().and_then(|reply| reply.wire::<Vote>().ok());
            if vote.is_some_and(|v| v.signer == peer && v.order == order && v.yes) {
                yes += 1;
            }
        }
        cdk_rsx_takt::Reply::Ok(Tally { order, yes })
    }
}
```

Reject duplicate principals when configuring the roster. A missing or
invalid vote contributes nothing. In `Settle`, require three approvals
and recheck the exact hold, borrower, authority epoch and expiry in the
fresh write scope. Test revoking and restoring permission during polling.
The epoch must still invalidate the old order.

The driver charges one physical slot for the handler until it exits.
`TimeoutMillis` limits the logical attempt. The future can keep running
after a timeout, and a retry starts another future. Takt retains the
stage input but does not save each call's bytes. For a mutation, preserve
the exact request and identity before sending and account for late effects.
If polling times out before `Settle`, give the owner a way to release an
expired hold exactly once. Check its identity even after a replacement.

Several same-subnet calls can finish in one PocketIC tick. To observe
`Phase::Calling`, a test can pause between reads using a bounded
`cdk_rsx_timers::set_timer` that wakes the handler future. The driver
uses `spawn_migratory`, so use the authenticated principal saved at
admission. The resuming message can have a different caller. For a
workflow deadline that must survive KEEP, use a [Takt Wait](timed-wait.md)
with the documented upgrade checks.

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
