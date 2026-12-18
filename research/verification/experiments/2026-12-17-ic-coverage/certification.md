# A fresh certificate can name last season's pass

A customer paid for season two. The provider committed the charge and
later rejected the call. A certified query still returns season one's
receipt because the provider has yet to publish the new one. The ticket
desk waits for a receipt that names the right customer, event and season.
If both a poll and a later query prove the same purchase, the desk issues
one pass.

[CertifiedDesk](../../../../verification/targets/ic/examples/CertifiedDesk.tla)
checks these cases separately. `NeverReconciled` reaches a grant after a
reject. `NeverDeferred` requires two queries with a publication between
them. `NeverReplay` gets two valid proofs for one business decision.

## Two ways to get evidence

- **Update result.** A client polls the canister endpoint with
  [read_state](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/https-interface.md#L258-L341).
  Check the effective canister, the locally derived request ID, the status
  and, for success, the exact reply bytes. A typed business refusal can
  be a successful reply. A reject can follow a committed effect.
  [Under pressure](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/https-interface.md#L66-L109)
  the IC can discard a reply or rejection and keep only `done`. It can
  later prune the status. Even proved absence at that snapshot leaves the
  original business result unresolved.
- **Published receipt.** Public `read_state` excludes the certified data
  path. A [query on the target](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/canister-interface.md#L875-L907)
  can return the IC certificate and an application witness. Reconstruct the
  whole witness digest, compare it with the certified root at the expected
  canister and check the exact leaf. The certificate time dates the IC
  snapshot. The application controls when its root changes. For example,
  [Rechain's publisher](../../../../cdk-rsx/crates/cdk-rsx-rechain/src/certification.rs)
  lines 114–142 and 149–209 distinguish the latest and published tips.
  The example uses its own receipt path. A real composed proof must
  include the sibling in the digest.

[ICCertification](../../../../verification/targets/ic/ICCertification.tla)
takes symbolic results from a trusted decoder and verifier. Pass the
signer and signature result for the same tree. Pin the root independently.
For a [single delegation](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/certification.md#L138-L178),
extract the key and ranges for the **same subnet**. The v3 canister
endpoint uses [sharded closed intervals](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/index.md#L564-L641).
The example assigns numbers in principal byte order. Unknown from
[partial lookup](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/certification.md#L78-L123)
means the proof leaves the answer open. Preserve it separately from
absence and a path error. The library treats omitted lookups as unknown.

## Replica review and limits

The initial harness was `9b79e9c5c3ad11121607aadaada39a79f8930659`,
SDK tree `9881a0c4751c6f30309c671e620188b1f267d971`. These paths are
relative to `/srv/shared/ic/rs` on base
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. The two execution files
`query_handler.rs` and `system_api.rs` include local instrumentation.

- `http_endpoints/public/src/read_state.rs` lines 253–303, 355–404 and
  531–589 validate requests, select flat or sharded delegation proofs,
  include time and restrict request IDs, senders and delegation targets.
  The status branch checks the receiver against sender delegation targets.
  Keep the original effective ID in the client. A successful HTTP response
  alone does not establish that binding.
- `replicated_state/src/metadata_state.rs` lines 1882–1937 and 1996–2058
  schedule terminal pruning and discard payloads under memory pressure.
  `canonical_state/src/lazy_tree_conversion.rs` lines 845–865 and 876–904
  project statuses and certified data into separate branches.
- `execution_environment/src/query_handler.rs` lines 70–99 request the
  target data and time. `query_handler/query_context.rs` in the same
  directory, lines 1211–1221, checks the target. In
  `embedders/src/wasmtime_embedder/system_api.rs` lines 3844–3870 and
  3984–4041 the query context controls certificate presence and the setter
  stages the bounded blob for commit.
- `certification/src/lib.rs` lines 185–228, 323–353 and 373–465 check the
  certificate, delegation depth, key, ranges and expected digest. The
  verifier returns certified time and leaves delegation age unchecked.
  The desk imposes its own age limits of two ticks for the state and eight
  for the delegation, zero future skew and a separate deadline at tick 12.
  Choose these bounds for the application and its clock.

TLC 1.7.4 checked 374 states, eight reachable scenarios and sixteen
deliberate faults. This example starts with one of four payment outcomes
and allows one publication and at most two observations. It assumes
accurate clocks and provider receipts, collision-free symbolic identities,
correct path extraction and verified cryptographic inputs. It omits
cryptographic implementation, transport permissions, subnet migration,
eventual publication and any proof about a deployed canister.
