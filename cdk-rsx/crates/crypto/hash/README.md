# Hash, MAC and KDF building blocks

This `no_std` crate provides SHA-256/SHA-512 whole-message and raw compression
APIs, direct Rust streaming state, prepared HMAC-SHA256/SHA512, HKDF-SHA256,
BLAKE2s-256 hash/keyed MAC, Ethereum Keccak-256, SHAKE128, SHAKE256 and the pinned BLAKE3 implementation. Algorithms
borrow inputs; outputs are fixed arrays or caller-provided slices. None needs
an allocator. `baseline` exposes independently maintained RustCrypto controls.

`keccak256`, `keccak256_parts` and `Keccak256::{new,update,digest,finalize}`
use the pinned RustCrypto `sha3 = 0.10.9` Keccak-256 implementation. The parts
and streaming APIs borrow input without a concatenation allocation. `digest`
clones the public hashing state without consuming it. This is Ethereum's
Keccak padding, not FIPS SHA3-256. Never substitute SHA3-256 or BLAKE3 when
reconstructing an Ethereum address or EIP-712 authorization digest. Hashing
does not add application replay protection or authenticate a public key.

### Keccak and SHAKE

`Shake128` and `Shake256` accept byte slices through `update`. Calling
`finalize` consumes the absorber and returns a reader. Each `squeeze`
continues the same stream into a caller buffer, including across block
boundaries. Empty updates and empty reads have no effect. `shake128` and
`shake256` compute one output prefix in one call. Increasing the output
length preserves the shorter prefix, so use protocol-specific domain
separation for independent outputs.

```rust
use cdk_rsx_crypto_hash::Shake256;

let mut hash = Shake256::new();
hash.update(b"ab");
hash.update(b"c");
let mut reader = hash.finalize();
let mut out = [0; 257];
reader.squeeze(&mut out[..7]);
reader.squeeze(&mut out[7..]);
```

The [`keccak` module](src/keccak.rs) exposes the local scalar and paired
candidates. The existing Ethereum API and ML-KEM remain unchanged.

| Primitive | Rate in bytes | Delimited suffix | Scalar stream | Paired stream |
| --- | ---: | --- | --- | --- |
| Ethereum Keccak-256 | 136 | `0x01` | `Keccak256Scalar` | `Keccak256x2` |
| SHAKE128 | 168 | `0x1f` | `Shake128` | `Shake128x2` |
| SHAKE256 | 136 | `0x1f` | `Shake256` | `Shake256x2` |

Paired streams accept two independent messages with equal lengths per
update and per squeeze. A length mismatch returns `UnequalLengths` before
either state or output changes. Use separate scalar streams for different
schedules. With the default `wasm-simd` feature and target feature
`+simd128`, Wasm uses one 64-bit SIMD lane per message. Other builds use
two ordinary words for differential testing.

`keccak256_fixed`, `shake128_fixed`, `shake256_fixed` and their
`keccak256x2_fixed`, `shake128x2_fixed`, `shake256x2_fixed` counterparts
accept fixed arrays. Short inputs use direct single-block padding. Longer
ones use the same general sponge. For example, `shake256x2_fixed([&a, &b],
&mut out)` takes two `[u8; 64]` inputs and a `[[u8; 16]; 2]` output when
those are the array sizes chosen by the caller.

The local implementation stores 25 words per message and one public byte
position per stream or pair. It erases the owned state on drop. Callers
own input and output buffers. Moves, round locals, compiler spills and
registers may leave additional copies. The implementation uses fixed
rounds and public lengths for indexing and dispatch. It has no independent
side-channel or cryptographic audit.

### Other hash and KDF APIs

`sha256_simd4::{sha2564, Sha256x4}` groups four independent standard SHA-256
messages. `sha256_sms4::{sha256_sms4, Sha256Sms4}` schedules consecutive blocks
of a long message while preserving serial chaining. The default short-stream
kernel stays scalar. See the [API guide](docs/sha256.md) for choosing a path
and the [qualified measurements](../../../../research/crypto/benchmarks/2026-10-26-sha256-simd.md)
for complete instruction/page costs, standard vectors and emitted wipe checks.

`Sha256::update` and `Sha512::update` borrow full blocks directly and retain one
partial block. `digest` does not consume a stream; `finalize` does. HMAC keys
prepare inner/outer chaining states once; `.stream()` creates an independent
direct context and `.tag()` performs a complete MAC. `.verify()` compares all
tag bytes in constant time. Owned SHA/HMAC state erases on drop, without a
promise about every compiler temporary or caller copy.
The outer HMAC digest is compressed directly as words with fixed padding;
finalization does not clone a stream or serialize and decode the inner digest.
HMAC-SHA256 uses direct word schedules for 32-byte keys and messages. HKDF with
32-byte IKM carries Extract's PRK words directly into Expand's key preparation.
A single output block with at most 54 info bytes also uses direct final-block
compression. Longer inputs and outputs retain the general streaming path.
These paths use the same SHA rounds and erase their owned word buffers; only
public lengths determine dispatch and indexing.

`HkdfSha256::extract` returns the 32-byte PRK. `extract_parts` accepts borrowed
IKM fragments. `new` performs Extract and prepares Expand; `from_prk` prepares
a supplied 32-byte PRK. `expand` and `expand_parts` write at most 8160 bytes,
reject larger outputs before writing, and accept empty output. Callers own any
PRK bytes returned by Extract.
`from_prepared_salt` reuses caller-owned HMAC prefixes for independent IKM under
the same salt. Omitted salt uses compile-time compression results for the
specified zero salt, with no runtime cache or caller-key content test.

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
the Motoko plugin. SHA-512's borrowed batching follows its current runtime;
its scalar 80-round kernel applies the same constant-index rolling structure
to [FIPS 180-4](https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.180-4.pdf).
Their notices and Apache-2.0 WITH LLVM-exception are preserved in
`MOTOKO-NOTICE`, `MOTOKO-LICENSE` and `provenance/motoko.json`. The SHA/HMAC
Motoko Blob carriers and canonical serialization are omitted: Rust state is
owned directly. Independent SHA controls retain `sha2 = 0.10.9`; BLAKE2s uses
`blake2 = 0.10.6`. HMAC/HKDF controls use 0.12.1/0.12.4. Exact registry source
identities, upstream commits and licenses are under `provenance/`.
The Ethereum wrapper and `baseline::{keccak256, shake128, shake256}` use the
unmodified RustCrypto `sha3` package under MIT OR Apache-2.0. Its source
identity is recorded in [the Ethereum provenance](provenance/ethereum-keccak.json).
The local permutation, scalar sponge and SIMD code are original implementations
under this crate's license, based on [FIPS 202](https://nvlpubs.nist.gov/nistpubs/fips/nist.fips.202.pdf).
[SHAKE provenance](provenance/keccak-shake.json) identifies the control and
the four NIST examples used for full 512-byte output checks.

`vendor/blake3` preserves BLAKE3 1.8.7 and its license files. Its three existing
wasm64 gate/import changes are recorded in `vendor/UPSTREAM.showtime.json`.
`vendor/UPSTREAM.json` records the added portable constructors and the hashes
at that revision. Two subsequent local corrections affect subtree operations.
`Hasher::reset` clears the starting chunk offset along with the current chunk
counter, preserving the original mode. `hazmat::left_subtree_len` rounds the
half-length up without overflowing at `u64::MAX`. The
[subtree tests](tests/subtree.rs) exercise both corrections.
The compression function, flags, tree and byte contracts are unchanged.
The vendor includes upstream native backends. `pure` avoids C
assembly while retaining the existing Rust/native and Wasm SIMD choices.
The opt-in independent-query PRG scheduling is recorded separately in
[`vendor/PRG-QUERY-BATCH-PROVENANCE.json`](vendor/PRG-QUERY-BATCH-PROVENANCE.json).
It reuses the pinned seven-round SIMD equations for four nine-byte query
suffixes, preserves the derive-key/XOF transcript and does not edit `src/lib.rs`.
The measured public-length dispatch keeps single-query readers for one through six
outputs and selects the existing query SIMD kernel from seven onward; query
admission and empty handling still precede every output write.

## Validation and measurements

Unit tests cover FIPS/RFC known answers, independent RustCrypto comparisons,
stream partitions and continuation, complete raw compression, key-length
boundaries, HKDF maximum output and non-writing rejection. Checked-in official
BLAKE3 vectors cover all modes and seekable output on portable and selected
backends; official BLAKE2s vectors cover hash/keyed padding boundaries. Vector
origins and hashes are retained under `provenance/` and `vendor/`.

Benchmark adapters live in [the hash fixture](../../../../benches/crypto/cases/src/hash.rs); setup and expected
results precede timing. Portable/selected BLAKE3 cases use identical one-update
Hasher call shapes. Whole hashing and raw compression are different workloads.
Prepared fixture variants hold their native states in separate boxes; a raw
hash fixture reserves only pointer/tag metadata for absent prepared state.
This fixture-layout correction is not an algorithm instruction win.
The [Keccak and SHAKE fixture](../../../../benches/crypto/cases/src/keccak.rs)
compares full cohorts including input packing, scalar tails and output writes.
Every output byte is checked against the other implementation after timing.
The `bulk-key`, `bulk-prk` and `full-bulk-salt` cases instead construct their
shared context inside each measured call. Their matching fresh cases repeat
setup for every item, using the same keys and messages. Distinct inputs in the
shared-key/PRK pairs vary messages while keeping the shared key fixed. Each
item still computes and checks its complete independent output. Prefix reuse
follows [RFC 2104](https://www.rfc-editor.org/rfc/rfc2104.html#section-4), and
HKDF retains the [RFC 5869](https://www.rfc-editor.org/rfc/rfc5869.html#section-2)
Extract/Expand construction.
The fixed-width user-key fixtures use IKM32, salt32, the 15-byte domain
`rsx.user-key.v1` followed by ID32, and output32. The primary distinct-secret
case performs full Extract and Expand for each user. Its separately named
`distinct-salt-reused` variant prepares the common public salt once inside
each call, while still extracting every distinct secret independently. The
shared-master variants are a separate workload. All expected user keys come
from the independent RustCrypto HKDF control.
New source locations require fresh artifact qualification; old Motoko/Showtime
instruction receipts do not qualify these crates.
