# Build-time field and variant identities

The first V1 derive required manual numeric tags. This was unnecessary application
bookkeeping for the desired name-based contract. The current derive computes
IDs from normalized Rust field/variant names while expanding the macro.
This note preserves the rationale and measurements for that change. Current
canonical and object representations are specified in [schema.md](../docs/schema.md)
and [the whitepaper](../design/kernel.md).

## Selected representation

The frozen algorithm processes UTF-8 bytes with `hash = hash * 223 + byte`,
wrapping at 32 bits. A raw identifier such as `r#type` uses the semantic name
`type`. Names are case-sensitive. All IDs within one struct or enum are checked
for equality before code generation; a collision fails compilation and names
both declarations. There is no order-dependent collision-resolution scheme.

The full name also contributes to the compile-time schema fingerprint. This
matters across separately compiled schemas: the legal identifiers `f98yy9go29`
and `f645ptvfom` both hash to 931747235. Checking only fields that coexist would
not notice replacing one singleton field with the other. Their full-name schema
contributions differ, and regression tests require cross-decoding to fail.

This gives unambiguous generated IDs within every accepted schema. It does not
make a finite hash globally collision-free. The existing 64-bit schema
fingerprint remains a compact compatibility check rather than an exact persisted
schema registry. Current root binding additionally checks the recursive SHA-256
object contract; it does not persist an exact schema manifest.

Canonical record encoding retains bounded framing: schema and count, followed by
generated ID, length and value for each field in canonical ID order. The fixed
decoder already knows that order, so it compares integer constants without a
hash table, string search or runtime sort.

Enums separate logical identity from physical dispatch. Their introspection IDs
are name hashes; the wire uses dense ordinals generated in canonical logical-ID
order. A schema guard precedes dispatch. This avoids sparse hash values forcing
a less efficient runtime branch structure. Schema changes can change ordinals;
the existing explicit migration requirement remains essential.

Encoding and decoding contain no runtime name hashing. Record framing and enum
header sizes are unchanged. This removes annotation work without claiming that
all application workloads are equally fast or that record copying is free.
At introduction, the rebuilt PocketIC qualification passed, and its retained/stable
insert/read/update instruction counters are identical to the immediately
preceding manual-tag revision. That is a matched result for this fixture, not a
proof about every codec or application workload. The earlier measurements are
[archived](../benchmarks/results/before-automatic-field-ids-20261015/ic-measurements.json).
The later [compiled object layout](../crates/cdk-rsx-store/src/codec/object.rs)
implements fixed slots and mixed fixed-prefix/variable-tail records independently
of canonical framing. That is now implemented, rather than the future positional
layout proposal recorded during this earlier change; the historical counters do
not measure it.

## Motoko precedent

The inspected Motoko compiler implements its internal label hash in
`src/mo_types/hash.ml`: polynomial 223 with a 31-bit mask. The type checker in
`src/mo_frontend/typing.ml` rejects colliding record labels with M0019.
`src/idllib/idlHash.ml` uses the full 32-bit Candid label hash. These sources are
under the read-only `motoko_experiments/motoko_sha` checkout. The lesson is
automatic identity plus compile-time collision rejection; Motoko does not have
a mathematically collision-free finite hash either.

## Upgrade and authoring contract

Applications write ordinary named fields/variants. Declaration reordering
preserves their canonical encoding. Field or variant renaming changes the schema;
Rust type/path renaming does not. The later
[structural-schema design](structural-schemas.md) removes per-type family/version
annotations and declares one revision per complete memory boundary. Discovery now
uses a fixed default root or an explicit attachment label, independently of member
IDs. This does not reintroduce physical slot assignment.

Numeric tag attributes are rejected rather than retained as a legacy path. This
is a fresh development representation; rebuilt IC fixtures initialize fresh
images and then test upgrades between binaries using the same new contract.

Sources: [derive implementation](../crates/cdk-rsx-store-derive/src/lib.rs),
[schema contract](../docs/schema.md), [codec regressions](../tests/codecs.rs).
