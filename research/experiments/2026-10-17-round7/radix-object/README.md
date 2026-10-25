# Inline Radix values use the compiled object ABI

Baseline: `cf3cede`. This isolated candidate generalizes the existing inline value
representation; it changes no routing algorithm, node size, ownership rules or
public API.

Previously, the sixteen-byte terminal field admitted only reference-free values
with a fixed wire codec. Ordinary `Persistent` records have a fixed compiled
object layout but generally use a variable framed wire codec, so they still
allocated separate payloads. The candidate selects `OBJECT_SIZE <= 16` and
`REFERENCE_DEPTH == Some(0)`, then calls `encode_object` and `decode_object` on
exactly that compiled width. Primitives retain their existing byte layout.

The object ABI is explicit and independent of Rust's native layout. Padding can
make its width larger than the wire maximum; this is valid and does not require
a runtime check against `MAX_SIZE`. Compile-time `validate_codec` checks the
codec and object contract. The temporary sixteen-byte encoding buffer is fully
initialized before any mutation. Zero-width and all-zero values still use the
existing separate terminal-presence flag.

Other values keep the current wire encoding and reference ledger, including
reference-bearing, unknown-reference-depth and wider object representations.
There is no new allocation path or compatibility reader. The prototype format
changes from 3 to 4. The selected inline object's schema and complete object
contract participate in the collection identity; external values depend on the
wire contract they actually use. Explicit application conversions compile both
their source and destination collection contracts as usual.

Focused native tests cover ordinary derived records, padded object widths larger
than wire bounds, zero width, codec selection and failures, key-only decoder
avoidance, fallback references, cursor invalidation, reopen, profile mismatch and
typed conversion. Existing actual-IC conversion fixtures already use derived
`Value { value: u64 }` and `Value { value: u64, tagged: u64 }` records. Their
object widths are 8 and 16 while wire `FIXED_SIZE` is absent, so the newly rebuilt
fixtures exercise this change directly, including mutation and same-version KEEP
on both placements. Existing scalar/fallback qualification remains relevant.

The ordinary Radix scalar benchmark mainly controls regressions: its primitive
values were already inline. A performance claim for newly eligible records must
come from a matching record workload, not those scalar numbers. The exact
three-file patch `277b00bc…` passed independent source and focused-test review.
Native execution and actual-Wasm qualification are pending. All builds belong
to the shared measurement lane.
