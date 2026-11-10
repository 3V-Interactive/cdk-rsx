# cdk-rsx

An experimental Internet Computer SDK with wasm64 as the default and an explicit
wasm32 target. One Store composes
private module memories using **Nyxus** (persistent heap) and **Hylix** (stable
memory), with scoped services and explicit checked upgrades.

Start with the [documentation index](docs/README.md). To write an application,
follow [building](docs/building.md), the inline examples in
[memory conventions](docs/convention.md), [engine selection](docs/engines.md),
and [upgrade rules](docs/upgrades.md).

[Reactor, Rechain and Takt](docs/orchestration.md) provide durable delivery,
certified/replayable history and typed workflows as separate SDK crates.

[Ashroot](ver1/crates/cdk-rsx-ashroot/README.md) adds optional typed tables,
maintained indexes and relationships above the existing collections.

[Tripwire](docs/tripwire.md) provides header-first endpoints that fetch selected
parts of large requests into reusable buffers.

| Directory | Contents |
| --- | --- |
| [docs/](docs/README.md) | Current guidance and architecture |
| [ver1/](ver1/README.md) | Cargo workspace and pinned toolchain |
| [ver1/crates/](ver1/crates/) | SDK implementation, package guides and local tests |
| [ver1/tools/](ver1/tools/) | Application builder and Wire client tools |
| [tools/check-docs.py](tools/check-docs.py) | Documentation link validation |

The SDK is part of the [harness repository](../README.md). Read [current limitations](docs/status.md)
before choosing a feature and [testing](docs/testing.md) for the checks available
in this directory. The SDK is unreleased; current source defines the supported API.
