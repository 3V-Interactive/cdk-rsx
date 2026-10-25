# Scoped callback and shutdown source audit

The committed libraries in integration `83d24c33` have no identified source
blocker in the reviewed paths. This is a source review, not an actual-IC callback
result. `sources.json` pins the exact inspected bytes. The previously recorded
native Takt and nested-memory fixture results retain their original scope.

## Frame boundaries

- Takt `driver.rs:142` runs `Host::step` in the scheduler's existing `Scope`.
  `WorkflowHost::step` creates the borrowed definition there and returns only an
  owned `CallTicket` or a `'static` handler future/finalizer. No capability,
  memory guard or borrowed definition is captured by those futures.
- Native dispatch (`driver.rs:157`) retains a ticket in `NativeGuard`, awaits
  the SDK call, then invokes `native_reply` through `callback` (`:65`). Immediate
  call failure follows the same path; it has no parent frame still active.
- A handler sink (`driver.rs:438`) and finalizer (`:464`) retain only Image,
  service handles, ticket and a transient first-reply flag. They open fresh
  callback frames. This preserves the existing handler contract: the handler
  invokes its sink while its future is polled, never during factory construction.
- Reactor `ic.rs:323` receives an owned `Exchange` containing an immutable packet
  and callback permit. Its future captures Image and host handles. After await,
  `ExchangeGuard::finish` (`:383`) opens the callback frame. Controller self-call
  continuation (`:242`) similarly holds no scope across await; `run_turn` closes
  its write frame before the self-call is created.
- Synchronous Reactor watches receive the current `Scope`; Takt wake callbacks
  queue transient targets only. They do not open another Image frame. Drivers,
  adapters and coordinator views propagate the current capability.

## Rejection, abort and late completion

NativeGuard's Drop reports `None` through `native_reply`, which publishes Unknown
and calls `physical_exit`. Normal completion clears the guard ticket only after
that callback succeeds. HandlerGuard's Drop calls its one finalizer; no sink
reply becomes Unknown, then `handler_exit` releases the physical handler. An
early sink reply does not release that physical slot while its future is live.

ExchangeGuard's Drop uses `finish(None)`. `finish_exchange` retains the original
queued frames, advances contact backoff, removes the in-flight peer and releases
the original permit. A successful acknowledgement removes only stored accepted
prefixes. The guard consumes its exchange only after finish succeeds. Exact saved
request bytes and deadlines are not rebuilt by any of these guard paths.

The actual `srrt-cdk/src/call.rs` callback/cleanup implementation (`:1016,1090`)
uses IC rollback before cleanup and cancels the originating task through the
executor's trap-recovery context. Guard destructors then run with old executable
code. The source ordering is coherent; the actual IC path must verify that these
fresh frames remain usable during cleanup, including rollback after a trap in
reply mapping. Native returned errors cannot establish that behavior.

## Full-drain old-code teardown

`static_canister!` pre_upgrade executes outside executor context. It first
requires SDK callbacks and executor tasks to drain, then invokes the host's
business/transport drain check and registered owner teardown. Timer/executor
backing release follows owner destruction. `finish_shutdown` rechecks SDK idle,
all registered roots and the real transient allocation count, then writes the
clean handoff word. Its successful continuation allocates nothing.

Takt runtime shutdown checks pending/logical/physical counts and its permit map.
Reactor checks in-flight transport, queued deliveries, subscription/recipient
indexes and watches;
the controller refuses pumping/continuing; scheduler shutdown refuses active
turns and callback permits. Owners detach registrations under RefCell borrows
and drop detached values afterward. Elapsed logical deadlines do not authorize
teardown of physical callbacks. Registered retained Rc aliases are dropped by
their explicit owner inventory; zero transient blocks alone is not an Rc census.

A follow-up screen covers frozen Fourcans `afe67614` Root/Flows/lib. Startup
runs outside an actor frame; all scheduler Host callbacks project RootView from
the supplied capability and reuse it through local dispatch, routing and child
admission. Factory views borrow the passed frame; their Rc<Flows> owners remain
transient. The three owning static roots are APP, Reactor controller and Rechain
publisher. Physical/semantic digest caches and profile counters contain inline
nonowning data. APP clearing detaches controllers, admissions and cleanup,
clears Takt/coordinator/transport registrations, breaks scheduler cycles outside
its borrow, then drops its local Root clone. SDK backing release follows before
the final inventory/count gate. No additional source blocker was found. The
already-frozen `ad1944fa` closure Result annotation is required for controller
compilation; it changes no lifecycle logic.

All 12 actual Fourcans native lib tests pass with the real composed root and
borrowed workflow harness. Native compilation does not cover cfg-Wasm startup
or establish actual callback/KEEP behavior; those remain separate IC gates.

## Focused actual-IC gate still required

The generic nested fixture proves retained aliases, old-code service cycles,
repeated KEEP and rejected-upgrade rollback. It does not exercise these actual
RRT callback guards. A narrow dedicated fixture should prove:

1. Native rejection and a trap while mapping a native callback preserve the
   saved identity/request/deadline; cleanup records uncertainty once and releases
   the physical slot once. A logical timeout while the handler remains live must
   continue to reject full-drain upgrade.
2. A custom handler that completes without a sink, and one whose callback traps,
   run their finalizer exactly once; an early reply still pins physical work
   until handler exit. No borrowed root frame remains active in cleanup.
3. A rejected or trapped Reactor exchange retains its queued bytes/sequence,
   removes the in-flight flag, releases its permit once, and retries the same
   prefix. Receiver business work stays deduplicated.
4. After those paths fully drain, repeated KEEP succeeds; a deliberately rejected
   new artifact restores old services, state and allocation accounting, and old
   callback/service entry remains usable.

The ownership lane was assigned that focused IC fixture. This review adds no
production async machinery, endpoint or benchmark protocol.
