# Schedule a local wait

The venue starter completes work inside `submit`. To delay review by one
minute, persist the pending application and give the Takt driver a turn
after its deadline. This recipe describes a fresh prototype. An installed
workflow needs a [supported evolution plan](evolution.md).

## Run the complete example

Start in an empty directory with the CLI from the same SDK release. Set `POCKET_IC_BIN`
to a local PocketIC executable and use Node.js 24 or newer. The
[example patch](timed-wait.patch) changes a fresh venue starter and its
test. It adds owners to the root, so keep it separate from installed apps.
The second starter supplies a peerless Reactor host. Only the venue is built.

```sh
cdk-rsx new venue --example takt
cdk-rsx new host --example rechain
cd venue
cp ../host/src/runtime.rs src/
patch -p1 < "$(cdk-rsx docs cdk-rsx-takt docs/timed-wait.patch)"
cdk-rsx takt check-project
npm ci --ignore-scripts --prefix test
cdk-rsx build
manifest=artifacts/venue.manifest.json
cdk-rsx verify "$manifest"
cdk-rsx upgrade rehearse --baseline "$manifest" --candidate "$manifest" \
  --scenario test/rehearse.mjs --output artifacts/waits.json
```

The test fills eight waiting slots, expects `Busy` for the ninth application,
then lets the driver schedule every deadline. After KEEP it checks each
execution ID, definition version and exact deadline, advances local time,
reads the decisions and completes a fresh submission. See `src/root/mod.rs`
for both lifecycle hooks and `src/workflows/permit/memory/v1.rs` for the
source contract. The following sections explain the changes already applied.

## Define the deadline

In the starter's `permit.takt.json`, add `"R": "./Rules"` to `Modules`,
set `StartAt` to `Hold` and add this entry to `States`. Keep `Review` and
`Record` unchanged.

```json
{
  "Hold": {
    "Type": "Wait", "Input": "Application", "Delay": "R.window", "Next": "Review"
  }
}
```

In the permit module declare `mod rules;`. In its `rules.rs` define

```rust
use super::memory::current::Application;

pub fn window(_: &Application) -> cdk_rsx_takt::Delay {
    cdk_rsx_takt::Delay::Millis(60_000)
}
```

The delay function borrows the input. The next state receives that same
payload. For an absolute deadline use `Delay::Until(timestamp_ns)` with
IC time in **nanoseconds**. A `Wait` has no handler or capability list.

## Give the workflow a driver

The graph alone cannot wake a canister. Keep the starter's Takt runtime
and engine owners and attach two more children in the root memory version.

| Child type in `cdk_rsx_reactor::memory::v1` | Constructor in `cdk_rsx_reactor::memory` |
| --- | --- |
| `RuntimeMemory` | `new_runtime(scope, canister_id, reader_version)` |
| `ReactorMemory` | `new(scope, settings)` |

Use the real canister ID on Wasm. Keep reader version, workflow namespace
and scheduler settings consistent between construction and binding.
After binding, the driver needs a definition for each Store frame. For
the starter's stateless `Operations`, this factory can live in `operations.rs`.

```rust
pub struct Factory;

impl cdk_rsx_takt::DefinitionFactory for Factory {
    type Data = super::memory::current::Progress;
    type Error = super::memory::current::Error;
    type View<'a, 's> = super::generated::Workflow<Operations> where 's: 'a;

    fn view<'a, 's>(&'a self, _: &'a cdk_rsx_store::Scope<'s>) -> Self::View<'a, 's> {
        super::generated::Workflow::new(Operations)
    }
}
```

For an operation that needs a service, put its `Rc<Service>` in the
factory. Construct `Operations(self.0.view(scope))` in `view`, with
`type View<'a, 's> = generated::Workflow<Operations<'a, 's>> where 's: 'a;`.
The driver retains the factory. The service view lives only in the frame.
Update both construction sites. For a private funds service held in an
`Rc`, pass `Factory(funds.clone())` as the third argument to
`driver::attach`. At admission, build
`generated::Workflow::new(Operations(app.funds()))` inside the current
write scope. On a later turn the factory borrows a fresh funds view.
To [call a thunk](authoring.md#call-a-thunk-from-a-local-step) after the
wait, build its service views from that frame and recheck the original
request against current state. Test an intervening update before the
deadline and verify both the decision and any resulting record.

Use this order on install and restore.

1. In a read frame create one `Scheduler::new(settings.scheduler)?`. Pass
   a clone to `cdk_rsx_reactor::Runtime::bind(scope, runtime_ref, canister_id,
   reader_version, scheduler.clone())`. Bind `Reactor::bind(scope, reactor_ref,
   settings, transport_runtime)`. Give the **same scheduler** to
   `cdk_rsx_takt::Runtime::bind` and bind the engine as in the starter.
2. Leave the frame. Use `Rc` handles for the engine and Reactor. Attach
   `cdk_rsx_takt::driver::attach(actor.store().clone(), engine.clone(),
   Factory, reactor.clone(), |_| 1)?`. The last argument maps send failures
   to an application error. Reserve a meaningful code for that purpose.
3. If preserving waits, validate the restored runtime as described below.
   On Wasm, arm `cdk_rsx_reactor::ic::start(actor.store().clone(),
   Rc::new(LocalHistory), reactor.runtime_handle())` once after all drivers
   are bound. The Rechain starter ships a complete peerless host and the
   self-only `reactor_turn` endpoint. Generate it in a separate directory
   with `cdk-rsx new host-example --example rechain` and see
   `host-example/src/runtime.rs`. Keep that endpoint private to the
   canister. An app with peer routes needs its own transport host.
4. In `submit`, use `engine.send(&workflow, input, cdk_rsx::api::time(), 0)`
   to enqueue the work. Keep the admission error handling. Return the ID on
   admission and remove the starter's immediate-success assertion. The
   first execution ID may be zero. In a query use `engine.status(id, now)?`
   and inspect `saved.nodes.iter().find_map(|node| node.wake_at)` while
   `saved.status` is `Status::Running`. Queued work may have no deadline yet.

## Publish a recorded decision after a wait

Take a grant vote that closes at a deadline. Use the driver above with
the [local thunk](authoring.md#call-a-thunk-from-a-local-step). Bind one
shared scheduler, the engine and the full `Reactor` service. Bind the
ballots, treasury and Rechain services once. Keep their `Rc` handles in
the app's `#[service]` fields. Give the factory clones of the same handles.
Inside `DefinitionFactory::view`, construct the generated workflow for
the current scope.

```rust,ignore
generated::Workflow::new(Operations {
    ballots: self.ballots.view(scope),
    treasury: self.treasury.view(scope),
    history: self.history.view(scope),
})
```

In the root, after binding and leaving the read scope, connect the
driver and the two Wasm services. This example uses `grants` for the
engine, `Grant::NO_TRANSPORT` for the app's reserved error code and
the Rechain starter's peerless host.

```rust,ignore
let store = actor.store().clone();
cdk_rsx_takt::driver::attach(
    store.clone(), grants.clone(),
    Factory {
        ballots: ballots.clone(),
        treasury: treasury.clone(),
        history: history.clone(),
    },
    reactor.clone(), |_| Grant::NO_TRANSPORT,
)?;
let app = App::new(actor, grants, ballots, treasury, history, reactor);
#[cfg(target_family = "wasm")]
{
    let runtime = app.reactor.runtime_handle();
    cdk_rsx_reactor::ic::start(store, Rc::new(crate::runtime::LocalHistory), runtime.clone());
    app.read(|view| {
        cdk_rsx_rechain::ic::start(view.history(), runtime.scheduler.clone());
        Ok(())
    })?;
}
```

Run the same binding on restore, validating retained waits before arming
timers. At shutdown check that Reactor has drained, stop Rechain and
Reactor, shut down the Takt runtime and stop the shared scheduler once.

On wake, the thunk reads the votes again. The treasury reducer checks
the grant identity and funds at dispatch. Test two approved grants that
together exceed the budget. A refused grant can have a saved workflow
result with no payout record. Start a new execution for the paid grant
and check that the treasury refuses a second payment even with funds
and space still available.

## Test one deadline across KEEP

The default shutdown requires a drain. For pending local work, pin
`LOCAL_UPGRADE_SOURCE` in `generated::Bindings` and the owning memory,
including the graph, rules, operations and settings. Follow the
[local upgrade checks](evolution.md#choose-the-supported-keep-boundary)
from the first supported image. Check Reactor is drained and call
`check_local_upgrade` on the bound Takt runtime. At shutdown stop the
Reactor IC controller, call `suspend_local_work` in a write scope and shut
down the shared scheduler. Keep the other owners' teardown checks.

Run `cdk-rsx takt check-project`, build and use a local KEEP scenario.
In `seed`, tick until a status query returns a deadline, with a bounded
number of attempts. Save the ID, version and deadline. Pause dispatch and
drain physical callbacks. In `verify`, read all three through the old
client before advancing time. For a deadline still in the future, use
PocketIC's **millisecond** clock.

```js
const dueMs = Number((deadlineNs + 999_999n) / 1_000_000n);
const remaining = dueMs - Math.floor(await pic.getTime());
assert.ok(remaining > 0);
await pic.advanceTime(remaining);
await pic.tick();
```

PocketIC can return fractional milliseconds. Round the clock down and
the deadline up to whole milliseconds before advancing. Preserve the
original nanosecond value for equality checks across KEEP.

Use the host clock to drive the test. Its JavaScript `Number` can lose
nanoseconds even when it prints an integer. To check an exact delay, read
the start and deadline as `bigint` values from the canister. For a relative
wait, use the time when Takt entered the wait. Queued work can enter later
than admission. Check the handler's observed time against that deadline.

Also test cancellation and reuse. Reserve 40 units, cancel, then reserve
the same 40 units under a new ID with a later deadline. Let the old task
run. Verify it ran, the new ID still owns the 40 units and the release
count did not change. Check one release at the new expiry. A stale release
can preserve the total balance while freeing the wrong reservation.

Bound the subsequent polling loop too. Assert completion once under the
original ID, check the business effect and submit fresh work. On a
rejection replay, confirm the prior pause survived and resume manually.
