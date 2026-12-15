#!/usr/bin/env bash
# Build the original pairing policy at one SDK revision. Keep extra phase
# boundaries and comparison wrappers out of the installed application.
set -euo pipefail
if [[ $# != 2 ]]; then echo "usage: bash direct.sh SDK_REV FRESH_DIRECTORY" >&2; exit 2; fi
cd "$(git rev-parse --show-toplevel)"
rev=$(git rev-parse --verify --end-of-options "$1^{commit}")
mkdir "$2"
out=$(cd "$2" && pwd)
export TMPDIR="$out/tmp" CARGO_TARGET_DIR="$out/target"
source tools/env.sh
git rev-parse "$rev" "$rev:cdk-rsx"
git archive "$rev" cdk-rsx | tar -xf - -C "$out"
cp benches/crypto/pq/mldsa4/probe.rs "$out/cdk-rsx/crates/crypto/mldsa/examples/mldsa_workspace.rs"
cd "$out/cdk-rsx"
target=wasm32-unknown-unknown
crate=crates/crypto/mldsa/src
build_probe() {
    cargo rustc --release --locked --offline --all-features -p cdk-rsx-crypto-mldsa \
        --example mldsa_workspace --target "$target" -Zbuild-std=std,panic_abort -- \
        '--check-cfg=cfg(fresh_pair)' --cfg fresh_pair
    cp "$CARGO_TARGET_DIR/$target/release/examples/mldsa_workspace.wasm" "$out/$1.wasm"
}
build_probe original
sed -i -E '/fn (unpack_t1|sample_prefix|decode_z|encode_high_bits|inverse_product|row_product|expand_rows?|public_poly|verification_transform|decode_response|prepare_paired_bytes)[<(]|fn forward</i #[inline(never)]' \
    "$crate"/{verify.rs,verify/pair.rs,verify/workspace.rs,verify/simd128.rs,verify/simd128/packed.rs}
# Some revisions already preserve sample_prefix as a separate call.
sed -i -z 's/#\[inline(never)\]\n#\[inline(never)\]/#[inline(never)]/g' "$crate/verify/simd128/packed.rs"
# The comparison takes public bytes. Keep one named call per signature so
# that attribution includes the 32-byte equality check on each route.
cat >> "$crate/verify.rs" <<'RS'

#[inline(never)]
fn final_comparison(a: &[u8; 32], b: &[u8]) -> bool { a == b }
RS
sed -i 's/computed == commitment/final_comparison(\&computed, commitment)/' "$crate/verify.rs"
sed -i -E 's/\&?self.computed\[lane\] == decoded\[lane\].0/super::final_comparison(\&self.computed[lane], decoded[lane].0)/' "$crate/verify/pair.rs"
build_probe phases
sha256sum "$out/"*.wasm
