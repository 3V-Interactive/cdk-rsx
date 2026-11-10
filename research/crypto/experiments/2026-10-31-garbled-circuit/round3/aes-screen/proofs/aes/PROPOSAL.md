SIMD128 AES proposal, 31 October 2026

The implementation is ready for root-owned Rust/Wasm compilation and matched IC measurement. No performance result is claimed. All work is in this scratch directory; the main workspace, Cargo caches, lockfiles, existing dirty files and benchmark artifacts were never modified by this agent.

Files to review/adopt:

- `simd128-proposal.patch`: focused additions under `crypto/algo/aes`, plus a default-off `simd128` feature and public aliases. Existing fixslice32 source stays intact.
- `proposal/crypto/algo/aes/src/simd128.rs` and `simd128/{vector,sbox,zero_keys,tests}.rs`: complete candidate implementation and crate-local tests.
- `proposal/crypto/algo/aes/SIMD128-PROVENANCE.json`: source identities, license paths, local changes, byte contracts and qualification boundaries.
- `check_model.py` and `research/model-results.json`: independent polynomial/OpenSSL source-model validation, runnable without Cargo.
- `research/primary-source-receipts.json`: raw pinned RustCrypto file verification. Direct PDF downloads returned HTTP 403; the papers were read through the web tool. No PDF file hash is claimed.

Public library API

Enabling `cdk-rsx-crypto-aes/simd128` exports `Aes128Simd`, `ZeroKeyAes128Simd`, `SIMD_PROFILE_ID` and `SIMD_PARALLEL_BLOCKS = 8`. The implementation profile is `rustcrypto-aes128-simd128-byte-fixslice-v1`.

`Aes128Simd::new(&key)` supports arbitrary 16-byte secret keys and owns its 1,408-byte expanded schedule. `ZeroKeyAes128Simd::new()` is a constant, zero-sized public-zero-key owner with no allocation, key expansion or per-instance schedule copies/wipes. Its kernel reads one immutable 1,408-byte static schedule. Construct and retain the owner outside measured block/hash/gate calls.

Both types provide borrowed-buffer `encrypt_block`, `encrypt_two`, `encrypt_four`, `encrypt_eight`, and matching `_in_place` methods. The array sizes bound real blocks to 1, 2, 4 or 8. Smaller widths use zero dummy lanes. No method acquires randomness, allocates, uses a host AES implementation, or changes the standard AES byte encoding. The crate's `forbid(unsafe_code)` is preserved.

Wasm code generation must enable `+simd128`; the feature rejects Wasm builds without it. Non-Wasm builds use the same vector equations with native u128 emulation, for correctness only. Source review still needs an actual compiled-Wasm check for the selected compiler.

Design choice

Three implementation shapes were considered:

- A mechanical four-u32-lane port of fixslice32 would reuse its full rotated/masked word layout. Wasm lacks a lane rotate instruction, so its irregular rotations require shift/OR combinations or extra byte shuffles. It remains a plausible control, but was not implemented as a second large kernel.
- Byte-oriented eight-block bitslicing keeps each AES byte position in one v128 byte, with independent blocks in that byte's eight bits. This enables constant immediate byte shuffles for the linear layer. Applying round-dependent fixsliced permutations removes separate ShiftRows from rounds 1 through 9. This is the selected bounded candidate.
- Algebraic GF inversion for every byte was not selected. It would introduce a separate arithmetic S-box implementation and proof surface; the existing pinned Boolean circuit is already available and fully checked.

These are source-level design choices, not measured IC rankings. The candidate has capacity for eight real blocks; four padded blocks cannot be assumed to beat the selected AES64 control. Root can pair independent garbler gates/tree nodes to fill all eight lanes without altering any table bytes.

Source and license

Only `sub_bytes` is adapted from RustCrypto `aes = 0.8.4`, source commit `f2dbee516b4d0cf4cb4f3045d09e35b5fd80087b`, file `aes/src/soft/fixslice32.rs`, SHA256 `c69c0fa430cb62c4d88a13d5c3387202e1962b47978a6a7026bd34789f2d2577`. The raw pinned source was downloaded and matches the repository vendor file byte-for-byte. Its MIT and Apache-2.0 licenses already exist at `crypto/algo/aes/vendor/LICENSE-MIT` and `LICENSE-APACHE`.

Every S-box gate expression and output assignment is unchanged. The signature is generalized from a u32 slice to an eight-element Copy/XOR/AND array, and the redundant length assertion is removed. The Boolean program contains 81 XOR and 32 AND expressions; this is a static source count, not a Wasm/IC instruction estimate. It omits four output NOTs exactly as the upstream encryption kernel does.

The remaining key schedule, fixed byte shuffles, transpose and ownership wrappers are new local code derived from FIPS AES equations. Background references:

- [FIPS 197](https://csrc.nist.gov/pubs/fips/197/final): AES rounds and AES-128 key expansion.
- [SP 800-38A](https://csrc.nist.gov/pubs/sp/800/38/a/final): F.1.1 AES-128 ECB known answers.
- [Kasper–Schwabe, 2009](https://eprint.iacr.org/2009/129.pdf): eight-block byte-position bitslicing. Its native CPU timings are not used as IC evidence.
- [Fixslicing AES-like Ciphers](https://eprint.iacr.org/2020/1123.pdf): round-dependent linear-layer representation.
- [Rust wasm64 intrinsics](https://doc.rust-lang.org/core/arch/wasm64/): SIMD128 Boolean arithmetic and constant immediate byte shuffles.

Correctness argument

Let B[b,j,p] denote bit p of byte j in input block b. `orthogonalize` swaps block-index bits and within-byte bit-position bits in three fixed swapmove stages. Its result Q[p].byte[j].bit[b] equals B[b,j,p]. Each swapmove is an involution, the swapped index-bit pairs are disjoint, and applying the transpose twice restores all bytes. u16 lane shifts are safe here because the masks discard cross-byte right-shift bits and left-shift inputs never have a live bit that can cross a byte boundary. Every one of the 1,024 input basis bits was checked against this exact map in the source model.

The unchanged XOR/AND program therefore computes 128 independent S-box instances simultaneously. The upstream omitted NOT mask is 0x63 in each byte. It is applied explicitly during generic-key SubWord. For encryption it is absorbed into round keys 1 through 10: ShiftRows preserves a bytewise uniform constant, and MixColumns maps four equal bytes c to c because 2c XOR 3c XOR c XOR c equals c. Thus adding 0x63 to the corresponding round key exactly restores the full AES S-box.

For the linear layer let S be AES ShiftRows, R be rotation to the next row within each column, and P_r = S^(-r). Ordinary AES MixColumns satisfies

    MC(a) = R(a) XOR R^2(a XOR R(a)) XOR xtime(a XOR R(a)).

The candidate maintains P_r times the logical AES state after round r and replaces R by R_r = P_r R P_r^-1. Since the S-box commutes with byte permutations, round r's transformed linear layer is

    P_r MC S P_(r-1)^-1 = P_r MC S^r.

This is exactly the conjugated MixColumns implemented by the fixed shuffle immediates. Keys 1 through 9 are encoded with P_r. After round 9 the physical state is S^-1 times the logical state; applying S^2 before the final S-box yields the final required S, and the ordinary round-10 key completes AES. The source model independently compares every round class against byte-matrix MixColumns/ShiftRows equations.

Therefore ciphertext bytes are standard AES-128 for every key and input. Substituting the public-zero-key owner into the unchanged GC hash preserves `AES_0(double(L) XOR LE128(t)) XOR double(L) XOR LE128(t)`. GF doubling, tweaks, gate equations, `TG || TE`, and the frozen suite are unchanged. The source model also checks all 12 frozen GC hash vectors, all 8 exact half-gate tables, and all 32 evaluator results, including paired eight-real-block garbler batches.

Constant-time and erasure boundary

All key/data operations use XOR, AND, fixed shifts, fixed shuffles and fixed-index reads/writes. The only branches/indices/work counts depend on public array width, round, bit and byte indices. Generic key expansion uses the same table-free S-box; no secret byte is used as a lookup index. There are no data-dependent variable-time multiply/divide operations.

The private general-key schedule and named state/key/plane scratch use `zeroize` guards or explicit `Drop`. `V` implements `DefaultIsZeroes` because its `Default` is the all-zero vector; the pinned zeroize blanket implementation overwrites it with a volatile whole-value zero write and compiler fence. The public static zero schedule needs no secret wipe. Original keys and caller buffers remain caller-owned. This does not guarantee erasure of every compiler-generated copy, register or stack temporary.

Qualification already completed

`python3 /dev/shm/gc-aes-simd-r3-20261031/check_model.py` passed against OpenSSL 3.4.3 and independent GF(2^8) inversion/FIPS equations. Its model reads the candidate's actual S-box expressions and actual wasm/native shuffle immediates. Coverage is 1,024 transpose basis bits, all 256 S-box inputs, 2,048 linear-layer blocks, 7,680 general-key candidate blocks across 256 keys and widths 1/2/4/8 including reversed lanes, 512 public-zero-key blocks, FIPS known answers and all frozen GC fixtures. This is source-model evidence; it does not execute the Rust candidate.

Crate tests are supplied but unexecuted by this agent. Root owns all compilation and should run the candidate's native tests against the registry AES oracle before actual Wasm byte probes and matched instruction measurements. No native timing, extrapolated operation counts or source-count-to-IC conversion has been presented as a successful measurement.

Root integration

1. Review/apply the focused patch. Feature `simd128` adds no dependency version or registry package; zeroize 1.9.1 is already locked.
2. Run `cargo test --manifest-path crypto/Cargo.toml -p cdk-rsx-crypto-aes --features simd128 --locked --offline` with the root-owned cache/target. The tests exercise both general and public-zero owners, all eight borrowed/in-place APIs, FIPS/SP vectors, random/bit corpora, exact transpose lanes and unaligned sentinels.
3. Add an opt-in GC feature selecting `aes32::ZeroKeyAes128Simd` (the existing dependency alias can continue pointing at this crate). Move `fixslice32` selection from that dependency's always-on feature list into the existing `aes32` feature so the SIMD-only profile need not compile unused u32 arithmetic. Keep GC `aes32` and SIMD selection mutually exclusive, while the reusable AES crate may expose both named types.
4. The hasher binds the ZST once in `GateHasher::new`; hash and gate kernels call borrowed in-place two/four/eight methods. Preserve existing GF arithmetic, tweaks, feedforward, `TG || TE` ordering and instrumentation counts. No suite/profile byte change is needed.
5. If pairing independent gates to fill eight lanes, produce inputs in the same per-gate [a0,a1,b0,b1] ordering; evaluate each returned hash in its original equation. Keep a caller-supplied borrowed batch API, not an application graph/session cache.
6. Measure one/two/four/eight real-block primitives plus unchanged complete garble/evaluate/equality populations. Retain whole checked updates, preparation/public-zero setup distinction, page fees and exact byte probes. Select defaults from measured complete calls.
