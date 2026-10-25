#!/usr/bin/env bash
set -euo pipefail
V1_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
source "$V1_DIR/tools/env.sh"
cd "$V1_DIR"
output="benchmarks/results/hybrid"
arguments=("$@")
run_arguments=()
for ((index=0; index<${#arguments[@]}; index++)); do
    case "${arguments[index]}" in
        --out)
            index=$((index + 1))
            output="${arguments[index]:?missing --out value}"
            ;;
        *) run_arguments+=("${arguments[index]}") ;;
    esac
done
stage="$(mktemp -d "$TMPDIR/hybrid-run.XXXXXX")"
backup=""
cleanup() {
    if [[ -n "$backup" && -d "$backup" && ! -e "$output" ]]; then
        mv -- "$backup" "$output"
    fi
    rm -rf -- "$stage"
}
trap cleanup EXIT
fingerprint() {
    python3 benchmarks/fingerprint.py
    sha256sum benchmarks/run-hybrid.sh benchmarks/render-hybrid.py tools/env.sh
    for config in .cargo-home/config .cargo-home/config.toml; do
        if [[ -f "$config" ]]; then sha256sum "$config"; fi
    done
}
fingerprint > "$stage/source-before-build.sha256"
cargo build --release -p cdk-rsx-bench --bin hybrid
fingerprint > "$stage/source-after-build.sha256"
if ! cmp -s "$stage/source-before-build.sha256" "$stage/source-after-build.sha256"; then
    echo "Benchmark inputs changed during build; previous published results preserved." >&2
    exit 1
fi
cp "$CARGO_TARGET_DIR/$CARGO_BUILD_TARGET/release/hybrid" "$stage/hybrid"
(cd "$stage" && sha256sum hybrid) > "$stage/executable.sha256"
{
    echo '# Hybrid measurement environment'
    date -u '+UTC: %Y-%m-%dT%H:%M:%SZ'
    rustc --version
    cargo --version
    uname -a
    printf 'RUSTFLAGS: %s\n' "${RUSTFLAGS:-<unset>}"
    printf 'CARGO_ENCODED_RUSTFLAGS: %s\n' "${CARGO_ENCODED_RUSTFLAGS:-<unset>}"
    echo 'Backing: one HybridMemory with independently counted native VecMemory stores'
    echo 'Timing includes instrumentation; no IC instructions or physical page-fault claims.'
    echo 'Setup, kernel open, root binding, final verification and statistics are outside counts.'
    printf 'Arguments:'
    printf ' %q' "$@"
    printf '\n'
} > "$stage/environment.md"
"$stage/hybrid" "${run_arguments[@]}" --out "$stage"
fingerprint > "$stage/source-after-run.sha256"
if ! cmp -s "$stage/source-after-build.sha256" "$stage/source-after-run.sha256"; then
    echo "Benchmark inputs changed during measurement; previous published results preserved." >&2
    exit 1
fi
python3 benchmarks/render-hybrid.py "$stage"
mkdir -p "$(dirname -- "$output")"
if [[ -e "$output" ]]; then
    backup="$(mktemp -d "$TMPDIR/hybrid-previous.XXXXXX")"
    rmdir -- "$backup"
    mv -- "$output" "$backup"
fi
mv -- "$stage" "$output"
if [[ -n "$backup" ]]; then rm -rf -- "$backup"; fi
backup=""
trap - EXIT
