#!/usr/bin/env bash
# After source tools/env.sh: generate.sh /path/to/leanVM distinct 100 [--invalid]
# Or: generate.sh /path/to/leanVM trace < records.bin > intermediate.bin
set -euo pipefail
upstream=${1:?expected a clean leanVM checkout}
pin=05d8a464e96ee79132fdfc3ca9323ea6b427f76f
if [[ $(git -C "$upstream" rev-parse HEAD) != "$pin" ||
      -n $(git -C "$upstream" status --porcelain -- crates/{keccak256,lean_xmss}) ]]; then
    echo "expected clean keccak256 and lean_xmss sources at $pin" >&2
    exit 1
fi
shift
build=$(mktemp -d "${TMPDIR:?source tools/env.sh}/lean-xmss.XXXXXXXX")
trap 'rm -rf -- "$build"' EXIT
flags=(--edition 2024 -O -C target-cpu=native --out-dir "$build" -L "$build")
rustc "${flags[@]}" --crate-type rlib --crate-name keccak256 --cfg 'feature="std"' \
    "$upstream/crates/keccak256/src/lib.rs"
rustc "${flags[@]}" --crate-type rlib --crate-name lean_xmss --cfg 'feature="std"' \
    --extern keccak256="$build/libkeccak256.rlib" "$upstream/crates/lean_xmss/src/lib.rs"
rustc "${flags[@]}" --extern lean_xmss="$build/liblean_xmss.rlib" "$(dirname "$0")/generate.rs"
"$build/generate" "$@"
