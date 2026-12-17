# A list of stored chunks cannot reserve a deployment

In [ChunkDesk](../../../../verification/proofs/app-kit/ChunkDesk.tla),
a controller lists two chunks, A and B. The approved release contains
A, B and A again. A store clear before the management service captures
the request makes the install fail. A clear after capture on the separate
store leaves this uninterrupted attempt with the original bytes.

Even with one copy of each chunk in storage, the expected hash must cover
the whole ordered sequence, including repeats. Keep a trusted release
manifest independently of the listing. The same stored chunks can support
a second deployment. A repeated upload can succeed at capacity, while a
repeated install can run hooks again and increase the target version.

## Source review

I compared the [chunk methods](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L172-L188),
[install interface](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/#ic-install_chunked_code)
and [assembly rule](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L2718-L2753)
with `/srv/shared/ic` based on `49a94778d9aff90139cadc4f9c14b98b2aae42a4`.
The [upgrade review](upgrade.md) identifies the harness and SDK source.
The paths below are relative to the local `rs/` tree, including its
instrumentation.

- `execution_environment/src/execution/common.rs` lines 578–629 allow
  controllers and the store itself to manage chunks. Installation still
  requires target controller authority in this ordinary or rented subnet
  model. Cloud Engine admins have additional rights on both sides under
  `common.rs` lines 494–500 and 571–573.
  `execution_environment/src/ic00_permissions.rs`
  lines 66–129 permit a sender from another subnet. The store and target
  must share a subnet. `embedders/src/wasmtime_embedder/system_api/routing.rs`
  lines 102–110 route by target.
- `replicated_state/src/canister_state/system_state/wasm_chunk_store.rs`
  lines 12–18 and 147–204 check hash membership before capacity. Each
  distinct chunk uses one MiB of accounting regardless of length.
  `execution_environment/src/canister_manager.rs` lines 1711–1856 charge
  before duplicate detection. A duplicate avoids a second allocation.
- `config/src/embedders.rs` lines 127 and 312 and
  `execution_environment/src/lib.rs` lines 843–856 give this build a
  100 MiB default. `execution_environment/src/execution_environment.rs`
  lines 4421–4461 independently limit the number of hash references and
  select the target as the default store. The model accepts separate
  capacities in line with [the spec parameters](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/index.md#L113-L119).
- `execution_environment/src/canister_manager/types.rs` lines 267–293
  capture a store clone. Lines 169–217 assemble in order, validate
  hash widths and compare the complete digest. `types/wasm_types/src/lib.rs`
  lines 83–94 hash the supplied bytes. The [SDK wrapper](../../../../cdk-rsx/crates/cdk-rsx-management/src/lib.rs)
  passes the expected hash, ordered list, argument and mode. It fills
  the sender version at dispatch.
- `execution_environment/src/execution/upgrade.rs` lines 118–168 and
  269–290 allow pre-upgrade work before assembly. `install_code.rs`
  lines 1061–1101 restore the clean application image on error. The model
  compares final effects. A bad hash does not imply free execution or
  the absence of hook logs.

## Limits and checks

[ICChunks](../../../../verification/proofs/app-kit/ICChunks.tla) delegates
successful assembly to [ICInstall](../../../../verification/proofs/app-kit/ICInstall.tla).
The fixture uses two storage slots, three references per install, one
optional clear, and at most two deployments. TLC 1.7.4 explored 120 states,
reached seven required scenarios and caught ten injected faults.

The caller supplies decoded hashes, a trusted digest operator, the exact
mapping from bytes to code and resource checks. The model assumes a stable
target throughout one execution. It omits arbitrary cancellation and
restart, subnet changes, pricing, parsing and response delivery. This is
a source-informed model with no installed comparison for chunk operations.
