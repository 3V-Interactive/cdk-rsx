# cdk-rsx-rechain

Typed synchronous reducer dispatch, canonical local history, replay identities
and certification through the shared Reactor scheduler.

Each reducer owns a versioned module. Its `Prepare` callback reads only its action,
immutable configuration and own memory. Rechain completes validation and storage
admission before invoking `Commit` with its private authority. A failure after
persistent mutation traps so IC rollback restores history and all reducers.
Listeners run synchronously after commit and may queue durable notifications.

`Runtime::bind` checks saved chain configuration once. `view(access)` borrows the
caller's existing Store frame; read views cannot dispatch. Histories and replay
indexes use native retained containers; services are transient nonowning bindings.
Internal actions, blocks, identities and public application interfaces use bounded
Wire. Hash framing and exact identity bytes remain explicit contracts.

This version supports local histories, bounded replay-index cleanup and adaptive
certification. It has no archive fleet or asynchronous Reader API. Old archive
policies, no-op reconciliation APIs and their former canisters are removed.
Public chain descriptors truthfully report local ranges and no remote fleet.
The IC publisher can compose one complete application subtree with its Rechain
branch, keeping both witnesses under one certified root. See the canonical
[composition contract](../../../docs/rrt.md#composed-certification).
See [RRT](../../README.md), [source provenance](UPSTREAM.md) and the native/actual
IC tests for the separately qualified lifecycle boundaries.
