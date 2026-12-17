# A POST can take effect after the canister sees a timeout

In the [outcall example](../../../../verification/targets/ic/examples/OutcallDesk.tla),
`NeverLate` reaches a management timeout, a callback that keeps the order
on hold and then the first delivery to the HTTPS server. `ReleaseTimeout`
shows another failure. The server already charged the order when the
callback released the reservation. A fresh payment key could charge twice.
The server must authenticate the operation and deduplicate **even the first
replicated POST**. Neither an HTTP status nor a cycle refund proves settlement.

## What the replica does

I compared the [management specification](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L675-L777)
with the local IC tree at `49a94778d9aff90139cadc4f9c14b98b2aae42a4`.
Paths below start at `rs/` in that working copy. The execution environment,
cycles account manager and adapter server contain local profiling changes.
The [source inventory](../../../../verification/tools/ic_services.toml)
records reviewed bytes. This was a source review without a replica build.

- **Admission.** `embedders/src/wasmtime_embedder/system_api/routing.rs`
  lines 65–74 route `aaaaa-aa.http_request` to the sender's subnet.
  `execution_environment/src/ic00_permissions.rs` lines 111–119 and
  151–188 permit a local or NNS subnet sender. Under that same directory,
  `execution_environment.rs` lines 1479–1544 and 2336–2465 require a
  canister request, feature, valid payload, available slot and sufficient
  payment. Preflight failure returns the attachment. By contrast, URI
  parsing and the production HTTPS check in
  `https_outcalls/adapter/src/rpc_server.rs` lines 253–323 follow admission.
- **Replication.** `types/types/src/canister_http.rs` lines 83–127 and
  572–764 check sizes, transform ownership and verb. Only explicit
  `is_replicated = false` selects a delegate and permits PUT, DELETE or
  PATCH. A delegate's answer can be fabricated. For replicated calls,
  `consensus/utils/src/membership.rs` lines 197–217, `canister_http.rs`
  lines 307–312 and `types/types/src/consensus.rs` lines 1309–1312 give
  a threshold of `n - floor((n - 1) / 3)` distinct matching signers.
- **Transform.** The adapter bounds raw headers plus body (lines 375–434).
  `https_outcalls/client/src/client.rs` lines 206–305 and 464–579 run
  the caller's optional query and check its serialized output before
  collecting shares. The system caller is the management principal, and a
  composite query fails (`types/types/src/messages/query.rs` lines 27–34
  and `execution_environment/src/query_handler/query_context.rs` lines
  220–245). A short raw response can become an oversized reply.
- **Decision.** Under `https_outcalls/consensus/src/`, `payload_builder.rs`
  lines 216–376, 570–650, 1342–1422 and 1775–1786 and
  `payload_builder/utils.rs` lines 531–656 distinguish agreement, divergent
  shares, timeout and insufficient funding. Divergence and timeout give
  `SYS_TRANSIENT`. The builder selects timeout strictly **after** 60 seconds.
  This is separate from the caller's own bounded-wait `SYS_UNKNOWN`.
  The timeout validator checks the age. The response validator at lines
  600–675 checks an open context, quorum, receipts and spending without
  that age cutoff. `NeverAgedQuorum` exercises the additional outcome.
- **Buffers.** `types/types/src/canister_http.rs` lines 98–115 and
  1,279–1,300 allow 1,024 bytes above the response limit for success
  encoding. The management HTTP reject message has its own 1,024-byte
  bound even for a request with a zero response limit.
- **Payment.** `types/management_canister_types/src/http.rs` lines 57–79
  default to v1. The v2 gate is enabled in the reviewed configuration
  (`config/src/execution_environment.rs` lines 16 and 430).
  `cycles_account_manager/src/cycles_account_manager.rs` lines 1938–1985
  charge v1 by the requested response bound. V2 charges a base fee and
  sets equal per-node allowances capped by worst-case usage
  (`https_outcalls/pricing/src/fees.rs` lines 75–114 and 350–390).
  The remaining payment travels with the answer (`execution_environment.rs`
  lines 935–945). `replicated_state/src/metadata_state/subnet_call_context_manager.rs`
  lines 325–344 and 375–393 and `messaging/src/canister_http_spent.rs`
  lines 260–418, 432–489 and 582–615 account once per node and pool
  unspent allowances for routing. Missing reports release the full share
  at or beyond 60 seconds **since response delivery**. A pooled amount
  can still be lost if the canister disappears.

## Checked scope

The [library](../../../../verification/targets/ic/ICHttpOutcall.tla)
models ordinary `http_request`. Applications provide accurate sizes,
fee quotes, budget decisions and verified signer identities. In this
fixture one order has one immutable key, guaranteed wait, four nodes or one
delegate, an assumed unforgeable receipt and at most one late copy. Node
numbers follow observation order. The caller treats post-admission failures
as uncertain. Only a proven local preflight refusal can release the hold.
The example assumes that refusal can be distinguished from an adapter
reject. Do not infer this from a generic reject code in an application.

TLC 1.7.4 explored 1,422 distinct states. All nine reachability checks
and seven deliberate faults produced their designated counterexamples.
The harness base was `4507930a31708f4de112f539515fdf4767fbe6fe`,
SDK tree `1351abe556bfe30ca145ee5e75cd83a966dfddcd`.
These checks omit exact network and pricing calculations, cryptographic
verification, arbitrary faulty signers, repeated application calls and
the separate `flexible_http_request` protocol. That method returns a
collection of individual responses or a typed error after admission.
