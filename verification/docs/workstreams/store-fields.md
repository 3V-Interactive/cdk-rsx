# Nested Hylix field identity and publication

The [harness](../../proofs/store-fields/harness.rs) edits one named nested
scalar in a [padded record](../../proofs/store-fields/layout.rs). The
claim covers every `u8` tag and every `u64` value of `metrics.entered`,
`metrics.completed` and the replacement on the pinned native64 target.

The record has a tag followed by two adjacent counters. Its Rust layout
includes padding. Its stable encoding is 17 bytes. Exchanging the two
counters would still satisfy alignment, size and aggregate checks.
The harness checks the fields by name and constructs the expected bytes
independently of the derived codec.

## Checked path

1. The [runner](../../tools/store_fields.py) expands the actual
   [SDK derives](../../../cdk-rsx/crates/cdk-rsx-engine-hylix-derive/src/lib.rs)
   with the pinned product compiler, a separate locked Cargo fixture and
   offline dependencies. It checks the complete output against the
   [reviewed digest](../../tools/store_fields.toml). Kani recompiles both
   emitted records, codecs, field tables and ownership implementations.
   The compiler prelude is omitted, the SDK path is qualified locally
   and rustc's printed `builtin # offset_of` is spelled
   `core::mem::offset_of!`. The same field names and types remain in place.
2. [Field::then](../../../cdk-rsx/crates/cdk-rsx-engine-hylix/src/codec.rs)
   composes the actual native and encoded offsets. The proof uses
   [Store's write_field](../../../cdk-rsx/crates/cdk-rsx-store/src/hylix.rs)
   with the same direct provider borrow as the
   [whole-record proof](store-dirty-batch13.md). The selected operation
   resolves the typed record, decodes a cache miss, marks it dirty and
   maps its mutable borrow to the field. A competing whole-record read
   must fail. Normal drop releases the native loan and decoded borrow.
3. Before flushing, the snapshot must contain exactly the requested
   replacement. The tag and other counter must remain unchanged, and the
   provider must still hold the original bytes. The first selected
   `Buffered::flush` must publish once and clear the dirty flag. A second
   flush must keep the slot clean without another write.
4. After the active scope ends, `load::<Row>` decodes the provider bytes
   afresh. A separate `read_value::<u64>` at the composed encoded offset
   must return the same named value. The entire slot must equal the
   expected little-endian layout, including both untouched fields.

Seven source assertions and two reachability checks apply to every run.
The witnesses reach guard release with three distinct counter values and
with an equal-value write. Each control changes just one part of the proof
input and must fail its designated assertion alone.

| Suite | Deliberate change | Required failure |
| --- | --- | --- |
| `native-negative` | Swap both generated native counter offsets | The cached edit targets the wrong named counter. |
| `encoded-negative` | Swap both generated encoded counter offsets | The partial read differs from the fresh whole-record read. |
| `dirty-negative` | Disable the dirty mark in the selected `write_field` body | Publication and fresh readback fail the stored-edit assertion. |

## Assumptions and limits

One initialized typed allocation supplies the original descriptor. The
fixture uses Global allocation, a range observer, fixed compatible module
tags, inert scalar retirement and one checked, preallocated slot with no
allocation, growth or retirement during the operation. The scalar policy
digest is unobserved and replaced with a constant. Rust layout, compiler
and verifier semantics, standard-library borrows and single-threaded TLS
remain premises. Product and verifier compilers are distinct.

The flush is called explicitly while the Store scope is active. The
context and owner remain retained. The proof stops before full
heterogeneous finalization, provider entry and teardown, Arena persistence,
a new actor frame, container indexing, arbitrary derives, ownership
transfers, upgrades, Wasm or IC rollback. The complementary
[native integration test](../../../cdk-rsx/crates/cdk-rsx-store/tests/hylix.rs)
checks the full actor frame and a subsequent query.

## Reproduction

Run on a clean checkout with the provisioned product compiler, offline
`verification/tmp/product-cargo-home` and isolated corrected Kani
installation. The runner sets up the compiler environments separately.
The Kani harness uses unwind 4, the shared allocator observer bound 7
and the signature comparison bound 36. Each solver run has a 90-second
harness limit. The `write` selector runs the positive case alone.

```sh
python3 -B tests/verification/run.py test_store_fields
python3 -B verification/tools/store_fields.py all
```
