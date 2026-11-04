# cdk-rsx-harness

This repository is the harness for the [cdk-rsx SDK](https://github.com/Neutrinomic/cdk-rsx/blob/757bf506bb84c6487d6b367d56bb7f7bed96aea3/README.md): orchestration
libraries, standalone test fixtures, benchmark tooling and research live here.
The product at `cdk-rsx/` is an independent Git repository, pinned here as a Git
submodule, with its own crates, crate-local tests, compiler environment, builder
and client-generation tools.

| Workspace | Purpose | Storage |
| --- | --- | --- |
| [RRT](rrt/README.md) | Primary persistent orchestration libraries, examples and workload | Nyxus persistent heap |
| [RRts](rrts/README.md) | Stable-storage implementation of the orchestration workload | Hylix, with retained kernel anchors |
| [HRRT](hrrt/README.md) | Heap-only runtime comparison | Ordinary Rust heap; no supported upgrades |
| [Crypto](crypto/README.md) | Reusable algorithms and IC instruction/page benchmarks | Borrowed inputs and caller-owned buffers |
| [Compression](compression/README.md) | LZ4 algorithms and IC instruction/page benchmarks | Borrowed inputs and caller-owned buffers |
| [Ashroot](ashroot/README.md) | Optional typed tables, maintained indexes and relationships | Nyxus, Hylix and Minima adapters |

The orchestration workspaces were extracted from cdk-rsx revision `f5efb53c` on
25 October 2026. Historical research and artifact receipts retain their original
source identities; moving source does not qualify a fresh artifact.

Start with the [orchestration guide](docs/rrt.md), [test guide](docs/testing.md),
[benchmark index](bench/README.md) or [research catalog](research/README.md).
Formal verification plans and proof source belong in [verification](verification/README.md).
Use [Takt authoring](docs/takt-authoring.md) to define and compile workflows.
JSON owns the graph; handwritten versioned memory owns its types. Delivery,
replay, recovery and accounting contracts remain part of the workload.

## Clone and update the SDK

Clone the factory with its pinned SDK checkout:

```sh
git clone --recurse-submodules git@github.com:Neutrinomic/cdk-rsx-harness.git
cd cdk-rsx-harness
```

Both repositories require access. The relative URL in `.gitmodules` follows the
factory clone's HTTPS or SSH transport. For an existing checkout, including after
pulling a factory revision that changes the SDK pin, run:

```sh
git submodule update --init --recursive
```

The factory gitlink selects SDK revision
`757bf506bb84c6487d6b367d56bb7f7bed96aea3`. Each factory commit records the exact
SDK source it uses. To update it, publish and review the SDK commit first, then
select that exact commit and stage the new gitlink:

```sh
git -C cdk-rsx fetch origin
git -C cdk-rsx checkout --detach <reviewed-sdk-commit>
git add cdk-rsx
```

In the same factory change, update `SDK_REVISION` in `tools/sdk_links.py` and the
matching SDK revision in current documentation links. Regenerate both catalogs
and check the navigation:

```sh
python3 tools/research-index.py
python3 tools/check-docs.py
```

SDK web links use that commit in the SDK repository: GitHub file links cannot
traverse the factory's submodule. Historical source identities, measured
revisions in written reports retain their recorded values. Builds record the
factory and SDK revisions separately; a new pin requires fresh qualification
before making new performance claims.

## Layout and compiler

```text
cdk-rsx-harness/
  cdk-rsx/    # pinned SDK submodule; crate-local tests and product tools
  rrt/        # Nyxus orchestration workspace
  rrts/       # Hylix orchestration workspace
  hrrt/       # ordinary-heap orchestration workspace
  crypto/     # algorithm crates, vectors and crypto benchmark
  compression/ # compression algorithms, interoperability and IC benchmarks
  tests/      # standalone fixtures, PocketIC host package and test-only tools
  bench/      # collection, graph and allocator fixtures, controls and publishers
  research/   # design notes, written reports and research catalogs
  verification/ # formal specifications, proof harnesses and verification guides
```

Cargo dependencies point into `cdk-rsx/ver1`. Install the SDK's
[pinned compiler](https://github.com/Neutrinomic/cdk-rsx/blob/757bf506bb84c6487d6b367d56bb7f7bed96aea3/docs/building.md)
once per checkout, then use the environment from the harness root:

```sh
bash cdk-rsx/ver1/tools/wasm-retain/setup.sh
source tools/env.sh
cargo metadata --manifest-path rrt/Cargo.toml --locked --offline --format-version=1
cargo test --manifest-path rrt/Cargo.toml --workspace --locked --offline
```

Use `rrts/Cargo.toml` or `hrrt/Cargo.toml` for the other orchestration workspaces.
The environment selects the product's pinned compiler and checksum freshness
controls, with factory target and temporary directories. One process owns a
Cargo target at a time. [Product tests](https://github.com/Neutrinomic/cdk-rsx/blob/757bf506bb84c6487d6b367d56bb7f7bed96aea3/docs/testing.md) remain runnable
from a standalone SDK clone; `bash tools/check-sdk.sh` checks the SDK and factory
fixture workspaces together.

## Builds and checks

RRT and RRts wrappers call the product's canonical builder. Select a qualified
PocketIC binary and a fresh output directory:

```sh
python3 rrt/tools/build.py --app fourcans \
  --output rrt/tmp/fourcans-build --target-dir "$CARGO_TARGET_DIR" \
  --pocket-ic "$POCKET_IC_BIN"
```

The [orchestration guide](docs/rrt.md) covers HRRT's heap preparation and workload
gates. The [factory host package](tests/pocketic/README.md) owns generic PocketIC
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
