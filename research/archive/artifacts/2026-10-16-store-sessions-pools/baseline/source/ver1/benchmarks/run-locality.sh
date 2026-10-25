#!/usr/bin/env bash
set -euo pipefail
V1_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
source "$V1_DIR/tools/env.sh"
cd "$V1_DIR"
output="benchmarks/results/locality"
arguments=("$@")
for ((index=0; index<${#arguments[@]}; index++)); do
    if [[ "${arguments[index]}" == "--out" ]]; then
        output="${arguments[index+1]:?missing --out value}"
    fi
done
mkdir -p "$output"
fingerprint() {
    python3 benchmarks/fingerprint.py
    python3 -c 'import hashlib; from pathlib import Path; [print(hashlib.sha256(Path(name).read_bytes()).hexdigest(), name) for name in ("benchmarks/run-locality.sh", "benchmarks/render-locality.py")]'
}
fingerprint > "$output/source-before-build.sha256"
cargo build --release -p cdk-rsx-bench --bin locality
fingerprint > "$output/source-after-build.sha256"
if ! cmp -s "$output/source-before-build.sha256" "$output/source-after-build.sha256"; then
    echo "Sources changed while building; rerun once edits finish." >&2
    exit 1
fi
cp "$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/locality" "$output/locality"
sha256sum "$output/locality" > "$output/executable.sha256"
{
    echo '# Locality measurement environment'
    date -u '+UTC: %Y-%m-%dT%H:%M:%SZ'
    rustc --version
    cargo --version
    uname -a
    echo 'Backing: instrumented native VecMemory; fresh StoreRead for every lookup'
    echo 'No timing collected: range tracing intentionally adds native bookkeeping.'
    printf 'Arguments:'
    printf ' %q' "$@"
    printf '\n'
} > "$output/environment.md"
"$output/locality" "$@"
fingerprint > "$output/source-after-run.sha256"
if ! cmp -s "$output/source-after-build.sha256" "$output/source-after-run.sha256"; then
    echo "Sources changed during measurement; results are exploratory. Rerun after edits finish." >&2
    exit 1
fi
python3 benchmarks/render-locality.py "$output"
