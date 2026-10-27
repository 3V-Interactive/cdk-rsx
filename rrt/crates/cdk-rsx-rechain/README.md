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

Recorded chains have bounded local histories, replay-index cleanup and adaptive
certification. Optional `reader` and `archive` owners add source-bound replay
and acknowledged archive transfer without participating in dispatch. Local-only
hosts attach neither owner. Local queries report their local ranges; hosts with
archives compose the coordinator's query methods to expose remote callbacks.
The IC publisher can compose one complete application subtree with its Rechain
branch, keeping both witnesses under one certified root. See the canonical
[composition contract](../../../docs/rrt.md#composed-certification).
See [RRT](../../README.md), [source provenance](UPSTREAM.md) and the native/actual
IC tests for the separately qualified lifecycle boundaries.

The optional `reader::Reader` binds one persisted cursor to one source and chain.
Create its `reader::memory` attachment only in consumers that replay history.
`begin` returns an owned poll; the host executes `next_request` plans using its
shared Reactor callback permits, passes every completion to `accept` or `fail`,
then calls `apply` in a fresh Store write frame. No Store view crosses an await.
The Reader checks chains, bounded archive redirects, duplicate identities and
contiguous parent hashes before decoding the entire prefix. Its synchronous
application callback acknowledges a leading prefix, including partial failure;
the saved cursor and hash advance by exactly that acknowledgement. A newer poll
supersedes older continuations before their callbacks can run. Hosts supply
polling/backoff and physical-call drain on upgrade; this primitive does not
create a private scheduler, timer or detached future. Native tests are separate
from actual IC lifecycle qualification.

Unserved archive routes persist in Reader memory, bounded to twice the poll's
request limit plus one. Polls prioritize the earliest, deepest continuation, so
small request budgets still traverse nested archives. Reply assembly keeps the
earliest IDs within its byte budget and refetches a deferred suffix after
progress; several individually valid large replies cannot stall the cursor.

`archive::Store` binds an archive to its source and frozen count/payload-byte
capacity. Its normal append method authenticates the caller, validates the
complete request before mutation, and accepts a capacity-bounded leading prefix.
Retries compare exact permanent payload and parent bytes. Physical allocation
belongs to Store; these capacities do not claim a physical page quota.

`archive::Coordinator` is a separate optional memory attachment. Authorized host
code explicitly provisions empty archives and registers their frozen capacities.
`prepare_retention` freezes a count-based settle target; `prepare_prefix` supports
an explicit maintenance target. `pending`/`prepare` return the exact persisted
normal-method Wire tuple, including after reopen. `Transfer::call` supplies them
verbatim through `with_raw_args` to an ordinary typed SDK `append_blocks` endpoint.
The SDK's ordinary request/reply contract is unframed Wire; Reactor's explicit
raw method-ID framing does not apply here. Poll the call under the shared
Reactor's physical permits, decode `AppendResponse` with `response.wire()`, then
call `finish` in a new Store write frame.
Only a validated acknowledgement releases the accepted local prefix. A missing,
rejected or invalid acknowledgement leaves the same request and source blocks
intact. Reclaimed history uses a retained queue; retirement touches the accepted
prefix, while block IDs, the permanent tip and parent hashes remain unchanged.
Use coordinator `get_blocks` and `chain_info` to expose acknowledged ranges.

The primitive does not create, fund, monitor or upgrade archive canisters, or
install maintenance timers. Hosts must drain physical calls on upgrade. Count
retention is explicit maintenance; automatic age/byte triggers, backoff and fleet
lifecycle remain outside this implementation. The
[parity experiment](../../../research/experiments/2026-10-27-rrt-parity/rechain/README.md)
records these limits and the qualification status.

For a startup configuration transition, call `memory::configure` before binding
the actor's one Runtime. It preserves blocks and counters, permits new chains and
limits at least as large as retained usage, and rejects removing a chain or
changing recording after its first transaction. A previously bound live Runtime
must not be reused after this startup operation. This is configuration of the
fresh development memory contract, without a historical-format converter.
