Opt-in narrow AES candidate

The source/probe patch is `narrow-vpaes.patch`, SHA256 `79e49dd4f3c39f4594372c28b70add41a0d36f88b7a4ff8dca4c170e68e8bb3c`. `git apply --check` and the proposed host runner's Node syntax check pass. Main sources, Cargo/lockfiles/caches, prepared artifacts and PocketIC were untouched. Current-doc and run.sh changes are left to the root/docs owner.

Feature selection is explicit:

- Reusable AES: `simd128-vpaes` implies existing `simd128`.
- GC and benchmark: `aes-narrow` implies existing `aes-simd` and forwards the optional AES feature.
- The host variant string records `+aes-narrow`; replies and existing endpoint schemas are unchanged.

Without the new flag, the qualified SIMD implementation/profile is unchanged. With it, only one/two-block methods use the new byte-vector kernel. Four/eight-block calls keep the qualified Boolean/fixsliced equations. Public type and borrowed/in-place APIs remain the same. The optional implementation ID is `openssl-vpaes-rustcrypto-aes128-simd128-hybrid-v1`; the existing ID remains selected without the flag. AES bytes, the GC suite, doubling, tweaks and half-gate equations do not change.

Source and mathematical argument

The new S-box adapts OpenSSL vpaes, tag 3.4.3, commit `474f0e27bc6b23bbc3ae18543ede9315adfddf1a`. The six 16-byte inversion/input/output tables are copied byte-for-byte. Full pinned upstream source, Apache-2.0 license and identity receipt are preserved under the proposal's `vendor/vpaes`; the source records Mike Hamburg's original 2009 public-domain core.

The input nibble map, GF(16) inversion core and output nibble map yield the ordinary AES S-box XOR 0x63 for every byte. All generated indices are 0..15 or 0x80..0x8f; both Wasm swizzle and SSSE3 PSHUFB return zero for the latter. The ordinary AES round key absorbs 0x63, which ShiftRows and MixColumns preserve when uniform across bytes. The kernel uses ordinary FIPS ShiftRows/MixColumns and exact AES-128 round order.

Public-zero narrow calls read an independently generated 176-byte compact schedule. General-key narrow calls recombine fixed bits from their existing private 1,408-byte expanded schedule and undo its public row permutation. General-key construction, representation and Drop are unchanged; there is no additional secret schedule owner.

Secret scratch is 32 bytes for one block or 48 bytes for two: one/two guarded state vectors and one reusable guarded round-key vector. Each owner wipes on return/unwind. Public table vectors contain no secrets. As before, no guarantee covers all compiler-generated copies or registers.

Execution assumption

The optional Wasm path's constant-time claim requires hardware register-swizzle lowering. Wasmtime/Cranelift source at commit `7bac2c2775808aaec5d4aa5627a5e447b51102cf` uses PSHUFB on supported x86 hosts; without SSSE3 it may call a software builtin with a secret-dependent branch and indexed memory lookup. These pinned source files and independent download hashes are recorded in `research/independent-primary-source-verification.json`. They do not establish the measured PocketIC binary's JIT output. No runtime host detection or universal-host guarantee is added.

Native emulation uses a fixed public 16-entry masked scan per byte, with no secret-indexed address or branch in source. The baseline feature never uses secret swizzle indices and remains available unchanged.

Validation and size scope

`check_hybrid.py` reads the proposed Rust S-box expressions, exact nibble table bytes and shuffle immediates. The independent GF(2^8)/FIPS and native OpenSSL model passes all 256 S-box inputs, all 256 swizzle selectors, 8,010 real narrow AES blocks across distinct/random/bit keys and widths 1/2, the preceding wide/transpose anchors, and all frozen GC hashes/tables/evaluator results. Receipts are `research/hybrid-model-results.json` and `research/model-results.json`. Existing generic-key typed Rust tests remain, with two added exhaustive narrow-helper tests; this agent has not compiled them.

The schema-preserving Wasm probe extension compares generic `encrypt_block`, `encrypt_two` and both in-place variants directly with the pinned AES32 oracle, while retaining the existing generic eight-lane checks. Returned ciphertexts remain the original AES32 probe outputs.

Explicit new constant arrays total 272 bytes: 96 S-box bytes plus 176 public-zero round-key bytes. Prepared Wasm/code/data size deltas remain unmeasured. The S-box has 9 swizzles, 7 XORs, 4 ANDs and 2 shifts; local IC source charges these 24 operator units, excluding operand traffic, loads, loops, key decoding, wiping, layout and pages. This source subtotal is not a measured PocketIC cost or predicted saving.

Root validation command: `cargo test --manifest-path crypto/Cargo.toml -p cdk-rsx-crypto-aes --features simd128-vpaes --locked --offline`. Root then owns actual-Wasm narrow/generic byte probes, hardware-lowering qualification, size receipts and matched complete IC calls. Canonical candidate builds select `aes-narrow` alongside the already chosen PRG features.
