# cdk-rsx SDK workspace

This directory contains the Rust SDK: product crates, package-local tests and
documentation, the pinned compiler configuration, and artifact/client tools.
Canisters default to wasm64; wasm32 is an explicit build target. Native builds
support tests and host tools.

Use the [SDK documentation](../docs/README.md) to start developing and the
[crate map](../docs/crates.md) to find a package. The [repository index](../README.md)
introduces the main libraries and links tests, benchmarks, research and formal
verification.

The memory and orchestration packages use [ICP3V 1.0](LICENSE-ICP3V.md).
See the [license map](../LICENSE.md) for covered packages and other terms.

Start with the [Agent quickstart](crates/cdk-rsx/docs/consumer.md#agent-quickstart).
Follow [an action through private owners](../docs/orchestration.md#actions-and-private-reducers)
to choose local dispatch, recorded actions or a workflow that calls the
same application logic. [Model and compare](crates/cdk-rsx-cli/README.md#design-an-app-before-building)
the design with the Rust implementation.
The integration fixtures demonstrate more involved app contracts.
[Quickstart](../tests/canisters/quickstart/README.md) ·
[Hylix Quickstart](../tests/canisters/hylix-quickstart/README.md) ·
[Reactor, Rechain and Takt chat](../tests/canisters/rrt-chat/README.md)

| Source | Purpose |
| --- | --- |
| [Cargo.toml](Cargo.toml) | SDK workspace and dependency configuration |
| [Crates](../docs/crates.md) | Product APIs, crate guides and local tests |
| [Crypto](crates/crypto/README.md), [compression](crates/compression/README.md) | Algorithm families grouped beneath `crates/` |
| [Tools](tools/) | Canonical Wasm builds, clients, compatibility qualification and compiler setup |

Follow [building](../docs/building.md) for the compiler and canonical builder,
[testing](../docs/testing.md) for the root test runner, and
[current limits](../docs/status.md) for supported contracts. Shared guidance lives
under root `docs/`; detailed APIs and authoring rules live beside their crates.

Source relocation requires fresh builds. Qualify persistence compatibility and
performance against the exact earlier artifact.
