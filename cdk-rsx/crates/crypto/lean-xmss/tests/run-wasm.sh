#!/usr/bin/env bash
# Execute the native assertion suite in Node with actual Wasm SIMD128.
set -euo pipefail
crate=$(cd "$(dirname "$0")/.." && pwd)
probe=$(mktemp -d "${TMPDIR:?source tools/env.sh}/xmss-wasm.XXXXXXXX")
trap 'rm -rf -- "$probe"' EXIT
export LEAN_XMSS_VALID LEAN_XMSS_INVALID
LEAN_XMSS_VALID=$(realpath "${1:?expected valid records}")
LEAN_XMSS_INVALID=$(realpath "${2:?expected invalid records}")
lock="$crate/../../../Cargo.lock"
cp "$lock" "$probe/Cargo.lock"
cat > "$probe/Cargo.toml" <<TOML
[workspace]

[package]
name = "xmss-probe"
version = "0.1.0"
edition = "2024"

[lib]
path = "$crate/tests/verify.rs"
crate-type = ["cdylib"]

[dependencies]
cdk-rsx-crypto-lean-xmss = { path = "$crate", features = ["wasm-simd"] }
TOML
# Cargo prunes the SDK lock to the dependencies of the freestanding test.
cargo metadata --offline --format-version 1 --manifest-path "$probe/Cargo.toml" >/dev/null
python3 - "$lock" "$probe/Cargo.lock" <<'PY'
import sys, tomllib
def external(path):
    with open(path, "rb") as f:
        return {(p["name"], p["version"], p["source"], p.get("checksum"))
                for p in tomllib.load(f)["package"] if "source" in p}
if external(sys.argv[2]) - external(sys.argv[1]):
    sys.exit("probe resolved dependencies outside the SDK lock")
PY
for target in wasm32-unknown-unknown wasm64-unknown-unknown; do
    flags=()
    if [[ $target == wasm64* ]]; then flags=(-Zbuild-std=std,panic_abort); fi
    RUSTFLAGS="-Ctarget-feature=+simd128 -Cpanic=abort" cargo build --manifest-path "$probe/Cargo.toml" \
        --locked --offline --release --target-dir "$probe/target" --target "$target" "${flags[@]}"
    file="$probe/target/$target/release/xmss_probe.wasm"
    if command -v llvm-objdump >/dev/null; then
        llvm-objdump -d "$file" > "$probe/$target.dis"
        grep -q 'v128.xor' "$probe/$target.dis"
    fi
    node --input-type=module - "$file" "$target" <<'JS'
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
const bytes = readFileSync(process.argv[2]);
const instance = new WebAssembly.Instance(new WebAssembly.Module(bytes), {});
instance.exports.verify_wasm();
console.log(process.argv[3], "passed", createHash("sha256").update(bytes).digest("hex"));
JS
done
