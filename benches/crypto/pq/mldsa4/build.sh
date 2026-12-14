#!/usr/bin/env bash
# Build the same import-free probe against two archived SDK revisions.
set -euo pipefail
if [[ $# != 3 ]]; then
    echo 'Usage: bash build.sh CONTROL CANDIDATE FRESH_DIRECTORY' >&2
    exit 2
fi
root=$(git rev-parse --show-toplevel)
cd "$root"
d=$root/benches/crypto/pq/mldsa4
mkdir "$3"
out=$(cd "$3" && pwd)
targets=${MLDSA4_TARGET_ROOT:-$out}
export TMPDIR="$out/tmp" CARGO_TARGET_DIR="$targets/control/target"
source tools/env.sh
rustc -vV
for mode in control candidate; do
    rev=$(git rev-parse --verify --end-of-options "$1^{commit}")
    shift
    dest=$out/$mode
    mkdir -p "$dest"
    git rev-parse "$rev" "$rev:cdk-rsx" "$rev:cdk-rsx/crates/crypto/mldsa" "$rev:cdk-rsx/crates/crypto/hash"
    git archive "$rev" cdk-rsx | tar -xf - -C "$dest"
    (
        cd "$dest/cdk-rsx"
        export CARGO_TARGET_DIR="$targets/$mode/target"
        sha256sum Cargo.lock
        crate=crates/crypto/mldsa
        cp "$d/probe.rs" "$crate/examples/mldsa_workspace.rs"
        cargo metadata --format-version 1 --offline --locked > "$dest/metadata.json"
        opts=(--release --offline --locked -p cdk-rsx-crypto-mldsa
              -Zbuild-std=std,panic_abort --example mldsa_workspace)
        flags=('--check-cfg=cfg(fresh_pair)')
        if [[ $mode == candidate ]]; then flags+=(--cfg fresh_pair); fi
        for variant in scalar simd phase; do
            if [[ $variant == phase ]]; then
                # Preserve phase boundaries only in a separate diagnostic.
                # Compile the untouched library before changing this copy.
                sed -i -E '/fn (unpack_t1|sample_prefix|decode_z|encode_high_bits|inverse_product|row_product|ntt|expand_rows|public_poly|verification_transform)[<(]|fn forward</i #[inline(never)]' \
                    "$crate"/src/{verify.rs,verify/simd128.rs,verify/simd128/packed.rs}
                if [[ $mode == candidate ]]; then
                    sed -i '/fn expand_row(/i #[inline(never)]' "$crate/src/verify/pair.rs"
                else
                    sed -i '/fn sample_challenge(/i #[inline(never)]' "$crate/src/verify.rs"
                fi
            fi
            for bits in 32 64; do
                target=wasm$bits-unknown-unknown
                unset RUSTFLAGS
                if [[ $variant == scalar ]]; then
                    # Disable SIMD for both ML-DSA arithmetic and SHAKE.
                    RUSTFLAGS=$(python3 -c 'import sys,tomllib
flags = tomllib.load(open(".cargo/config.toml","rb"))["target"][sys.argv[1]]["rustflags"]
assert "-Ctarget-feature=+simd128" in flags
print(" ".join(flags).replace("+simd128","-simd128"))' "$target")
                    export RUSTFLAGS
                fi
                cargo rustc "${opts[@]}" --all-features --target "$target" -- "${flags[@]}"
                bin=$dest/$variant$bits.wasm
                cp "$CARGO_TARGET_DIR/$target/release/examples/mldsa_workspace.wasm" "$bin"
                if [[ $variant == scalar ]]; then
                    wasm2wat --enable-memory64 --disable-simd "$bin" > /dev/null
                fi
                sha256sum "$bin"
            done
        done
    )
done
