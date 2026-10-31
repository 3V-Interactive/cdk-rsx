Scratch-only Wasm SIMD128 ChaCha experiment, 31 October 2026.

The agent did not modify main source, Cargo manifests, caches or builds. The
root may apply proposal.patch after the canonical scalar run ends; the patch
already includes wasm_simd.rs, so no second copy operation is needed.

Proposal files:
  wasm_simd.rs: actual Wasm32/Wasm64 v128 source, private optional backend.
  proposal.patch: minimal PRG lib imports/module gate plus default-off feature,
                  and the complete new module. No new crate/dependency.
  verify.py + verification.json: source-derived lane math/KAT proof, not execution.
  frozen-source-hashes.txt: main lib/Cargo/tests at proposal preparation.

Construction and bytes:
  All existing Profile IDs, per-round KDF contexts, master/session key derivation,
  LE64(query)||purpose||zero3 nonce, IETF32-bit counter and 8/12/20 round counts
  remain unchanged. No OT or garbled-circuit suite bytes are changed.
  The module supplies the existing cipher traits and buffering wrapper. Public
  Session/Stream API, private u64 byte-domain guard, chunking and overwrite path
  remain the same. On native targets the feature retains upstream RustCrypto.

SIMD lane mathematics:
  One block: four v128 rows each contain four adjacent ChaCha state words.
  A vector quarter round performs four independent column rounds. Before the
  diagonal quarter round, rotate row b's lanes left1, c left2, d left3; restore
  with b left3, c left2, d left1. Repeat R::COUNT double rounds and add input.
  Four blocks: sixteen v128s, each containing the same word from four independent
  blocks; word12 holds counter+[0,1,2,3], other words are splats. Perform the
  ordinary column and diagonal word schedules lane-wise. After feedforward,
  four fixed 4x4 transposes arrange each lane as a contiguous64-byte block.
  Rotations are LEFT, not the right rotations used by BLAKE3. Left8 uses
  bytes[3,0,1,2] within each u32; left16 uses[2,3,0,1]. Left7/12 use shift+OR.

Safety and cleanup boundaries:
  The crate lint becomes deny(unsafe_code), with allow only on the optional,
  target-gated wasm_simd module. Unsafe operations are bounded intrinsic
  loads/stores and volatile scratch wiping, not unconstrained pointer APIs.
  Every state load addresses row0..3 of initialized state[16] (16 bytes each).
  Every output store addresses row0..3 of a typed64-byte block; four-block
  output is a typed ParBlocks<U4> of those blocks. v128_load/store permit
  unaligned access; no alignment assumption is added for the u32 state.
  SecretVectors<N> always has N initialized v128 slots. Drop volatile-writes
  zero to those live slots and issues compiler_fence. Core's owned state[16]
  zeroizes on drop. Existing wrapper/zeroize owns its remaining keystream bytes.
  Compiler-generated copies/registers are not promised wiped, same as baseline.
  Runtime-counter admission remains in the existing private Stream guard:
  after its last legal block, counter wrap cannot authorize another block.
  Four-block generation is reached only when four complete blocks are admitted.

Source provenance/patterns:
  RustCrypto stream-ciphers6b236b758a0279f64d777797514813b2cb572c8b,
  chacha20/src/backends/neon.rs (row permutations), avx2.rs (four-block trait
  interface) and soft.rs (ARX/counter reference), MIT OR Apache-2.0.
  https://github.com/RustCrypto/stream-ciphers/tree/6b236b758a0279f64d777797514813b2cb572c8b/chacha20/src/backends
  Existing local BLAKE3 Wasm SIMD source supplies the already-qualified
  intrinsic naming/load/store conventions, not its differing round function.

Qualification status:
  PASS:1824 independent scalar-vs-vector-emulated block comparisons over
  8/12/20 rounds, diverse keys/nonces and counters through u32MAX.
  PASS:all88 pinned upstream Botan vectors, including positions ending at2^38.
  The verifier parses actual rotation masks, row permutations, quarter-round
  schedules and transpose masks from this Rust candidate and hashes the source.
  Rustfmt parses this module. NO Cargo/native/Wasm compilation or performance
  measurement was run by this agent; no SIMD execution claim follows.

Bounded next root run:
  Apply feature and compile native existing tests (fallback baseline), then
  compile actual Wasm and run byte-exact reference/KAT probes on all profiles.
  Specifically include positionMAX_BYTES-257 +257bytes (one cached byte then
  four final full blocks), last partial block, empty terminal and reject-before-
  write overflow. Inspect emitted SIMD for all relevant paths. Reuse the same
  bounded24 PRG performance populations against scalar and BLAKE3 controls.
  Measure short-secret32 and bulk separately; the result may still lose.

Candidate source SHA-256: 32220d87d6091f069f0ccfa0bc59f0afc2dc5d503a1464fe9af5641e0d948699
