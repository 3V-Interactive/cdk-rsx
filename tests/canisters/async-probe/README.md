# Async scope probe

A small SDK-only canister: `roundtrip(target, value)` records a saved counter,
ends its root frame, awaits the target's ordinary `echo` method, then records the
outcome in a fresh frame. `stats` exposes its durable counters. A missing target
or rejected response is returned as an error and counted; it does not reinterpret
or retry the call under a new identity.

`trap_after_increment` intentionally traps after a retained write, for actual IC
rollback checks. Native tests check the separate-frame state transitions and
service rebind; only actual Wasm/PocketIC can check exports, suspension and rollback.
This is an SDK lifecycle fixture, not a durable retry or delivery protocol.

The root owns an opaque Counters module and one declared transient APP. The SDK
owns the global transient allocator and rejects KEEP while callbacks/tasks remain.
After full draining, teardown releases APP and SDK registrations before the clean
handoff; the closed catalog is admitted before reopening retained memory.
