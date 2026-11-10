# cdk-rsx

An experimental Internet Computer SDK with wasm64 as the default and an explicit
wasm32 target. Store composes private module memories using Nyxus persistent
heap and Hylix stable memory, with scoped services and checked upgrades.

Start with the [SDK documentation](../docs/README.md). Shared architecture and
development guides live there; each package owns its README, detailed guides,
implementation and tests. The [crate map](../docs/crates.md) explains boundaries
and links every package.

The [workspace](ver1/README.md) includes runtime and memory foundations,
collections and graphs, optional [Ashroot](ver1/crates/cdk-rsx-ashroot/README.md),
[Reactor, Rechain and Takt](../docs/orchestration.md),
[grouped crypto libraries](ver1/crates/crypto/README.md) and
[compression libraries](ver1/crates/compression/README.md).

| Path | Contents |
| --- | --- |
| [ver1/crates](../docs/crates.md) | Product crates, package guides and local tests |
| [ver1/tools](ver1/tools/) | Pinned compiler, canonical builder and client-generation tools |
| [../docs](../docs/README.md) | SDK entry point and shared guides |
| [../tests](../tests/README.md) | Integration fixtures and host support |
| [../benches](../benches/README.md) | Benchmarks and matched controls |

This is ordinary source in the [harness repository](../README.md). The SDK is
unreleased; current source defines its supported API. Read
[current limits](../docs/status.md) and the [test guide](../docs/testing.md)
before making compatibility or qualification claims.
