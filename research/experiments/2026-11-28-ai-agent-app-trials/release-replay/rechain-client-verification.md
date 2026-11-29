# Rechain verification with the original generated client

The installed evolution test and Heavy16 host share the certificate verifier,
generated Wire header encoding, and independent JavaScript V3 block hashing.
The verifier uses the configured local replica's root key and clock. A
production reader uses its network's trusted root key and its own current time.
[Shared host verifier](../../../../tests/pocketic/rechain-verification.mjs) ·
[Rechain client recipe](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/composed-http-certification.md)

The rehearsal built V1 and V2 from `6eba2e7961504d57ed7796cd7815be01f9abbb7f`
with the verification changes applied. Both receipts verified 1,905 files
and recorded source records SHA-256
`b342fb1bd8881bd96d95d969a53050b100a1ea8c7e3b2d283b0d18fd7ecbadb3`.
PocketIC executable SHA-256 was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Image | Prepared wasm64 SHA-256 | Generated client SHA-256 |
| --- | --- | --- |
| V1 | `6b303a581fc7edf0b70255abe2f86f5fdd73bca71c1ce69eed62ae1b8d74f5a3` | `9034d629564940247bdca4b7943cb7f5b2c7e01b10bfeb5a404234349b721a48` |
| V2 | `1571bc80985664ad5f9f7a38ecd8a3c2045baa89ccd60952d8f852eb89822eeb` | `250879f435f10f347b573208ec254cc58a7c4cf694c3ddd4a88050e77e1b2190` |

The archive lifecycle and all seven mixed-version check groups passed. The
original V1 client read V2 blocks on both sides of the archive boundary. It
ignored the optional memo, continued past an unfamiliar advisory action, and
independently checked the chain against the signed tip and Rust reader
checkpoint. The reader stopped at an unfamiliar required action, which the new
projection processed. The host rejected a changed payload, altered tip, altered
witness, and an expired certificate. All 45 RRT host tests passed with freshly
generated Wire bindings.
[Installed evolution runner](../../../../tests/pocketic/rechain-evolution.mjs) ·
[Archive fixture](../../../../tests/canisters/rechain-archive-reader-probe/README.md)
