#!/usr/bin/env bash
# Run from the repository root with a private Cargo home and target.
set -euo pipefail
upstream=${1:?expected a local leanVM git checkout}
mode=${2:-layers}
dir=$(cd "$(dirname "$0")" && pwd)
source tools/env.sh
mkdir -p tmp
run=$(mktemp -d "$PWD/tmp/keccak5.XXXXXXXX")
echo "$run"
rev=05d8a464e96ee79132fdfc3ca9323ea6b427f76f
src=crates/experimental_prover/keccak_gkr/src
mkdir "$run/tree"
git -C "$upstream" archive "$rev" | tar -xf - -C "$run/tree"
cd "$run/tree"
export GIT_CEILING_DIRECTORIES="$run"
export RUSTFLAGS='-C target-cpu=native'
test_args=(--offline --locked --release -p experimental_keccak_gkr --lib)

case "$mode" in
    layers)
        cat "$dir/layers.rs" >> "$src/tests.rs"
        for arm in base native scalar; do
            case "$arm" in
                native) git apply --whitespace=error -p1 "$dir/candidate.patch" ;;
                scalar) export RUSTFLAGS='-C target-cpu=x86-64' ;;
            esac
            GKR_DUMP="$run/$arm.layers" cargo test "${test_args[@]}" -- --include-ignored
            cmp "$run/base.layers" "$run/$arm.layers"
        done
        sha256sum "$run"/*.layers
        RUSTFLAGS='-C target-cpu=znver4' cargo check --offline --locked --release -p experimental_keccak_gkr --tests
        ;;
    probe)
        cp "$src/prover.rs" "$run/original.rs"
        cp "$src/skip_clmul.rs" "$run/skip.rs"
        for arm in base native half two four; do
            cp "$run/original.rs" "$src/prover.rs"
            cp "$run/skip.rs" "$src/skip_clmul.rs"
            if [[ "$arm" != base ]]; then
                git apply --whitespace=error -p1 "$dir/candidate.patch"
            fi
            grain=1
            case "$arm" in
                half)
                    # Sixteen 48-bit products occupy 96 bytes. Keep the same total storage.
                    sed -i '/^#\[cfg_attr(all.*target_feature = "avx2".*repr(C, align(64))/s/align(64)/align(32)/' "$src/prover.rs"
                    sed -i 's/^const PART: usize = PACKS;$/const PART: usize = PACKS \/ 2;/' "$src/prover.rs" ;;
                two) grain=2 ;;
                four) grain=4 ;;
            esac
            sed -i '/fn pack_products_buckets(/,/^    fn table(/s/parallel::map_reduce_with_state(/probe::reduce(/' "$src/prover.rs"
            test "$(grep -c 'probe::reduce(' "$src/prover.rs")" = 2
            sed "s/^    const GRAIN: usize = 1;/    const GRAIN: usize = $grain;/" "$dir/probe.rs" >> "$src/prover.rs"
            cargo test "${test_args[@]}" --no-run --message-format=json > "$run/$arm.jsonl"
            binary=$(python3 -c 'import json,sys
print(next(obj["executable"] for obj in map(json.loads, sys.stdin) if obj.get("executable")))' < "$run/$arm.jsonl")
            cp "$binary" "$run/$arm"
        done
        for threads in 1 4; do
            for arm in base native half two four four two half native base; do
                echo "arm=$arm threads=$threads"
                GKR_DUMP="$run/$arm.sums" GKR_THREADS=$threads "$run/$arm" --exact prover::probe::screen --ignored --nocapture 2>&1
                if [[ ! -e "$run/expected.sums" ]]; then cp "$run/base.sums" "$run/expected.sums"; fi
                cmp "$run/expected.sums" "$run/$arm.sums"
            done
        done
        ;;
    *) echo 'expected layers or probe' >&2; exit 2 ;;
esac
