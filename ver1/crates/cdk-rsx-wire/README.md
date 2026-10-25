# Shared bounded Wire contracts

This crate reexports the controlled native Serde codec from the pinned local
`cdk-rsx-ic-wire` fork. It has no Store or Candid runtime dependency. Public SDK
methods and controlled peer protocols share it; see the [Wire guide](../../../docs/wire.md).

`encode`/`decode` operate on complete unframed values under `Limits`;
`encode_request`/`decode_request` and response counterparts use the explicit
method/direction envelope. Decoding consumes the complete input without a second
canonicalizing pass. `DEFAULT_LIMITS` is the public endpoint default.

`WireType` derive and its registry are native-only schema tooling. They preserve
Serde field/variant declaration order and never create Wasm interface tables.
Shared DTO crates can use this crate without depending on the IC runtime.
`Nat` and `Int` have canonical minimal magnitudes, numeric ordering and checked
conversions. Principal is the direct `ic_principal` type with its byte encoding.
