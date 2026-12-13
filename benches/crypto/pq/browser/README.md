# Chromium wasm32 smoke test and worker benchmark

Use disposable test keys only. The import-free Wasm fixture runs locally in
headless Chromium. It makes no IC calls and exposes no SDK client API.

Run from the repository root with the pinned toolchain's
`wasm32-unknown-unknown` target and the locked [benchmark workspace](../../Cargo.toml)
dependencies installed. Set `CHROMIUM` to the browser executable if
`chromium` is absent from PATH.

```sh
mkdir -p tmp
run="$(mktemp -d "$PWD/tmp/pq-browser.XXXXXXXX")"
export CARGO_TARGET_DIR="$run/target" TMPDIR="$run/temp"
source tools/env.sh
wasm=wasm32-unknown-unknown/release/cdk_rsx_crypto_pq_browser.wasm
RUSTFLAGS="-Ctarget-feature=-simd128" cargo build \
  --manifest-path benches/crypto/Cargo.toml -p cdk-rsx-crypto-pq-browser \
  --release --target-dir "$run/scalar" --target wasm32-unknown-unknown --offline --locked
RUSTFLAGS="-Ctarget-feature=+simd128" cargo build \
  --manifest-path benches/crypto/Cargo.toml -p cdk-rsx-crypto-pq-browser \
  --release --target-dir "$run/simd" --features simd128-ntt \
  --target wasm32-unknown-unknown --offline --locked
python3 benches/crypto/pq/browser/run.py "$run/scalar/$wasm" \
  --simd "$run/simd/$wasm" --workers 100 --repeat 10
```

## Paired worker comparison

The runner checks both modules against known answers before measurement.
It serves only the test page, scripts and modules on a temporary loopback
origin with cross-origin isolation. Each arm gets a fresh dedicated worker
per trial. The order alternates. The page generates one 32-byte test seed
per pair with `crypto.getRandomValues` and checks that both builds return
the same public key. The worker calls the same RNG independently for 32 fresh
bytes per hedged signature. Seeds and signing randomness never enter reports.

The page signs 256-byte messages with the eight-byte context `pq-bench`.
Message bytes initially equal their offsets. The first four encode the
zero-based signature number across trials in little-endian order. The page
returns every public key and signature with the original input to the
worker for streaming SDK and independent RustCrypto verification.
The [SIMD option](../../../../cdk-rsx/crates/crypto/mldsa/README.md#optional-simd128-transforms)
selects public verification code. Both builds use the same signing backend.

The JSON summary reports nearest-rank percentiles and maxima in milliseconds
except for linear memory in bytes. `ready` includes worker creation through
the first reply. `load` includes uncached loopback fetch, compilation and
instantiation inside the worker. Browser code caches and tiering can persist.
Key generation includes dropping the generated secret. Import regenerates
the key and checks its public half. Worker signing includes RNG and scratch
cleanup. Round trips also include message staging, output copies, scheduling
and transferable buffers. `transfer` is a separate 264-byte request and
2,420-byte echo reply without crypto. No control time is subtracted.
The page observes long tasks during the trials. Linear memory capacity
excludes JS, JIT code and process overhead.

Before timing, the runner tests malformed imports and signatures, altered
messages, contexts and keys, partial RNG failure, cancellation before release,
a real page reload and recovery. Closing a worker drops the key, checks that
signing fails, overwrites and scans the entire Wasm memory, then terminates
the worker. Abrupt termination has no such erasure guarantee. Independent
review of compiled secret operations remains open.

## Smoke test alone

Run `python3 benches/crypto/pq/browser/run.py "$run/simd/$wasm"`.
Omit `--features simd128-ntt` for scalar ML-DSA public transforms. Use
`--features simd128-ntt,mlkem-simd128` to exercise both the ML-DSA transforms
and X-Wing's opt-in ML-KEM arithmetic on the same vectors.
The runner prints the Chromium version, module size, SHA-256 and completed
checks. It opens a temporary local page with a fresh profile and fails on
imports, traps, missing exports, false results or an incomplete run.

- Keccak-256 checks the Ethereum digest of `abc` and two distinct streams.
  SHAKE128 and SHAKE256 compare 512 bytes per stream against NIST and
  RustCrypto, crossing rate boundaries during absorption and squeezing.
- ML-DSA-44 checks both key encodings for ACVP keyGen 1 and verifies sigGen
  6 and 182 with all four verifiers. Those cases lack compact signing seeds.
  The SDK and RustCrypto use the keyGen 1 seed and each case's message, context
  and signing mode to compare full deterministic and hedged signatures.
- SLH-DSA-SHAKE-128s checks all 14 ACVP verdicts with fixed and paired hashing.
  The signing check expands the seeds for deterministic case 214 and hedged
  case 526 and compares full signatures to ACVP.
  Both ML-DSA and SLH-DSA also reject changed messages, contexts, signature
  bytes and short signatures before rechecking the valid inputs.
- `verify_kat` and `sign_kat` reuse the [leanSPHINCS example](../../../../cdk-rsx/crates/crypto/lean-sphincs/examples/lean_sphincs_kat.rs).
  They check all three verification paths, a bit flip, truncation and the complete
  leanVM public key and signature produced by prepared signing.
- leanXMSS checks the upstream answer and independent mixed SIMD verdicts.
- X-Wing checks all three draft 11 answers, including public keys, ciphertexts
  and shared secrets through ordinary and prepared decapsulation.
