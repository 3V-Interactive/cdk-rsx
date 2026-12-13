#!/usr/bin/env bash
# After source tools/env.sh: generate.sh /path/to/leanVM distinct 100 [--invalid]
# Or: generate.sh /path/to/leanVM trace < records.bin > intermediate.bin
# Or: generate.sh /path/to/leanVM repeating 16000 0 [--cuda | --reference]
# Or: generate.sh /path/to/leanVM check 16000 0 < screen.bin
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
here=$(dirname "$0")
xmss="$upstream/crates/lean_xmss/src"
generator_flags=()
if [[ ${1:-} == repeating ]]; then
    mode=${4:-}
    if [[ $# == 4 && ( $mode == --cuda || $mode == --reference ) ]]; then
        set -- "${@:1:3}"
    fi
    if [[ $mode != --reference ]]; then
        # The stock tree rebuilds up to 1,024 leaves for each signature.
        # Cache every level of these small pruned trees in the temporary build.
        cp -R "$xmss" "$build/xmss"
        xmss="$build/xmss"
        sed -i 's/CACHED_LEVEL: usize = 10;/CACHED_LEVEL: usize = 0;/' "$xmss/tree.rs"
        grep -q 'CACHED_LEVEL: usize = 0;' "$xmss/tree.rs"
    fi
    if [[ $mode == --cuda ]]; then
        cat "$here/cuda_sign.rs" >> "$xmss/scheme.rs"
        cuda_flags=()
        if [[ -n ${CUDA_HOME:-} ]]; then
            cuda_flags+=(-I"$CUDA_HOME/include" -L"$CUDA_HOME/lib" -L"$CUDA_HOME/lib64")
        fi
        nvcc -std=c++17 -O3 -arch=native -Xcompiler -fPIC --shared "${cuda_flags[@]}" \
            "$here/search.cu" -o "$build/libxmss_search.so"
        generator_flags+=(--cfg cuda -l dylib=xmss_search)
        export LD_LIBRARY_PATH="$build${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    fi
fi
rustc "${flags[@]}" --crate-type rlib --crate-name lean_xmss --cfg 'feature="std"' \
    --extern keccak256="$build/libkeccak256.rlib" "$xmss/lib.rs"
rustc "${flags[@]}" "${generator_flags[@]}" --extern lean_xmss="$build/liblean_xmss.rlib" "$here/generate.rs"
"$build/generate" "$@"
