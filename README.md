# cdk-rsx-harness

This repository contains the [cdk-rsx SDK](cdk-rsx/README.md), orchestration
libraries, standalone test fixtures, benchmark tooling and research.
The SDK at `cdk-rsx/` is ordinary tracked source in the same Git repository,
with its own Cargo workspace, crate-local tests, compiler environment, builder
and client-generation tools.

| Workspace | Purpose | Storage |
| --- | --- | --- |
| [CDK](cdk-rsx/README.md) | SDK, Reactor, Rechain and Takt libraries | Composable Store engines; orchestration uses Nyxus |
| [RRT benchmark](bench/rrt/README.md) | Heavy16 workload and exact-work qualification | Nyxus persistent heap |
| [Crypto](crypto/README.md) | Reusable algorithms and IC instruction/page benchmarks | Borrowed inputs and caller-owned buffers |
| [Compression](compression/README.md) | LZ4 algorithms and IC instruction/page benchmarks | Borrowed inputs and caller-owned buffers |
| [Ashroot](ashroot/README.md) | Optional typed tables, maintained indexes and relationships | Nyxus, Hylix and Minima adapters |

Start with the [orchestration guide](cdk-rsx/docs/orchestration.md), [test guide](docs/testing.md),
[benchmark index](bench/README.md) or [research catalog](research/README.md).
Formal verification plans and proof source belong in [verification](verification/README.md).
Use [Takt authoring](cdk-rsx/docs/takt-authoring.md) to define and compile workflows.
JSON owns the graph; handwritten versioned memory owns its types. Delivery,
replay, recovery and accounting contracts remain part of the workload.

## Clone and develop

One clone contains the SDK and every harness workspace:

```sh
git clone git@github.com:Neutrinomic/cdk-rsx-harness.git
cd cdk-rsx-harness
```

Edit SDK implementation under `cdk-rsx/` and commit related harness changes
together. Ordinary `git pull` and `git worktree add` include the SDK source.
Current documentation uses local links. After documentation changes, regenerate
the research catalogs and check navigation:

```sh
python3 tools/research-index.py
python3 tools/check-docs.py
```

The SDK was imported from `ae5d3791361ff00a609ae9adf80e064ca08b14a4` with its
original history preserved. Former SDK branch tips are available as
`sdk-archive/<branch>` tags; those snapshots retain the SDK's original root
layout. Historical reports keep their original repository revisions and links.
New runs record the unified commit and exact source closure. Importing source
does not establish unchanged binary identity or measured performance.

## Layout and compiler

```text
cdk-rsx-harness/
  cdk-rsx/    # SDK workspace, crate-local tests and product tools
  crypto/     # algorithm crates, vectors and crypto benchmark
  compression/ # compression algorithms, interoperability and IC benchmarks
  tests/      # standalone fixtures, PocketIC host package and test-only tools
  bench/      # RRT Heavy16, collection, graph and allocator benchmarks
  research/   # design notes, written reports and research catalogs
  verification/ # formal specifications, proof harnesses and verification guides
```

Cargo dependencies point into `cdk-rsx/ver1`. Install the SDK's
[pinned compiler](cdk-rsx/docs/building.md)
once per checkout, then use the environment from the harness root:

```sh
bash cdk-rsx/ver1/tools/wasm-retain/setup.sh
source tools/env.sh
cargo metadata --manifest-path bench/rrt/Cargo.toml --locked --offline --format-version=1
cargo test --manifest-path bench/rrt/Cargo.toml --workspace --locked --offline
```

The environment selects the product's pinned compiler and checksum freshness
controls, with factory target and temporary directories. One process owns a
Cargo target at a time. [Product tests](cdk-rsx/docs/testing.md) run against
`cdk-rsx/ver1/Cargo.toml`; `bash tools/check-sdk.sh` checks the SDK and factory
fixture workspaces together.

## Builds and checks

The [RRT benchmark](bench/rrt/README.md) has one build/run entry point for
Heavy16. Select a qualified PocketIC binary and fresh output directories:

```sh
python3 bench/rrt/tools/build.py \
  --output bench/rrt/tmp/build --target-dir "$CARGO_TARGET_DIR" \
  --pocket-ic "$POCKET_IC_BIN"
python3 bench/rrt/tools/run.py --artifact bench/rrt/tmp/build \
  --output bench/rrt/tmp/heavy16
```

The [factory host package](tests/pocketic/README.md) owns generic PocketIC
sessions, artifact verification and standalone fixture runners. Native tests,
Wasm compilation, actual install/KEEP checks and performance qualification
remain separate scopes. Build fresh artifacts after source relocation; an old
absolute-path receipt cannot qualify the new checkout.

Check current documentation and maintained research indexes from this root:

```sh
python3 tools/check-docs.py
python3 tools/research-index.py --check
```

Frozen reports and source snapshots retain their recorded paths and identities;
the documentation checker covers current guides and navigation.
