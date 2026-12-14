#!/usr/bin/env bash
# Standalone diagnostic only. Both SDK sources use the same local harness.
set -euo pipefail
if [[ $# != 3 ]]; then
    echo "Usage: bash estimate.sh POCKET_IC CONTROL_COMMIT CANDIDATE_COMMIT" >&2
    exit 2
fi
root=$(git rev-parse --show-toplevel)
d="$root/benches/crypto/cases/src/keccak"
control=$(git rev-parse --verify --end-of-options "$2^{commit}")
candidate=$(git rev-parse --verify --end-of-options "$3^{commit}")
mkdir -p "$root/tmp"
r=$(mktemp -d "$root/tmp/keccak-pair.XXXXXXXX")
echo "Scratch directory $r"
cp -- "$1" "$r/pocket-ic"
cd "$root"
export CARGO_TARGET_DIR="$r/meter-target" TMPDIR="$r/temp"
source tools/env.sh
rustc -vV
node --version
wasm2wat --version
# Read the exact standalone catalog without starting a replica or server.
echo "6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6  $r/pocket-ic" | sha256sum --check
mkdir "$r/meter"
cp cdk-rsx/Cargo.lock "$r/meter/"
cat > "$r/meter/Cargo.toml" <<TOML
[workspace]
[package]
name = "meter"
version = "0.0.0"
edition = "2024"
[[bin]]
name = "meter"
path = "$d/estimate.rs"
[dependencies]
wasmparser = { version = "=0.262.0", default-features = false, features = ["std", "simd"] }
wasm-encoder = { version = "=0.262.0", features = ["wasmparser"] }
TOML
export KECCAK_COST_RS="$r/meter/weights.rs"
LD_LIBRARY_PATH= "$r/pocket-ic" explain --rule ic.wasm.static.v1 | python3 -c '
import hashlib, json, os, sys
catalog = json.load(sys.stdin)
if catalog["full_catalog_sha256"] != "593a25a7fca34ea95347c764ae7d87034c3ae7267796490c3daef528cfe9d8f8":
    sys.exit("Unexpected catalog")
code = catalog["wasm_instruction_cost_model"]["source"]["code"]
if hashlib.sha256(code.encode()).hexdigest() != "f38dcb6f1882d16faeefd79034c2e13266518dcdb36deadc1e0e3fc7bde08188":
    sys.exit("Unexpected instruction cost function")
with open(os.environ["KECCAK_COST_RS"], "w") as out:
    out.write(code.replace("wirm::wasmparser", "wasmparser"))'
(
  cd "$r/meter"
  cargo metadata --format-version 1 --offline > metadata.json
  cargo build --offline --locked
)
for variant in control candidate; do
  rev=$control
  if [[ $variant == candidate ]]; then rev=$candidate; fi
  git rev-parse "$rev" "$rev:cdk-rsx" "$rev:cdk-rsx/crates/crypto/hash"
  dir="$r/$variant"
  mkdir -p "$dir/probe"
  git archive "$rev" cdk-rsx | tar -xf - -C "$dir"
  cp "$dir/cdk-rsx/Cargo.lock" "$dir/probe/"
  cat > "$dir/probe/Cargo.toml" <<TOML
[workspace]
[package]
name = "hash-a-probe"
version = "0.0.0"
edition = "2024"
[lib]
path = "$d/shape_probe.rs"
crate-type = ["cdylib", "rlib"]
[dependencies]
cdk-rsx-crypto-hash = { path = "../cdk-rsx/crates/crypto/hash" }
cdk-rsx-crypto-bench-api = { path = "$root/benches/crypto/api" }
[profile.release]
opt-level = 3
panic = "abort"
lto = "thin"
codegen-units = 1
TOML
  (
    cd "$dir/probe"
    export CARGO_TARGET_DIR="$dir/target"
    cargo metadata --format-version 1 --offline > metadata.json
    cargo metadata --format-version 1 --offline --locked > /dev/null
    export RUSTFLAGS="-C target-feature=+simd128"
    for bits in 32 64; do
      extra=()
      if [[ $bits == 64 ]]; then extra=(-Zbuild-std=std,panic_abort); fi
      target="wasm$bits-unknown-unknown"
      cargo build --offline --locked --release --target "$target" "${extra[@]}"
      bin="$dir/probe$bits.wasm"
      cp "$CARGO_TARGET_DIR/$target/release/hash_a_probe.wasm" "$bin"
      sha256sum "$bin"
      wasm2wat --enable-memory64 "$bin" > "$dir/probe$bits.wat"
      "$r/meter-target/$CARGO_BUILD_TARGET/debug/meter" "$bin"
    done
  )
done

for bits in 32 64; do
    echo "wasm$bits"
    node --no-liftoff "$d/estimate.mjs" "$r/control/probe$bits.wasm" "$r/candidate/probe$bits.wasm"
done
