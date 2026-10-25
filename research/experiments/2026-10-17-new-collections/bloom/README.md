# BloomFilter candidate

Source overlay for `ver1/crates/cdk-rsx-collections`: `src/bloom.rs`,
`src/binding/bloom.rs`, and integration tests in `tests/`.

The integration owner supplies `hashing.rs`, central module exports,
`BloomFilterView<K,A> = Collection<BloomFilter<K>,A>`, and `Binding`/`MemoryField`
implementations with `K: StableHash`.

Research/design: `research/2026-10-17-bloom-filter.md`.

Fixed split-block approximate membership, sparse directory, deterministic saved
seed and compiled hash/shape identity. `insert` reports changed bits, not exact
novelty. `clear` is an epoch reset and retains pages for reuse. No deletion,
live resizing, persisted key copies, Store privileges or legacy formats.

Status: core source, two unit tests and eight integration tests passed independent
source review; executable qualification remains pending. No production
edits or heavy builds from this lane. Measurement owns integration and
qualification. The integration owner supplies the shared hash module and glue.

Frozen core source SHA-256:

- `src/bloom.rs`: `8ad7e4b556f49ea95e11be5f4462b20c65e575e38d00838556289d1b5401f4d8`
- `src/binding/bloom.rs`: `2d92137af497217a4f724da67b7e142b0f42dd3bdfea002feec4cc037a8fc605`

`tests/bloom.rs` covers two placements, three key distributions at half/full/
double expected capacity, empirical false positives, collisions, saturation,
reopen, logical clear/reuse, retirement, identity checks and hash-error rollback.
`tests/scoped_bloom.rs` covers iterator reentry and a retained root owning a
stable filter through an opaque child module. Its `mod support` resolves the
existing production test-host helper when copied into the collection crate.
