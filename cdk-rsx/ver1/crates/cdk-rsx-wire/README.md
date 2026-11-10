# Shared bounded Wire contracts

This crate reexports the native Serde/Postcard codec from the published
`ic-wire =0.7.21` crate. It has no Store or Candid runtime dependency. Public SDK
methods and controlled peer protocols share it; see the [Wire guide](docs/guide.md).

`encode`/`decode` operate on complete unframed values under `Limits`;
`encode_request`/`decode_request` and response counterparts use the explicit
method/direction envelope. Decoding consumes the complete input without a second
canonicalizing pass. `DEFAULT_LIMITS` is the public endpoint default.

Native encoding measures the admitted size before writing. Allocation
accounting charges visited input values as well as the encoded-byte allowance;
scratch, slices and reusable buffers retain that allowance and both passes.
Custom serializers must be deterministic across sizing and writing.

`WireType` derive and its registry are native-only schema tooling. They preserve
Serde field/variant declaration order and never create Wasm interface tables.
Shared DTO crates can use this crate without depending on the IC runtime.
`Nat` and `Int` have canonical minimal magnitudes, numeric ordering and checked
conversions. Principal is the direct `ic_principal` type with its byte encoding.

Host TypeScript generation uses the official upstream runtime plus the SDK's
semantic adapter for Principal, Nat and Int. `createMethodCodec` composes bounded
request/response payload codecs; standalone `createPayloadCodec` takes
`{schema, bytes, nodes, depth}`. Serialization and parsing stay upstream. The
artifact tool exports `.runtime.mts` and `.codec.mts`; the canonical builder
uses Node 24 or newer to transform them into `.mjs`, without a stored JavaScript codec
copy. See [building](../../../../docs/building.md) for generated artifact names.

Client codecs freeze metadata, the registry and reachable schema structure for
their whole lifetime; metadata accessors reject. Change contracts by constructing
a new codec with new metadata. User payload values remain mutable.

## Package guides

[Wire guide](docs/guide.md).
