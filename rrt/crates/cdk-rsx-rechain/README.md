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
Wire. Blocks use BLAKE3 with the `blake3-parent-payload-v2` framing: `rc`,
a parent-presence byte, the optional 32-byte parent and the exact payload.
Replay keys use BLAKE3 over the `rechain:idempotency:blake3:v1` domain and
length-framed selected identity, caller and metadata bytes; receipt time is
excluded. IC certification trees retain protocol-mandated SHA-256 through the
optimized `cdk-rsx-crypto-hash` backend. These are fresh prototype contracts,
with no previous-hash reader or replay-key conversion.

This version supports local histories, bounded replay-index cleanup and adaptive
certification. It has no archive fleet or asynchronous Reader API. Old archive
policies, no-op reconciliation APIs and their former canisters are removed.
Public chain descriptors truthfully report local ranges and no remote fleet.
The IC publisher can compose one complete application subtree with its Rechain
branch, keeping both witnesses under one certified root. See the canonical
[composition contract](../../../docs/rrt.md#composed-certification).
See [RRT](../../README.md), [source provenance](UPSTREAM.md) and the native/actual
IC tests for the separately qualified lifecycle boundaries.
