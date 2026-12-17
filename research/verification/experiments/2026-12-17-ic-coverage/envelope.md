# Which principal and claims reach an update?

An organizer delegates to a device through a session key. One delegation
allows queries only. A later one grants all permissions. The device can
read via `/query`, but even a query method submitted through `/call` is
refused. Every link must authorize the target and kind of request.

In [EnvelopeDesk](../../../../verification/targets/ic/examples/EnvelopeDesk.tla)
the device can also hold an unrestricted delegation. The first link
expires at tick 1 and the signed request expires at tick 3.
`NeverDelegated` reaches publication at tick 2 because validation already
succeeded at tick 1. Once queued, an ordinary update receives the
original principal and any authenticated `sender_info`. It cannot read
the delegation chain, the session key or its expiry. The desk checks
the issuing canister, the exact permit, its business deadline and the
current role. A forwarded call shows the receiving canister the immediate
peer with empty caller metadata. Forwarding bytes does not transfer the
platform's assertion about the original user.

## What the library assumes

[ICEnvelope](../../../../verification/targets/ic/ICEnvelope.tla)
starts after structural decoding of ordinary `/call` and `/query` requests.
Model the anonymous principal as `"anonymous"` and other principals as
distinct string labels. Reserve `""` for an absent issuer or permission.
A content record stands for its complete request ID input, including
exact argument bytes, nonce presence and the full signed metadata.

Supply `Facts` from a trusted verifier. Use separate sets for verified
delegations, request signatures and metadata signatures. Each member
binds a key, the exact signed object and a signature label. The root
public key authenticates the principal. For `sender_info` it must also
identify the signing canister and authenticate the data. A signature
from the final delegated key cannot substitute for that assertion.
The final key authenticates the request. The fixture constructs these
facts symbolically and keeps cases with modified arguments or metadata
separate from the original verified objects.

## Source review

The initial revision was `9b79e9c5c3ad11121607aadaada39a79f8930659`,
SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`.
The pinned spec describes
[request fields](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/https-interface.md#L126-L146),
[authentication](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/https-interface.md#L513-L567),
[delegation and metadata verification](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L713-L739)
and [caller metadata in Wasm](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L418-L431).
Compare [call initiation](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L945-L990)
with [outgoing calls](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L1423-L1444).

Replica references start at `/srv/shared/ic/rs` on the instrumented tree
based on `49a94778d9aff90139cadc4f9c14b98b2aae42a4`.

- `validator/src/ingress_validation.rs` lines 31–49, 129–189, 239–277
  and 937–970 cover structural limits, request type, target, signature
  and principal. Lines 507–592, 636–705 and 770–852 check the issuer,
  expiry, key chain, target intersections and query restriction.
- The validator allows clock drift when checking the maximum future
  expiry (lines 595–634). `limits/src/lib.rs` lines 9–27 define five
  minutes plus 30 seconds there. The ordinary proposal builder selects
  through five minutes (`ingress_manager/src/ingress_selector.rs`
  lines 109–111). Passing the validator does not guarantee inclusion.
- Under `types/types/src/`, `messages/http.rs` lines 539–554 and
  917–930 decode permission and authentication fields.
  `messages/ingress_messages.rs` lines 112–156 bind the complete content
  and expose the data and issuer. `messages.rs` lines 417–423 drop the
  upstream metadata on a canister request.
- Under `execution_environment/src/execution/`, `call_or_task.rs`
  lines 225–240 and `response.rs` lines 1374–1395 supply the call and
  callback inputs. `embedders/src/wasmtime_embedder/system_api.rs`
  lines 1990–2008 and 2540–2590 expose metadata in permitted contexts.

## Check results and limits

TLC 1.7.4 explored 94 distinct states over 23 request cases. Nine
required paths and eight deliberate changes produced their designated
counterexamples. Boundary checks accept 20 delegations, 32 nonce bytes
and 1,000 targets, and reject 21 delegations or 1,001 target entries
even with repeated IDs. The model omits cryptography, CBOR decoding,
management routing, `read_state` path permissions, arbitrary unknown
content fields, external identity providers and installed comparisons.
