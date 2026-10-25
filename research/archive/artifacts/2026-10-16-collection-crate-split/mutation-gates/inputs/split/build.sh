#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
REPO="$(cd "$HERE/../../../.." && pwd)"
LABEL="$1"
SOURCE="$(realpath "$2")"
python3 "$HERE/prepare.py" "$LABEL" "$SOURCE"
APP="$HERE/builds/$LABEL"
OUT="$HERE/inputs/$LABEL"
mkdir -p "$OUT"
source "$REPO/ver1/tools/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target"
export TMPDIR="$REPO/bench/tmp"
HOST="$ICRUSTMEM_HOST_TARGET"
TOOL="$CARGO_TARGET_DIR/$HOST/release/cdk-rsx-wasm"
cd "$APP"
RUSTFLAGS='' cargo generate-lockfile --offline
python3 "$HERE/verify-registry-lock.py" "$APP/Cargo.lock" "$OUT/registry-lock-check.json"
python3 "$HERE/fingerprint.py" record "$OUT/source-before.json" "$SOURCE" "$APP"
RUSTFLAGS='' cargo build --manifest-path "$SOURCE/ver1/Cargo.toml" --locked -p cdk-rsx-wasm --release --target "$HOST"
cp "$TOOL" "$OUT/cdk-rsx-wasm"
TOOL="$OUT/cdk-rsx-wasm"
RUSTFLAGS='' cargo test --locked -p rsx-mutation-gates-canister --target "$HOST"
RUSTFLAGS='' cargo test --locked -p rsx-mutation-gates-canister --features stable --target "$HOST"
RUSTFLAGS='' cargo build --locked -p rsx-mutation-gates-canister --bin candid --release --target "$HOST"
cp "$HERE/runner.bin" "$OUT/runner"
"$CARGO_TARGET_DIR/$HOST/release/candid" > "$OUT/interface.did"
source "$REPO/ver1/tools/wasm-retain/env.sh"
export CARGO_TARGET_DIR="$REPO/bench/target"
export TMPDIR="$REPO/bench/tmp"
for PLACEMENT in retained stable; do
    EXTRA=()
    if [[ "$PLACEMENT" == stable ]]; then EXTRA+=(--features stable); fi
    cargo build --locked -Zbuild-std=std,panic_abort -p rsx-mutation-gates-canister --lib --release --target wasm64-unknown-unknown "${EXTRA[@]}"
    "$TOOL" prepare "$CARGO_TARGET_DIR/wasm64-unknown-unknown/release/rsx_mutation_gates_canister.wasm" "$OUT/$PLACEMENT.wasm" --candid "$OUT/interface.did"
    "$TOOL" check-candid "$OUT/$PLACEMENT.wasm" "$OUT/interface.did"
    "$TOOL" inspect "$OUT/$PLACEMENT.wasm" > "$OUT/$PLACEMENT.inspect.json"
done
rustc -Vv > "$OUT/toolchain.txt"
python3 "$HERE/fingerprint.py" verify "$OUT/source-before.json" "$SOURCE" "$APP"
cp "$OUT/source-before.json" "$OUT/source-after.json"
cp "$APP/prepared.json" "$OUT/prepared.json"
cp "$REPO/ver1/tools/env.sh" "$OUT/compiler-env.sh"
cp "$REPO/ver1/tools/wasm-retain/env.sh" "$OUT/wasm-retain-env.sh"
cp "$REPO/ver1/rust-toolchain.toml" "$OUT/rust-toolchain.toml"
cp "$HERE/build.sh" "$HERE/prepare.py" "$HERE/fingerprint.py" "$HERE/verify-registry-lock.py" "$HERE/baseline-registry-lock.json" "$OUT/"
python3 - "$OUT" <<'PYSHA'
import hashlib,json,sys
from pathlib import Path
out=Path(sys.argv[1])
manifest={p.name:hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(out.iterdir()) if p.is_file()}
(out/"sha256.json").write_text(json.dumps(manifest,indent=2)+"\n")
PYSHA
