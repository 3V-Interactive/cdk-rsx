# Pause outgoing dispatch for KEEP

Every SDK-generated typed root includes the bounded IC Wire update
`set_dispatch_paused(paused: bool) -> DispatchStatus`. Controllers invoke it
through the app's generated client. The method name is reserved on typed roots.
Ordinary app queries and local endpoints remain available while the canister
is Running.

Check that the installed baseline and its generated client expose the switch.
For an earlier baseline, follow the shutdown procedure that image supports.

1. Call `set_dispatch_paused(true)`. Repeating the call returns the current
   snapshot. Wait for both `pending_call_callbacks` and
   `pending_timer_callbacks` to reach zero. They count SDK dispatch still
   awaiting a callback, including calls whose local waiter has gone away.
   Previously submitted one-way messages can still reach their recipients.
2. Submit `install_code` in upgrade mode with
   `wasm_memory_persistence = keep` and run the old pre-upgrade hook.
   The old image checks executor quiescence and the app's owner-specific
   contracts. Existing remote calls can take time to retire. A logical
   timeout does not retire a physical callback.
3. The successful upgrade opens dispatch before the new root restores its
   services and timer registrations. If the upgrade fails, the IC restores
   the prior paused image. Call `set_dispatch_paused(false)` to abandon the
   upgrade and wake the existing queues.

[Generated lifecycle](../src/lib.rs) ·
[IC upgrade specification](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/#ic-method-install_code)

Pausing holds new SDK timer dispatch and Reactor turns. Takt and Reactor
preserve queued work and existing callbacks can still retire. The pause
keeps queued timer registrations in the same image. On KEEP, the root
rebuilds transient timers from durable state through its restore path.

Use Takt's exact-definition KEEP contract to retain supported executions.
Reactor can store inbound frames during the pause. In a workflow coordinated
through Reactor, a peer reply can be waiting in the old image with both SDK
callback counts at zero. The installed root still checks admitted transport
state. A root that opts into Takt's queued-reply KEEP can preserve a matching
reply in Reactor's accepted inbox and let the original workflow claim it after
restore. For a root that requires drained addressed work, resume dispatch and
settle that work before retrying KEEP. Follow the boundary implemented in the
installed image.
[Takt evolution](../../cdk-rsx-takt/docs/evolution.md) ·
[Reactor upgrade guidance](../../cdk-rsx-reactor/README.md#author-bounded-replies-and-events) ·
[Installed coordinated reply rehearsal](../../../../tests/canisters/rrt-chat/README.md#run-the-packaged-example)

A hand-written call through SDK `Call` returns `DispatchPaused` before
submitting anything to the IC. App code can use a durable queue when it
needs to preserve such an intent. Direct `ic0` calls outside SDK dispatch
are outside this switch and its callback counts.
[SDK call API](../src/call.rs)

In a local rehearsal, populate the installed baseline before pausing it.
Exercise manual resume, a failed KEEP that preserves the pause and retained
work, and a successful Running KEEP that resumes dispatch on its own.
[Installed dispatch pause fixture](../../../../tests/canisters/rrt-pending-local-probe/README.md#rehearse-the-dispatch-pause)
