# Used-equipment marketplace

Sellers list equipment and buyers reserve one item, cancel an unpaid hold,
or start checkout. A separate mock escrow canister moves synthetic balances
and saves receipts by listing ID. Private Nyxus owners retain the business
state and Takt progress. Checkout JSON compiles a native Wire debit
and local settlement. A shared Reactor scheduler drives Takt.

## Installed rehearsal

The app used 27 staged SDK archives, IC Wire 0.34.0, and the packaged creation,
evolution and Takt skills. The V1 prototype exercised reservation conflicts,
permissions, checkout and manual resume. Its largest seeded request was
8,335 bytes. A full 20-row reply was 167,300 bytes and continued to row 21.
Both directions used the ordinary Wire defaults.

The agent froze V1, its generated client, and the checkout definition, then
populated the local production rehearsal. The controller held an attempt-zero
payment while the canister stayed Running. A deliberately failing restore
preserved the old image, pause, order, execution and zero escrow attempts.
Successful KEEP to V2 resumed automatically and sent the request once. The
mock escrow committed one debit and returned a valid reply without the
business receipt. The SDK callback retired, but Takt kept the order uncertain
and the owner refused another KEEP. The original client found the saved
receipt and settled the original checkout. Duplicate payment, reconciliation,
and later reservations were refused. A fresh declined order moved no funds.

Both generated clients decoded the same V2 status reply. V2 read the new
tagged receipt hint and V1 retained its prior projection. The checkout
definition and memory owners stayed unchanged. Both upgrade candidates
matched the baseline compiler policy.

A separate two-subnet run observed one live SDK callback while dispatch was
paused. The callback retired, leaving a known reply and one escrow attempt.
Running KEEP then consumed the reply without a second debit. An early
install attempt reached admission after the callback retired. The positive
tests cover retirement and saved reply continuation.

## What the agent changed

- The generated descriptor for `arguments = (Role,)` puts the Rust tuple in
  one fixed slot of its outer extension tuple. `[[role]]` encoded correctly
  after the intuitive `[role]` failed. The shipped Quickstart constructor
  demonstrates `()`. A non-unit example would make the shape discoverable.
- The agent used the generated `Bindings` to resolve exact associated type
  names. It assembled the typed root, scoped definition factory, forwarding
  wrapper for `LOCAL_UPGRADE_SOURCE`, Reactor host and lifecycle methods
  from shipped source and guides. An offline starter could demonstrate how
  these pieces fit together for an exact-definition KEEP.
  [Takt authoring](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md) ·
  [Takt evolution](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md)
- Changing the installed test while building or while verifying its original
  receipt failed the source check. An external copy let the agent iterate
  before freezing the final runner and building both images.

## Replay inputs

The ignored `playground/xx3-wave5` app includes `NOTES.md`, build and installed
test scripts, and the supplementary two-subnet runner patch. Its notes give
the fresh build commands and explain how to preserve the source manifest when
running the patched host test. [Common release and tool identities](overview.md#release-inputs)

- Cargo lock SHA-256 `aa34dc21e5803328f60e099a58ce72adb3ee105e50f4a9e2d81b3df83a626786`.
- V1 Wasm SHA-256 `cc5d48d66f95049791599fd535697b3881e1c315802b55896882ac5b7a69ae31`.
- V2 Wasm SHA-256 `82b9afde8d44b5bfa76f5408abecbdb64e70386857a04e78161d5f2dd6ad010e`.
- Restore refusal Wasm SHA-256 `a95c49264808cb11c98b7e3b8cd2f580f2617f9d44b38ac16c2226fdc73cd1ed`.
