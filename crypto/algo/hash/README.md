# Hash, MAC and KDF building blocks

This `no_std` crate provides SHA-256/SHA-512 whole-message and raw compression
APIs, direct Rust streaming state, prepared HMAC-SHA256/SHA512, HKDF-SHA256,
BLAKE2s-256 hash/keyed MAC and the pinned BLAKE3 implementation. Algorithms
borrow inputs; outputs are fixed arrays or caller-provided slices. None needs
an allocator. `baseline` exposes independently maintained RustCrypto controls.

`Sha256::update` and `Sha512::update` borrow full blocks directly and retain one
partial block. `digest` does not consume a stream; `finalize` does. HMAC keys
prepare inner/outer chaining states once; `.stream()` creates an independent
direct context and `.tag()` performs a complete MAC. `.verify()` compares all
tag bytes in constant time. Owned SHA/HMAC state erases on drop, without a
promise about every compiler temporary or caller copy.

`HkdfSha256::extract` returns the 32-byte PRK. `extract_parts` accepts borrowed
IKM fragments. `new` performs Extract and prepares Expand; `from_prk` prepares
a supplied 32-byte PRK. `expand` and `expand_parts` write at most 8160 bytes,
reject larger outputs before writing, and accept empty output. Callers own any
PRK bytes returned by Extract.

BLAKE2s keys are 0..=32 bytes; an empty key selects ordinary BLAKE2s. A
`Blake2sKey` retains the upstream context for reuse. Its pinned implementation
does not promise complete secret erasure; do not infer that property from the
SHA/HMAC implementations.

BLAKE3 defaults to the existing wasm64 SIMD patch when built on Wasm with the
`wasm-simd` feature. The canonical SDK build enables `simd128`; native builds
retain upstream native selection. `blake3::Hasher::{new_portable,
new_keyed_portable,new_derive_key_portable}` explicitly pin the portable backend
inside the same artifact, including resets and tree-parent compression. They
do not rely on Cargo feature isolation. Upstream's `zeroize` feature supplies
explicit erasure support, not an automatic guarantee for every caller context.

## Source and licenses

SHA-256's unrolled 16-word rolling schedule and fixed-length paths come from
the Motoko plugin. SHA-512's borrowed batching follows its current runtime.
Their notices and Apache-2.0 WITH LLVM-exception are preserved in
`MOTOKO-NOTICE`, `MOTOKO-LICENSE` and `provenance/motoko.json`. The SHA/HMAC
Motoko Blob carriers and canonical serialization are omitted: Rust state is
owned directly. SHA-512/HMAC compression retains `sha2 = 0.10.9`; BLAKE2s uses
`blake2 = 0.10.6`. HMAC/HKDF controls use 0.12.1/0.12.4. Exact registry source
identities, upstream commits and licenses are under `provenance/`.

`vendor/blake3` preserves BLAKE3 1.8.7 and its license files. Its three existing
wasm64 gate/import changes are recorded in `vendor/UPSTREAM.showtime.json`.
`vendor/UPSTREAM.json` records the added portable constructors and current
modified-file hashes. The compression function, flags, tree and byte contracts
are unchanged. The vendor includes upstream native backends; `pure` avoids C
assembly while retaining the existing Rust/native and Wasm SIMD choices.

## Validation and measurements

Unit tests cover FIPS/RFC known answers, independent RustCrypto comparisons,
stream partitions and continuation, complete raw compression, key-length
boundaries, HKDF maximum output and non-writing rejection. Checked-in official
BLAKE3 vectors cover all modes and seekable output on portable and selected
backends; official BLAKE2s vectors cover hash/keyed padding boundaries. Vector
origins and hashes are retained under `provenance/` and `vendor/`.

Benchmark adapters live in `../../bench/cases/src/hash.rs`; setup and expected
results precede timing. Portable/selected BLAKE3 cases use identical one-update
Hasher call shapes. Whole hashing and raw compression are different workloads.
Prepared fixture variants hold their native states in separate boxes; a raw
hash fixture reserves only pointer/tag metadata for absent prepared state.
This fixture-layout correction is not an algorithm instruction win.
New source locations require fresh artifact qualification; old Motoko/Showtime
instruction receipts do not qualify these crates.
