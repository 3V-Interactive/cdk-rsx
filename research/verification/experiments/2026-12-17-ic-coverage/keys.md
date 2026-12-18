# What a vault can release after a chain-key call

Alice authorizes an order. While the vault waits for a signature, her
permission is revoked and then granted again. The signature checks out,
and Alice has permission again. Should the vault release it?

[KeyDesk](../../../../verification/targets/ic/examples/KeyDesk.tla) requires the
original grant to remain in force. `NeverRegranted` reaches the withheld
reply. `IgnoreEpoch` returns the old signature under the new grant and
violates `CurrentGrant`. This policy only governs the vault's release
decision. Revocation cannot retract a request the vault has already sent.
Bind the intended operation, domain and any expiry the consumer must enforce
into the authorized message and check them at consumption.

For encrypted key delivery the vault must check the intended recipient
**before sending**. Replacing Alice's transport key changes who receives
access to the same underlying vetKey. `NeverSwapped` reaches denial of
this request. `AnyRecipient` admits it and fails `Authority`.

## Contract and reviewed implementation

Review base `9b79e9c5c3ad11121607aadaada39a79f8930659`, SDK tree
`9881a0c4751c6f30309c671e620188b1f267d971`. Replica paths below refer
to the local `/srv/shared/ic/rs` source based on
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Line numbers include local
profiling and cost accounting edits. This was a source review.

- **Caller.** [ECDSA](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L472-L504),
  [Schnorr](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L594-L620)
  and [vetKD](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L622-L645)
  use the calling canister as the owner for signing or key derivation.
  Only public lookups accept an explicit owner. A remote subnet can
  invoke these APIs. Direct user ingress cannot. See
  `execution_environment/src/ic00_permissions.rs` lines 48–76 and
  `execution_environment/src/execution_environment.rs` lines 1007–1080
  and 1561–1766. The vault must authenticate its own users.
- **Path length.** The [two public signing-key methods](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L472-L510)
  describe up to 255 byte strings. In
  `types/management_canister_types/src/lib.rs` lines 66, 3410, 3436–3443,
  3593–3616 and 5611–5694 the replica decoder caps the path at **254**
  elements for lookup and signing. `PathAllowed` exposes both bounds.
  No application should count on a 255-element call succeeding.
- **Disabled keys.** The vetKD specification requires an enabled key for
  public lookup. In `embedders/src/wasmtime_embedder/system_api/routing.rs`
  lines 210–273, 428–455 and 958–993 all three public lookups may route
  to a subnet holding a disabled key. The vetKD public handler checks
  delivery of the master public key. The model exposes each interpretation.
  Neither lets a public lookup authorize a private operation.
- **Service checks.** In `execution_environment/src/execution_environment.rs`
  lines 4125–4177, 4198–4290, 4355–4364 and 5724–5762 the service checks
  vetKD transcript availability and transport encoding, Schnorr auxiliary
  inputs, attached cycles, key enablement and the current per-key queue
  bound. The service charges on admission, with an exemption for callers
  from the NNS subnet. `replicated_state/src/metadata_state/subnet_call_context_manager.rs`
  lines 539–550 and 594–652 associate the request, arguments and ordered
  path with pending work. Admission leaves delivery unresolved.
- **Ambiguous signatures.** Both signing methods warn that a signature
  may exist after `SYS_UNKNOWN` or `CANISTER_ERROR`. The vault holds the
  operation for reconciliation. A local reject or timeout cannot prove
  absence. Deduplicate by operation identity. Signature bytes can differ
  across calls.

## Checked scope

[ICChainKey](../../../../verification/targets/ic/ICChainKey.tla) takes
exact symbolic byte identities, decoded canister IDs, trusted service
facts and an independent verification result. `Identity` includes the
method, owner, key ID, path or context, input and any Schnorr auxiliary
bytes. `Binding` also fixes the vetKD recipient. The application supplies
the authorized binding from its own state and checks the result against
it. Both path profiles use replica admission checks with supplied fees,
queue limits and transport validity. The spec profile changes only path
length and vetKD public eligibility.

TLC 1.7.4 checked 258 states, eleven reachable scenarios and sixteen
deliberate faults. Each run has one operation, one of four example
requests, up to two authorization changes and one deadline crossing.
Independent probes cover malformed inputs, ingress, capacity, fees and
both profile differences. The model assumes correct encoding and
verification. It does not establish cryptographic properties, delivery,
consumer behavior, app implementation correspondence or installed Wasm
behavior.
