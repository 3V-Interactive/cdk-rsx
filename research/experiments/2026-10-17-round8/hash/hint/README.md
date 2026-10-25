# HashMap growth hint candidate

Status: rejected from the product after growth companion measurements. Preserve
this source as historical evidence; do not apply it to the selected packed-only
candidate. See [the Hash research note](../../../2026-10-17-collection-notes/2026-10-17-round8-hash.md).

Baseline: `80b18c3033a065ad1305d2163fa5f6d3c4932197`. Requires the Store growth allocator patch at
`research/experiments/2026-10-17-round8/growth/candidate.patch`.

Production changes are confined to `hash_map.rs` and `binding/hash.rs`. The patch
also includes `tests/hash_growth.rs`, authored by the Hash qualification agent.
No HashSet hint API is added.

`with_expected_len(store, expected_len)` stores the estimate in `meta.aux[0]`.
`new(store)` uses zero and preserves its old creation/allocation path.
`expected_len` reads the estimate. `set_expected_len` changes only policy metadata:
an identical estimate is a no-op; a changed estimate publishes a revision and
invalidates existing cursors. It does not reserve, move, or free entries. Resetting
the estimate to zero leaves any previously reserved allocation group capacity
intact. Future default slab allocations do not consume that group's spare
capacity; ordinary resource disposal reclaims it. This policy setter intentionally
has no separate cleanup operation.

Policy uses the existing metadata snapshot and the pre-operation entry count:

| Estimate | Actual count and horizon=max(estimate,actual) | Refill |
| --- | --- | --- |
| zero | any | Existing `alloc_private` API |
| nonzero | actual >=4096 and horizon >=65536 | Sixteen slabs |
| nonzero | actual >=256 and horizon >=4096 | Four slabs |
| nonzero | otherwise | One slab |

The selected policy is threaded through private node allocation, recursive splits,
new external entries, collision promotion, and outgrown entry replacement. Existing
oversized tracked-block allocation remains unchanged. Point reads acquire no new
metadata or node reads. Inline payloads, ownership/refcount operations, schema,
node geometry, hashing, clear, cursor representation, and removal are unchanged.

Validation: all three isolated Rust files were parsed/formatted by the pinned Rust 2024
rustfmt. The patch passes `git apply --check` against canonical source files verified byte
for byte at baseline; the test file is new. All changed allocation call sites were inspected. No builds,
benchmarks, canonical writes, or commits were performed by this agent; the
measurement owner must compile and qualify the composed candidate.

Patch SHA-256: `37352f47a9f333d5a5abc6c838e4f065a8e3869055cd0cea758c3aee12b0b4b6`.

- `ver1/crates/cdk-rsx-collections/src/hash_map.rs`: `cb390609fa118110e04250f5022abf2f098a75b5c3de2d3438f11dab25d0ec33`
- `ver1/crates/cdk-rsx-collections/src/binding/hash.rs`: `73a74bba31085965bb9c25946ce5df6259855a46d9ef4ea427fac0346f66bd1e`
- `ver1/crates/cdk-rsx-collections/tests/hash_growth.rs`: `badb8d228465f4f4ac01d58ce2633f3aa4bbd7c0439a742921d1d4990a16c6f6`
