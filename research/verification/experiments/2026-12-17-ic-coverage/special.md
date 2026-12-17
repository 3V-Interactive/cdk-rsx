# Seven management methods outside the portable profile

Keep the five Bitcoin methods and two provisional funding methods in
the [inventory](../../../../verification/tools/ic_coverage.py) so a spec
change triggers review. A portable application should be able to run
without them. Each needs a different environment to justify a stronger
claim. Source references below use the [reviewed bytes](../../../../verification/tools/ic_services.toml).

## Bitcoin needs a peer contract

The [management specification](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L1137-L1257)
deprecates the five shortcuts for UTXOs, balance, transaction submission,
fee percentiles and block headers. It directs apps to the Bitcoin
canister for their network. A submission can return successfully even
if the transaction never reaches a mempool or block. Balance comparisons
across UTXO pages require the same tip and confirmation policy. A
header response can contain only a prefix of the requested range.

In the replica, `rs/embedders/src/wasmtime_embedder/system_api/routing.rs`
lines 145–200 and 459–489 select a configured peer by network. Local
regtest uses the testnet routing entry. With no configured peer, the
request goes to the caller's subnet. The fallback in
`rs/execution_environment/src/execution_environment.rs` lines 1939–1953
rejects it and returns its attached cycles. A test of this branch says
nothing about how an installed Bitcoin peer handles a submitted transaction.

A payment app can add a peer model with `--module`. Bind the exact peer,
network, transaction and outputs. Allow a successful submission with
no later inclusion. Exercise a change of tip during a paginated read,
a lost reply and a reorganization under the application's acceptance
policy. The default IC model cannot supply these facts.

## Local funds can hide a broken factory

The [provisional API](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/management-canister.md#L1259-L1285)
creates fresh cycles in a development environment. The two calls return
any attached cycles. For top-up the target is `canister_id` and the credit
is `amount`, as shown by the [state change](https://github.com/dfinity/developer-docs/blob/5f3d36255d60e6eab4ff1127643b394bd63e7beb/docs/references/ic-interface-spec/abstract-behavior.md#L3426-L3446).

- A fresh PocketIC server without a supplied registry installs the
  initial records in `rs/pocket_ic_server/src/pocket_ic.rs` lines 3408–3416.
  Those records allow every principal to use provisional calls in
  `rs/state_machine_tests/src/lib.rs` lines 341–352. The Rust client in
  `packages/pocket-ic/src/nonblocking.rs` lines 1497–1534 uses provisional
  creation and defaults to 100 trillion cycles when the amount is omitted.
- Under `rs/execution_environment/src/`, `execution_environment.rs`
  lines 1837–1895 dispatches both calls. `canister_manager.rs` lines
  1317–1345 and 1588–1605 enforce the registry policy. The provisional
  creation path passes zero as the creation fee. The ordinary path
  checks available payment against the subnet fee in lines 660–695.

Use local credits to seed a fixture. To test a [factory](provision.md),
make the factory itself issue `create_canister` and fund it from its
own balance. Exercise insufficient payment and a lost creation result.
For production top-ups, check the funding source and the actual
`deposit_cycles` transfer. This review compared source paths only.
It makes no claim that a particular PocketIC binary uses these defaults.
