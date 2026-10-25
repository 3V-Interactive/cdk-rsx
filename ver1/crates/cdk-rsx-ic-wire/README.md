# Controlled IC Wire runtime

This is the local `cdk-rsx-ic-wire` fork of published `ic-wire 0.5.0` at
`fe7ab9584e8420ae4e35a6cc31a62f2fd155f53e`. `UPSTREAM.json` pins the original
source files and records the small maintained patch; `UPSTREAM-README.md` is
historical upstream documentation. Both upstream MIT notices are retained.

Encoding, method IDs, direction framing and complete-input checks retain the
upstream format. Decode allocation admission remains unchanged. Decoding visits the input
once and accepts alternate valid Postcard representations. It does not encode
the result again or compare that output with the input. Controlled producers own
serialization; domain validation and authentication remain consumer responsibilities.
The encoder still emits the same deterministic bytes. Canonical-output assertions
belong in host qualification or tests, rather than every production decode.

The native API supports ordinary Serde containers under explicit `Limits`.
Custom Serde implementations are trusted: allocations or work outside visited
values cannot be constrained by the visitor. No Candid reader or fallback exists.

The host-only schema/TypeScript layer additionally supports unframed public
payload codecs and Principal/Nat/Int nodes. The upstream borrowed bounded values
and reusable encoding APIs are retained.

Native encoding visits Serialize once, using fallible bounded growth; reusable
output buffers keep their capacity on errors and never expose a partial reply.
Explicit encoded_len remains available for admission estimates.

Native encoding charges traversal nodes/depth and bounds output growth by the
encoded byte cap. It does not charge already-live input values or references as
new allocations. Native decoding retains its conservative allocation charges.
This distinction allows ordinary byte vectors near the encoded byte limit
without increasing the decoder allowance to cover reference-width accounting.
Custom serializers remain trusted for allocations outside the bounded output.
