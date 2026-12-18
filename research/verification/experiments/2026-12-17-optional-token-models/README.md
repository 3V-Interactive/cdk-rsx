# Checking optional token models in an installed CLI

The [optional ICRC library](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#choose-a-token-standard)
worked outside the checkout. The default export contained no token models.
With `--standard icrc`, it supplied two modules, their hashes and three
editable designs with configurations. Omitting the flag from the checkout
example left its ledger import unresolved. An application could also supply
its own ledger through `--module`. The standalone exported runner rejected
an edited history module against its manifest.

## What the checks caught

- TLA+ function updates ignore missing keys. In a finite ledger that could
  omit a credit or grant. The model now requires all participating accounts
  in the initial balances. Three tests require the precise assertion for a
  missing recipient, spender or delegated transfer recipient.
- A disposable Rust desk started with three units and attempted payments of
  two or three with a fee of one. Against `ICRCLedger`, `model compare`
  matched two states and four transitions. Removing duplicate detection
  returned insufficient funds on a second identical payment of two.
  The comparison caught the wrong reply even though both balances matched.

The root harness passed 170 selected tasks, including 1,593 verification
tool tests, 57 CLI tests and 16 release tooling tests. The
[ledger](../../../../verification/docs/workstreams/icrc-ledger.md)
covered 255 distinct states, 12 witnesses and 15 controls. The
[history reader](../../../../verification/docs/workstreams/icrc-history.md)
covered 744 states, nine witnesses and 12 controls. The
[payment rehearsal](../../../../verification/docs/workstreams/peer-payment.md)
covered 1,143 states, six witnesses and four deliberate faults. It also
passed against the separately installed CLI.

These are bounded designs under selected fee, time and deduplication
rules. The history reader relies on external certificate and hash checks.
The Rust desk was a small test fixture. No deployed ledger or installed
canister was verified in this experiment.

## Source and packaging

The unified commit was `db4403391bd1f9674f44db1644cb0213c1716fe0`
with SDK tree `1351abe556bfe30ca145ee5e75cd83a966dfddcd`.
The [packaging tools](../../../../tests/tools/rehearse-packaged-sdk.py)
staged 67 local crates using `cargo package --locked --offline --no-verify`.
A separate Cargo home installed the packaged CLI with
`cargo install --locked --offline --debug` from the local vendor directory.
This trial covered the host CLI only. No packages were published.

| Input | SHA-256 |
| --- | --- |
| SDK source manifest, 2,137 files | `f35568f98f28ca546bb11c7ac7dde162808b1136ff1b8d72a1148812a6b6454b` |
| SDK tools archive 0.1.5 | `4f866f80acefe8da62ccb064160019df91f86708678b21034773ad4d4a3c986e` |
| CLI crate 0.1.5 | `96fb2b4d1bcd8ecee5717acbb47ad155118aa8c75ab6511ba6c23cdffb0983e5` |
