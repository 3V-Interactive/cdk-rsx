# A second HTTP request can run the same business action twice

The [gateway example](../../../../verification/targets/ic/examples/GatewayDesk.tla)
models a signed claim with one application key. In `NeverAfterConfirmation`
the first submission leaves the client uncertain. A fresh submission
executes and receives confirmation. The original then reaches the canister.
Both have valid ingress IDs. The application receipt stops the second
effect. In `NeverLateRetry` the receipt has expired and the signed deadline
stops the late effect instead.

## What the replica guarantees

I reviewed the local IC tree at `49a94778d9aff90139cadc4f9c14b98b2aae42a4`
from harness `4507930a31708f4de112f539515fdf4767fbe6fe`, SDK tree
`1351abe556bfe30ca145ee5e75cd83a966dfddcd`. The paths below use working
copy line numbers. The query handler, ingress selector and PocketIC server
had local instrumentation. The other four Rust files matched the base.

- `rs/execution_environment/src/query_handler.rs` lines 244–260 permit
  cached responses and discard query writes. At
  `rs/http_endpoints/public/src/query.rs` lines 323–378 the answering
  **node** signs the query response. An application that relies on
  certified data needs the applicable response proof.
- `rs/types/types/src/messages/ingress_messages.rs` lines 112–131 include
  the target, method, argument, expiry, sender, nonce and optional sender
  information in the request ID. `rs/ingress_manager/src/ingress_selector.rs`
  lines 78–80, 109–111, 149–169 and 582–588 check known ingress and sort
  proposals by pool arrival. The example allows different arrival orders
  **before** induction. A replay of the same ID gets no second execution.
- `rs/http_endpoints/public/src/call/call_sync.rs` lines 227–255 and
  292–335 allow an existing certificate or HTTP 202 after submission
  without a final result. The [HTTPS interface](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/https-interface.md#L95-L124)
  describes status polling. The 202 here is on the replica API. It need
  never reach a browser.
- `rs/tests/test_canisters/http_counter/src/canister.rs` lines 112–147,
  185–205 and 229–250 demonstrate a POST upgrade, an increment and a
  query callback that reads current state. This is a fixture.
  `rs/pocket_ic_server/src/state_api/state.rs` lines 31–39 and 1023–1060
  delegate gateway routing to a separate project.

## What the gateway does

I inspected the dependency revisions pinned by the IC checkout. The
[source manifest](../../../../verification/tools/ic_services.toml) records
the gateway and protocol file hashes. The local Cargo lockfile pins
`ic-agent` 0.49.1 by crate checksum. These identify source behavior,
without identifying a deployed gateway.

The [gateway specification](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/http-gateway-protocol-spec.md#L328-L346)
discards the query reply on upgrade. The update receives the original
canister-facing argument minus `certificate_version`. The
[protocol handler](https://github.com/dfinity/ic-http-gateway-protocol/blob/a51a25539053a394f28d9a2c3486af4be69fce76/packages/ic-http-gateway-protocol/src/protocol/handler.rs#L87-L165)
filters `x-request-id` before both calls. The
[gateway agent](https://github.com/dfinity/ic-gateway/blob/c3950760e20f7e7f6402637ded1390c64ba6072f/src/routing/ic/mod.rs#L108-L137)
keeps the defaults of [ic-agent 0.49.1](https://docs.rs/crate/ic-agent/0.49.1/source/src/agent/agent_config.rs)
lines 43–48, including anonymous identity and random nonces. Its
[update path](https://docs.rs/crate/ic-agent/0.49.1/source/src/agent/mod.rs)
lines 692–740 generates the nonce and checks the certificate or polls.
Verify authority, immutable input and time in the update itself, including
direct calls. A query decision may be stale.

The [protocol library](https://github.com/dfinity/ic-http-gateway-protocol/blob/a51a25539053a394f28d9a2c3486af4be69fce76/packages/ic-http-gateway-protocol/src/response/response_handler.rs#L31-L143)
buffers four callback chunks in addition to the initial body. A remaining
token switches it to uncertified streaming. It calls the supplied callback
principal. The specification requires rejecting a foreign callback.
The [verification branch](https://github.com/dfinity/ic-http-gateway-protocol/blob/a51a25539053a394f28d9a2c3486af4be69fce76/packages/ic-http-gateway-protocol/src/protocol/handler.rs#L184-L253)
handles fully buffered query bodies and skips upgraded responses. A
certified update reply alone cannot cover later query chunks.
The [outer handler](https://github.com/dfinity/ic-gateway/blob/c3950760e20f7e7f6402637ded1390c64ba6072f/src/routing/ic/handler.rs#L85-L124)
can also turn off verification for raw requests. Even a successful v2
[verification](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/http-gateway-protocol-spec.md#L120-L147)
can certify an opt-out or cover the response alone.

## Model scope

[ICHttpGateway](../../../../verification/targets/ic/ICHttpGateway.tla)
separates a strict profile from the inspected v0.6.1 behavior. The strict
consumer requires same-canister callbacks and verified coverage of every
relevant request and response field. It needs access to this evidence.
An ordinary browser HTTP status cannot supply it.

The final model includes a fresh submission after success and a second
encoding of the same argument under the same nonce. The IC hashes the
encoded bytes. `NeverReencoded` reaches two runs with one effect.
`CollapseEncoding` incorrectly conflates the two request IDs.

TLC 1.7.4 explored 1,127 states, reached 13 witnesses and caught 13
deliberate faults. POST uses up to two submissions, one atomic update per
new ID, no `sender_info`, one key and three times. GET separately uses
zero, four or five callbacks and one optional publication. Proof validity,
input authentication and receipt binding are symbolic. The check excludes
cryptography, byte normalization, HTTP 206 ranges, v1, streamed updates
and progress. The [installed probe](../../../../tests/pocketic/ic-gateway/README.md)
checks two update observations, including the original POST body, after
the gateway discarded the query's proposed replacement.
