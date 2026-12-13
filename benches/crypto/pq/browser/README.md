# Chromium wasm32 smoke test

This benchmark fixture uses only public test inputs. It runs a standalone
SIMD128 module in headless Chromium and makes no IC calls. It checks correctness
without measuring performance.

After fetching the [benchmark workspace](../../Cargo.toml) dependencies,
run from the repository root with the pinned
toolchain's `wasm32-unknown-unknown` target installed. Set `CHROMIUM` to the
browser executable if `chromium` is absent from PATH.

```sh
mkdir -p tmp
run="$(mktemp -d "$PWD/tmp/pq-browser.XXXXXXXX")"
export CARGO_TARGET_DIR="$run/target" TMPDIR="$run/temp"
source tools/env.sh
RUSTFLAGS="-Ctarget-feature=+simd128" cargo build \
  --manifest-path benches/crypto/Cargo.toml -p cdk-rsx-crypto-pq-browser \
  --release --features simd128-ntt --target wasm32-unknown-unknown --offline --locked
python3 benches/crypto/pq/browser/run.py \
  "$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/cdk_rsx_crypto_pq_browser.wasm"
```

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
