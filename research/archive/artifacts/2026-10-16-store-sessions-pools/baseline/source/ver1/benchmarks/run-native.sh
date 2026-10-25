#!/usr/bin/env bash
set -euo pipefail
V1_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
source "$V1_DIR/tools/env.sh"
cd "$V1_DIR"
output="benchmarks/results/native"
arguments=("$@")
for ((index=0; index<${#arguments[@]}; index++)); do
    if [[ "${arguments[index]}" == "--out" ]]; then
        output="${arguments[index+1]:?missing --out value}"
    fi
done
mkdir -p "$output"
# Detect concurrent source changes during both compilation and measurement.
python3 benchmarks/fingerprint.py > "$output/source-before-build.sha256"
cargo build --release -p cdk-rsx-bench
python3 benchmarks/fingerprint.py > "$output/source-after-build.sha256"
if ! cmp -s "$output/source-before-build.sha256" "$output/source-after-build.sha256"; then
    echo "Sources changed while building; rerun once edits finish." >&2
    exit 1
fi
# Freeze the actual executable too; another workspace build can replace the
# shared target path after Cargo releases its lock.
cp "$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/cdk-rsx-bench" "$output/cdk-rsx-bench"
sha256sum "$output/cdk-rsx-bench" > "$output/executable.sha256"
"$output/cdk-rsx-bench" "$@"
python3 benchmarks/fingerprint.py > "$output/source-after-run.sha256"
if ! cmp -s "$output/source-after-build.sha256" "$output/source-after-run.sha256"; then
    echo "Sources changed during measurement; results are exploratory. Rerun once edits finish." >&2
    exit 1
fi
