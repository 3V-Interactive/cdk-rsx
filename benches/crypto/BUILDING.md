# Reproducible crypto benchmark builds

Use the harness's existing pinned SDK environment and an exclusive Cargo target:

```sh
source tools/env.sh
python3 benches/crypto/build.py \
  --out-dir benches/crypto/artifacts/crypto-001 --debug-artifacts
```

The artifact directory must be fresh. The helper delegates to the SDK's canonical
builder with locked, offline dependencies, Wasm64, the crypto benchmark package,
generated-output exclusions and its own source identity. It inherits the parent
environment; the canonical builder selects and records the SDK's pinned Rust
compiler. It does not install tools, update locks, modify the SDK, or build an
alternative Wasm entry point. Pre-cache dependencies and install the pinned Rust
compiler using the existing SDK setup instructions before building.

RSA and FourQ additionally require an installed clang with the Wasm64 backend
and its builtin headers. Discovery uses `RSA_CLANG`/`FOURQ_CLANG`, then PATH;
versioned `clang-N` executables are supported. `--clang /path/to/clang` selects
one compiler for both families. Nix wrappers with `nix-support/orig-cc` resolve
to their declared bare clang, avoiding injected host-only flags. There are no
hardcoded Nix store paths. Check prerequisites without Cargo or an artifact:

```sh
python3 benches/crypto/build.py --check-tools
```

Existing `CFLAGS`, `TARGET_CFLAGS`, `CFLAGS_wasm64_unknown_unknown` and
`CFLAGS_wasm64-unknown-unknown` are preserved in cc-rs order. Shell quoting follows
`CC_SHELL_ESCAPED_FLAGS`; the default splits ASCII whitespace. Clang reports its
resource directory through these same flags. If a split installation lacks
builtin headers at that location, restore that toolchain output or supply:

```sh
python3 benches/crypto/build.py --clang /path/to/clang \
  --clang-resource-dir /path/to/lib/clang/VERSION \
  --out-dir benches/crypto/artifacts/crypto-002
```

The resource option adds a target-specific flag and rejects a conflicting
existing resource flag. It leaves native descriptor builds' CFLAGS unchanged.
Target-incompatible CFLAGS and missing compiler/backend/headers fail before
Cargo. Tool installation is always an explicit external setup step.

`--target-dir` and `--temp-dir` override `CARGO_TARGET_DIR` and `TMPDIR`; otherwise
their inherited values are used, falling back to `benches/crypto/tmp/target` and
`benches/crypto/tmp/temp`. Default exclusions cover `benches/crypto/tmp`, `benches/crypto/target`, benchmark
artifacts/results and these chosen output directories. `--generated-dir` adds
an output root; the canonical builder rejects exclusions that hide source.
`--source-file` records additional explicit inputs, such as a CFLAGS response
file outside the source packages. Never share an active Cargo target with another
builder.

After a successful canonical build, the helper checks its completion hashes and
publishes `crypto-bench.c-toolchains.json` with C executable hashes/versions,
resource directories/header identities, exact CFLAGS, package build-script
identities, the canonical command and SDK Rust compiler facts. It checks that C
executables and recorded builtin headers did not change during the build.
`crypto-bench.c-toolchains.SHA256SUMS` binds that companion to the original SDK
completion marker, which remains unchanged. The companion describes the compiler
entry executable; an explicit custom script wrapper is identified by its own
file hash rather than claiming discovery of arbitrary programs it may launch.
An unsuccessful build retains its output directory and publishes no successful
companion; use a new output directory for the next attempt.

Run the helper's isolated contract tests without Cargo or a server:

```sh
python3 benches/crypto/test-build.py
```

They use temporary fake compilers/artifacts to check discovery, Nix unwrapping,
flag/resource behavior, fresh outputs, delegation and evidence integrity.
