# Keccak-256 and streaming SHAKE on two Wasm lanes

13 December 2026. Package A added a scalar Keccak-f[1600] implementation,
a paired SIMD128 implementation and short fixed-array paths to the
[hash crate](../../../../cdk-rsx/crates/crypto/hash/README.md). All tested
outputs matched on native Rust and standalone wasm32 and wasm64 in Node.
The Ethereum API still uses RustCrypto. ML-KEM keeps its existing backend.
See the [installed hash results](../2026-12-13-pq-ic/README.md) and
[complete signature updates](../../benchmarks/2026-12-13-post-quantum.md).

## Scope and identities

The unified base was `d120b1bb73b371f18d64f4fc6f6ead2dde46ef7a`.
The implementation commit was `d6fca7ca2d90eb79f90f9057925aba40c76b3227`.
The following Git objects identify the source even if the integration commit
also changes the registry, workspaces or other families.

| Object | Git ID |
| --- | --- |
| SDK tree | `84d806d49aeb2dd2f8b4a2994223d4a4c80a2c69` |
| Hash family tree | `ffcc387ca1562bc9b7ff82cd6e735d13125c8043` |
| Vendor BLAKE3 tree | `8462d7b7347a587388064c40401053b13295ecb7` |
| Benchmark API tree | `636ff435905b127f40e4262f2b4688246d7f2110` |
| [Cohort adapter](../../../../benches/crypto/cases/src/keccak.rs) | `40fa6efa973f4a4c189184a1b5bc5ed5d834acb2` |
| [Standalone probe](../../../../benches/crypto/cases/src/keccak/wasm_probe.rs) | `66982a8274e203761db32073221ea92fd5ffcbb4` |

The SDK lock SHA-256 was
`fb536a893ec750bc5d0318d4219dd94e81ca4b07aee33a11632b9c23b485e867`.
The isolated probe lock seeded from it had SHA-256
`c9994e89e107a0840ede82b1681bfbb6737da9afb4b8eb4b63aa2730d1a8e3dd`.
The compiler was nightly-2026-10-15, Rust
`7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3, on
x86_64-unknown-linux-gnu. Node was v24.22.3 and WABT was 1.0.36.

The [new code](../../../../cdk-rsx/crates/crypto/hash/src/keccak/permutation.rs)
implements the [FIPS 202](https://nvlpubs.nist.gov/nistpubs/fips/nist.fips.202.pdf)
rounds directly. The unmodified controls use RustCrypto sha3 0.10.9
and keccak 0.1.6 under MIT OR Apache-2.0. The
[control](../../../../cdk-rsx/crates/crypto/hash/provenance/ethereum-keccak.json)
and [vector](../../../../cdk-rsx/crates/crypto/hash/provenance/keccak-shake.json)
records include source revisions, checksums and the NIST example files.

## Checks and limits

- Before the change, 45 native hash tests and five ML-KEM tests passed.
  Afterward, 49 hash tests and one doctest passed both with defaults and
  with default features disabled. The five ML-KEM tests passed with defaults
  and with `simd128-q15`. They exercise the unchanged ML-KEM code.
- Four NIST sample outputs cover every byte of 512-byte SHAKE128 and
  SHAKE256 streams for empty input and 200 bytes of `a3`. Python hashlib
  independently reproduced the extracted values. RustCrypto comparisons
  cover unaligned partitions, both rates, multiple blocks, padding in the
  last byte, empty reads and writes, length mismatch recovery and outputs
  through 840 bytes. Existing Keccak snapshot and continuation tests remain.
- Three native adapter tests checked grouped counts, warm reuse, admission,
  all 20 IDs and rejection after corrupting the last byte in either SIMD
  lane or the odd scalar tail. Direct rustc linkage against Cargo's split
  metadata failed during setup. The isolated Cargo package below passed.
- Each standalone Wasm probe exercised four seeds and 24 input lengths with
  13-byte updates and 17-byte reads, compared each stream to RustCrypto, then
  ran every adapter across ten size/batch settings including 64 B × 100.
  Node executed both binaries. Browser, installed canister, end-to-end
  signatures, dirty pages, peak scratch, timing and IC cost remain unmeasured
  in this experiment.

| Standalone test module | Bytes | SHA-256 |
| --- | ---: | --- |
| wasm32 | 116549 | `7b2b2fe6f65615470c7bc83cac5ec8db09fe7af8b0f15d297e981cf0de6ffb8c` |
| wasm64 | 126536 | `a2871e4d71a812b0735464387f0658b9aa39dadcb1957dadb7e63729299cf59a` |

Both disassemblies have 25 `v128.andnot` operations and 29 pairs of
`i64x2.shl` and `i64x2.shr_u` in the paired round. The scalar round has
29 `i64.rotl` operations. These are static counts. In the wasm64 probe,
both permutation functions copy 192 bytes of round constants to the stack.
Borrowing that table is a possible follow-up if it also appears in the
canonical artifact. The sponge holds 200 bytes per state and a shared
position per pair. Its owned words are zeroized on drop. Amounts above
exclude compiler temporaries, spills, moves and caller storage. No
independent side-channel or cryptographic review has been performed.

## Measurement handoff

The 20 IDs combine a prefix below, a hyphen and one of `baseline`, `scalar`,
`fixed`, `simd2`, `simd2-fixed`. The chosen sizes isolate hash calls.
They omit protocol framing, rejection sampling and chain scheduling.

| Prefix | Output bytes | Suggested input bytes |
| --- | ---: | --- |
| `keccak256` | 32 | 32, 36, 64, 72 |
| `shake128-840` | 840 (five rate blocks) | 34 |
| `shake256-64` | 64 | 32, 64, 66 |
| `shake256-16` | 16 | 64 for paired WOTS chain steps |

Every ID hashes the requested input length. Fixed variants specialize
32, 34, 36, 64, 66 and 72 bytes only. Other lengths use the generic path.
The fixture admits 1–500 records, at most 1 MiB per input and 64 MiB total.
Distinct empty inputs require batch one, and one-byte distinct batches
are capped at 256. Hashes have no invalid-input verdict. Select `valid`.
Inputs, expected bytes and output storage are staged. Each call runs one
group of exactly the requested batch, constructs fresh states and includes
packing, finalization, squeezing, output writes and an odd scalar tail.
The post-clock check compares every byte with RustCrypto for the candidates
and the local scalar for the timed RustCrypto control. Output storage is
cleared after a successful check.

Compare fresh, distinct N100 cohorts in the same canonical artifact, then
N1 and N85 for tails. Run the complete signature verification before
selecting a default. Only independent WOTS chains can advance in parallel.
Use scalar or fixed scalar for a single remaining step. For unequal per-call
lengths the paired stream rejects without modifying either state or output.

After registration in the [shared harness](../../../../benches/crypto/README.md),
an example matched run uses the five 64-byte to 16-byte cases.

```sh
node benches/crypto/run.mjs --artifact "$ARTIFACT" --out "$FRESH_OUT" \
  --pocket-ic "$POCKET_IC" --sizes 64 --batches 100,1,85 \
  --patterns valid --inputs distinct --contexts fresh-message --profiles 0 \
  --cases shake256-16-baseline,shake256-16-scalar,shake256-16-fixed,shake256-16-simd2,shake256-16-simd2-fixed
```

## Reproduce the isolated checks

Run in Bash from the unified root with the pinned compiler and prepared
offline dependencies. The temporary package uses the two local path
dependencies and leaves both shared manifests and locks untouched.

```sh
set -e
mkdir -p tmp
work=$(mktemp -d "$PWD/tmp/keccak.XXXXXXXX")
export CARGO_TARGET_DIR="$work/native" TMPDIR="$work/temp"
source tools/env.sh
cargo test --manifest-path cdk-rsx/Cargo.toml --offline --locked \
  -p cdk-rsx-crypto-hash -p cdk-rsx-crypto-mlkem
cargo test --manifest-path cdk-rsx/Cargo.toml --offline --locked \
  -p cdk-rsx-crypto-hash --no-default-features
cargo test --manifest-path cdk-rsx/Cargo.toml --offline --locked \
  -p cdk-rsx-crypto-mlkem --features simd128-q15

cp cdk-rsx/Cargo.lock "$work/Cargo.lock"
cat > "$work/Cargo.toml" <<TOML
[package]
name = "hash-a-probe"
version = "0.0.0"
edition = "2024"
[lib]
path = "$PWD/benches/crypto/cases/src/keccak/wasm_probe.rs"
crate-type = ["cdylib", "rlib"]
[workspace]
[dependencies]
cdk-rsx-crypto-hash = { path = "$PWD/cdk-rsx/crates/crypto/hash" }
cdk-rsx-crypto-bench-api = { path = "$PWD/benches/crypto/api" }
[profile.release]
opt-level = 3
panic = "abort"
lto = true
codegen-units = 1
TOML
cd "$work"
cargo metadata --offline --format-version 1 > metadata.json
CARGO_TARGET_DIR="$work/adapter" cargo test --offline --locked
export CARGO_TARGET_DIR="$work/wasm" RUSTFLAGS="-C target-feature=+simd128"
for bits in 32 64; do
  extra=()
  if [[ "$bits" == 64 ]]; then extra=(-Zbuild-std=std,panic_abort); fi
  target="wasm$bits-unknown-unknown"
  cargo build --offline --locked --release --target "$target" "${extra[@]}"
  bin="$CARGO_TARGET_DIR/$target/release/hash_a_probe.wasm"
  sha256sum "$bin"
  node - "$bin" <<'JS'
const bytes = require('node:fs').readFileSync(process.argv[2]);
const p = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
for (const seed of [0,5,147,255]) p.verify(seed);
p.verify_cases();
JS
  wasm2wat --enable-memory64 "$bin" > "probe$bits.wat"
  grep -c 'v128.andnot' "probe$bits.wat"
done
```
