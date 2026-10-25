#!/usr/bin/env bash
# Build real wasm64 canisters, install them, and call their Candid APIs in PocketIC.
set -euo pipefail
source "$(dirname "$0")/env.sh"
export POCKET_IC_BIN="${POCKET_IC_BIN:-$TMPDIR/pocketic16/pocket-ic}"
if [[ ! -x "$POCKET_IC_BIN" ]]; then
  python3 - "$POCKET_IC_BIN" <<'PY'
import gzip, pathlib, platform, sys, urllib.request
assert platform.system() == 'Linux' and platform.machine() == 'x86_64', 'provide POCKET_IC_BIN for your platform'
p = pathlib.Path(sys.argv[1])
p.parent.mkdir(parents=True, exist_ok=True)
url = 'https://github.com/dfinity/pocketic/releases/download/16.0.0/pocket-ic-x86_64-linux.gz'
p.write_bytes(gzip.decompress(urllib.request.urlopen(url).read()))
p.chmod(0o755)
PY
fi
bash "$ICRUSTMEM_VER1/tools/wasm-retain/build-apps.sh"
cd "$ICRUSTMEM_VER1"
cargo run --manifest-path tests/apps/Cargo.toml --release
