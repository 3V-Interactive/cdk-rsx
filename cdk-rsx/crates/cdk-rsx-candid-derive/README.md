# Candid type derive

Implements `#[derive(CandidType)]` for the SDK's private
[Candid codec fork](../cdk-rsx-candid/README.md). Applications use the codec's
reexport; this procedural-macro crate is an implementation detail.

The package is named `cdk-rsx-candid-derive`, with the Rust library name
`candid_derive`. [Source provenance](UPSTREAM.md) records the imported upstream
revision and local dependency contract. Application endpoints continue to use
[bounded Wire](../cdk-rsx-wire/README.md).
