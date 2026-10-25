# Workspace isolation

All source, downloaded dependencies, build outputs, temporary files and benchmark
artifacts for this implementation live inside `ver1/`. Source repositories outside
`../icrustmem` are read-only. The local cdk-rsx fork owns the outer IC runtime;
Store remains an independent memory engine.

Cargo defaults to wasm64. For native checks from `ver1/`, use:

```sh
bash tools/wasm-retain/setup.sh # first checkout: install the pinned local compiler
source tools/env.sh
cargo test --workspace --all-features
```

Run these commands from `ver1/`. Do not install or update global packages or
toolchains. Native checks and Wasm builds use the same workspace-local compiler pinned in `rust-toolchain.toml`.

The retained profile uses `wasm64-unknown-unknown`. Rust does not distribute a
precompiled standard library for this target, so `tools/wasm-retain/build.sh`
uses a pinned nightly with `-Z build-std=std,panic_abort`. Its setup script installs
that toolchain and `rust-src` into `ver1/.rustup`, with dependencies under
`ver1/.cargo-home`. No global Rust installation is changed.

```sh
bash tools/wasm-retain/setup.sh
./tools/wasm-retain/smoke.sh
```

For direct Wasm commands, source `tools/wasm-retain/env.sh` and invoke
`rustup run "$ICRUSTMEM_TOOLCHAIN" cargo ...`. This local environment applies
only to that shell; use `tools/env.sh` in a fresh shell for ordinary native checks.
