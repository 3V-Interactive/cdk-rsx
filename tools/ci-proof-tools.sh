#!/usr/bin/env bash
# Linux x86-64 GitHub runners. Use only a fresh directory owned by this job.
set -euo pipefail
tools=$(mktemp -d "${RUNNER_TEMP:?}/rsx-verifiers.XXXXXXXX")
jar=cdk-rsx/tmp/rrt-tlc-cache/tla2tools-1.7.4.jar
mkdir -p "$(dirname "$jar")"
curl --retry 3 -fsSL https://github.com/tlaplus/tlaplus/releases/download/v1.7.4/tla2tools.jar -o "$tools/tlc.jar"
sha=$(python3 -c 'import tomllib; print(tomllib.load(open("verification/tools/async_delivery.toml", "rb"))["jar_sha256"])')
printf '%s  %s\n' "$sha" "$tools/tlc.jar" | sha256sum --check
install -m 644 "$tools/tlc.jar" "$jar"

python3 -m pip install --prefix "$tools" --no-deps --ignore-installed --only-binary=:all: --require-hashes -r /dev/stdin <<'EOF'
z3-solver==4.15.4.0 --hash=sha256:7e103a6f203f505b8b8b8e5c931cc407c95b61556512d4921c1ddc0b3f41b08e
EOF
curl --retry 3 -fsSL https://github.com/WebAssembly/wabt/releases/download/1.0.36/wabt-1.0.36-ubuntu-20.04.tar.gz -o "$tools/wabt.tar.gz"
printf '%s  %s\n' 4aa0929db06c2376cc76f6d9e920dbde2ea6f1fd55bbaed6cd65167e9e39ecd3 "$tools/wabt.tar.gz" | sha256sum --check
tar -C "$tools" -xzf "$tools/wabt.tar.gz" --strip-components=1 wabt-1.0.36/bin/{wasm2wat,wat2wasm}
"$tools/bin/z3" --version
"$tools/bin/wasm2wat" --version
"$tools/bin/wat2wasm" --version
echo "$tools/bin" >> "${GITHUB_PATH:?}"
