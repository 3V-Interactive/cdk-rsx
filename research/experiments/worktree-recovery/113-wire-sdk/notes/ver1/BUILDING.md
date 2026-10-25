# Building an application

From any directory, build your own canister with the SDK's manifest-based command:

```sh
python3 /path/to/icrustmem/ver1/tools/build-app.py \
  --manifest-path /path/to/my-app/Cargo.toml \
  --out-dir /path/to/my-app/artifacts
```

The application library needs `crate-type = ["cdylib", "rlib"]` and a public
`root` module with the ordinary `#[cdk_rsx::root]` marker. No descriptor binary,
handwritten interface file, target configuration or copy of the build pipeline is
needed. The [standalone fixture](tests/fixtures/standalone-app) is a complete
application outside the SDK Cargo workspace; its package and library names even
differ.

Use `--package my-canister` when selecting from a workspace manifest. The command
accepts Cargo's `--features`, `--all-features` and `--no-default-features`, and
`--features` may repeat. For example, save a second revision alongside the first:

```sh
python3 /path/to/icrustmem/ver1/tools/build-app.py \
  --manifest-path /path/to/my-app/Cargo.toml \
  --features revision-two --no-default-features \
  --out-dir /path/to/my-app/artifacts --name my-app-v2
```

`--name` defaults to the selected Cargo package name. Each build produces
`<name>.wasm`, `.wire.json`, `.wire.ts`, `.wire.runtime.ts`,
`.wire.runtime.mjs`, `.memory.json`, `.inspect.json`, `.toolchain.txt`,
`.build.json` and `.SHA256SUMS`. Deploy the prepared `.wasm`. A raw Cargo Wasm
does not have the retained-memory startup transform.

The builder produces wasm64 canisters using one checked profile. There is no
canister target-selection option. KEEP validates the saved ABI and geometry
before resetting runtime memory; it never reinterprets incompatible saved bytes.

The builder uses the compiler pinned in `rust-toolchain.toml`, builds the selected
standard library, and applies the SDK's linker/memory profile, SIMD128, thin LTO,
one codegen unit and optimization level 3. It builds the native library in the
application's original workspace with the identical feature arguments, preserving
its lockfile, patches and dependency feature forwarding. A temporary native
driver calls that compiled library's `root::wire_interface()`; the application sources
are not modified. Native descriptors and Wasm must report identical application
features. Transport DTOs must remain target-independent.

`cdk-rsx-wasm prepare`, `inspect` and `check-wire` run automatically. The checks
validate the final memory layout and exact embedded public Wire JSON bytes. The
union of public Wire methods and compiler-emitted `cdk-rsx:raw-methods`
metadata must match callable names/modes; duplicates and overlap are rejected.
Raw controlled endpoints have their own protocol declarations; a private raw
constructor produces an interface with no public constructor schema. Inspect/memory artifacts expose the raw
inventory; payload schemas and method IDs remain shared protocol declarations.
See the [Wire guide](docs/wire.md). These checks do not replace application endpoint,
rollback and upgrade tests in PocketIC. Upgrades require
`wasm_memory_persistence = keep`, including applications with stable child data.

## Concurrent builds and publication

Revision builds can share a Cargo target directory. The builder locks each
application library's native/Wasm output namespace through descriptor and Wasm
capture, independently of package name or feature selection. It captures a
private copy of the Wasm tool before taking that application lock. Unrelated
application pipelines can proceed independently; Cargo still coordinates its
own compilation cache.

The builder and shell profile enable the pinned Cargo's content fingerprints.
Both `CARGO_UNSTABLE_CHECKSUM_FRESHNESS=true` and
`CARGO_BUILD_FINGERPRINT=content` are required. Timestamp-only reuse can link an
older worktree's procedural macro even when the current source differs. The
first switch to content mode rebuilds existing timestamp-tracked artifacts;
subsequent builds can reuse unchanged inputs. Do not delete a warm target just
to switch worktrees.

Cargo still tracks build-script `rerun-if-changed` inputs by timestamp. RRT's
workflow build scripts therefore pass `include_str!` JSON to the generator, so
the compiler tracks the actual document contents. Other generators need the
same content dependency or their own isolated build state. Keep source inputs
fixed during a build; content freshness does not coordinate concurrent edits.

Each output directory and `--name` also has a publication lock. The builder
invalidates previous canonical and provisional completion markers, validates staged files,
replaces the nine output files and publishes the new marker last. A failed build
does not leave an earlier success marker. Child writers retain the relevant
locks if their Python parent is killed; normal cancellation kills the writer
process group and reaps its direct child. Do not delete live lock files.

Use distinct names for revisions you want to keep. Rebuilding the same name can
replace that output after an earlier build returns. The marker is a completion
receipt, not an atomic snapshot for concurrent readers: deploy after writers
finish, or coordinate reading/copying with the destination lock. Keep application
and SDK inputs unchanged throughout a pipeline. These advisory locks coordinate
the canonical builder; direct Cargo writers and concurrent source edits are
outside that protocol. Transient `.cdk-rsx-build-*` staging directories and
`.cdk-rsx-build-locks/` belong in build-output ignores.

## Isolated build directories

The builder and `tools/env.sh` preserve explicit `CARGO_HOME`, `CARGO_TARGET_DIR`
and `TMPDIR` values. Defaults are `ver1/.cargo-home`, `ver1/target` and `ver1/tmp`.
Set them before the command to confine Cargo downloads, all compilation products
(including the native Wasm tool) and the temporary descriptor driver:

```sh
export CARGO_HOME=/path/to/my-app/.cargo-home
export CARGO_TARGET_DIR=/path/to/my-app/target
export TMPDIR=/path/to/my-app/tmp
python3 /path/to/icrustmem/ver1/tools/build-app.py \
  --manifest-path /path/to/my-app/Cargo.toml \
  --out-dir /path/to/my-app/artifacts
```

The pinned compiler remains in the SDK-local `ver1/.rustup`. The
builder does not install tools; run `bash /path/to/icrustmem/ver1/tools/wasm-retain/setup.sh`
once if the pinned compiler or `rust-src` is absent. No global installation is
changed. `--offline` requires dependencies already present in the selected Cargo
home; `--locked` requires a current application lockfile. The native SDK tool
always uses its checked-in lockfile without changing it. Builds default
to four jobs and no incremental compilation, unless explicitly configured.
Set `CARGO_BUILD_JOBS` to use the available host capacity when needed. During
experiments, give each active builder its own target directory or serialize
builders sharing one target; avoid spending their time waiting for Cargo locks.

For internal performance experiments with a reviewed, unchanged interface, the
[provisional screen builder](research/experiments/provisional-interface/README.md)
can skip the native application and Wire descriptor driver compilation. It keeps the
ordinary Wasm compilation and validation and publishes a separate
`.SCREEN_SHA256SUMS` marker. Use it to screen candidates; a selected candidate
still needs the canonical build, freshly generated matching Wire JSON and the relevant
behavior, upgrade and performance checks. The frozen input list requires review
and does not automatically prove interface compatibility.

Use focused tests and a small matched workload for each experiment. Reuse a
qualified control when its source, compiler and artifact lineage are unchanged;
documentation-only updates do not require recompiling it. The RRT
[short heavy screen](../rrt/research/heavy-screen-2026-10-18.md) runs existing
artifacts and checks exact completed work and empty queues. It helps reject
candidates cheaply but cannot establish full-load capacity or upgrade safety.

Run independent revision builds on separate warm targets. On the 64-thread
research host, two builders with 16 jobs each leave room for focused tests and
PocketIC; adding jobs to one long const evaluation does not parallelize it.
Do not copy an actively written target. Record compiler time, lock wait, IC
execution and total process time separately, then reserve broad regression and
full lifecycle checks for candidates that passed the short screen.

## SDK checks and examples

The implementation workspace and default tooling directories live inside `ver1/`.
Repository-level `research/` holds additional experiments
and recorded evidence. Neighboring repositories are read-only. The local cdk-rsx
fork owns the outer IC runtime; Store remains an independent memory engine.

Cargo defaults to wasm64. For native checks from
`ver1/`, use:

```sh
bash tools/wasm-retain/setup.sh # first checkout: install the pinned local compiler
source tools/env.sh
cargo test --workspace --all-features
```

Run these commands from `ver1/`. Do not install or update global packages or
toolchains. Native checks and Wasm builds use the same workspace-local compiler pinned in `rust-toolchain.toml`.

The wasm64 profile uses the pinned standard-library build. Rust does not
distribute a precompiled standard library for wasm64, so
`tools/wasm-retain/build.sh` uses a pinned nightly with
`-Z build-std=std,panic_abort`. Its setup script installs
that toolchain and `rust-src` into `ver1/.rustup`, with dependencies under
`ver1/.cargo-home`. No global Rust installation is changed.

```sh
bash tools/wasm-retain/setup.sh
./tools/wasm-retain/smoke.sh
```

Lower-level Wasm qualification scripts source `tools/wasm-retain/env.sh` and
pass `-Zbuild-std=std,panic_abort` explicitly. Native checks use `tools/env.sh`
and the pinned compiler's prebuilt host standard library.

`tools/wasm-retain/build-apps.sh` builds the bundled examples through
`tools/build-app.py`; the example list does not limit the generic builder.
`bash tools/run-examples.sh` then exercises those applications in PocketIC. Deploy
the prepared artifacts under `target/ic/` or `target/ic-apps/`. Upgrades require
`wasm_memory_persistence = keep` for the shared Store's retained root and metadata,
including when child payloads use stable placement.
