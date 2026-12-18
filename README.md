# cdk-rsx

A Rust SDK for Internet Computer canisters, with wasm64 as the
default target and explicit wasm32 support. It combines private persistent
module memory, bounded message codecs and durable orchestration. This repository
contains the SDK and the tools used to test, measure and investigate it.

Visit the [CDK RSX documentation site](https://rsx-sdk.com/).
Use the [Agent quickstart](cdk-rsx/crates/cdk-rsx/docs/consumer.md#agent-quickstart)
to install from Cargo and build your first canister. Describe the feature
in user terms. The agent helps you [design the app](cdk-rsx/crates/cdk-rsx/docs/consumer.md#turn-an-idea-into-an-app),
explores the behavior in TLA+ and asks you to approve the design before
coding. It then verifies and tests the implementation and uses
[RSX Profiler](cdk-rsx/crates/cdk-rsx/docs/profiling.md) to measure and tune the working app.
Try `cdk-rsx new payments --example settlement --agent codex` for a payment
whose confirmation can get lost.

The [SDK documentation](docs/README.md) links architecture, build and development
guides to the documentation owned by each crate.
See [current support and limits](docs/status.md) for supported APIs and upgrade
paths.
See the [changelog](docs/changelog.md) for release changes and upgrade notes.

For the first business operation, follow [an action through private owners](docs/orchestration.md#actions-and-private-reducers).
An endpoint or a Takt step can call the same application function to choose
an action. Store composes the owners' decisions. Rechain can record the
accepted action for replay.

## Find your way

| Entry point | What you will find |
| --- | --- |
| [SDK workspace](cdk-rsx/README.md) | Product crates, compiler setup and build tools. The [complete crate map](docs/crates.md) lists every package. |
| [Documentation](docs/README.md) | Shared SDK guidance and links to crate APIs and authoring guides. Start with [building](docs/building.md) or [testing](docs/testing.md). |
| [Tests](tests/README.md) | Integration fixtures and host helpers spanning crates. Individual crates own their local tests. |
| [Benchmarks](benches/README.md) | RRT Heavy16 and focused workloads for SDK costs. [PR benchmarks](docs/ci-benchmarks.md) explain the short regression screen. |
| [Verification](verification/README.md) | Formal specifications, proof harnesses and verification runners. Each scope states its assumptions and limits. |
| [Research](research/README.md) | Dated investigations, source reviews and benchmark findings. Recorded revisions describe the original experiment. |

## Main libraries

Each library owns its detailed documentation. These links describe the main
boundaries; use the [crate map](docs/crates.md) for the smaller support and derive
crates.

| Library | Purpose |
| --- | --- |
| [CDK facade](cdk-rsx/crates/cdk-rsx/README.md) | Canister methods, calls, lifecycle and bounded Wire integration. Connects application entry points to the SDK runtime. |
| [Store](cdk-rsx/crates/cdk-rsx-store/README.md) | Private module memories, scoped services, nested reducers and local dispatch. Owns startup, version admission and explicit conversion boundaries. |
| [Nyxus](cdk-rsx/crates/cdk-rsx-engine-nyxus/README.md), [Hylix](cdk-rsx/crates/cdk-rsx-engine-hylix/README.md), [Minima](cdk-rsx/crates/cdk-rsx-engine-minima/README.md) | Nyxus and Hylix back Store memory declarations with retained heap and stable records. Minima supplies fixed-width collection storage with retained ownership. |
| [Collections](cdk-rsx/crates/cdk-rsx-collections/README.md) | Owner-private persistent containers for Nyxus and Hylix. [Minima collections](cdk-rsx/crates/cdk-rsx-collections-minima/README.md) provide a separate fixed-width family. |
| [Graph](cdk-rsx/crates/cdk-rsx-graph/README.md) | Logical adjacency and bounded sorted-neighbor intersections. [Nyxus Graph](cdk-rsx/crates/cdk-rsx-graph-nyxus/README.md) and Minima collections supply concrete storage. |
| [Ashroot](cdk-rsx/crates/cdk-rsx-ashroot/README.md) | Typed tables, indexes and relationships over SDK storage engines. Makes schema and relationship policies explicit in application code. |
| [Reactor](cdk-rsx/crates/cdk-rsx-reactor/README.md) | Durable ordered delivery and fair scheduling. Tracks response addresses, callback permits and exact retry bytes. |
| [Rechain](cdk-rsx/crates/cdk-rsx-rechain/README.md) | Dispatch with sequencing, optional certified history, replay and bounded archive transfers. |
| [Takt](cdk-rsx/crates/cdk-rsx-takt/README.md) | Typed workflow execution with durable progress and call accounting. Its [generator](cdk-rsx/crates/cdk-rsx-takt-generator/README.md) turns workflow JSON into Rust bindings. |
| [IC Wire](cdk-rsx/crates/cdk-rsx-wire/README.md) | Default and recommended format for bounded application and peer messages. The SDK supplies types and generated clients. |
| [Tripwire](cdk-rsx/crates/cdk-rsx-tripwire/README.md) | Experimental performance format for explicit header-first endpoints with selective field reads and borrowed builders. |
| [Crypto](cdk-rsx/crates/crypto/README.md) | Grouped cryptographic primitives and protocol compositions with explicit inputs. Each family documents its formats, upstream provenance and experimental limits. |
| [Compression](cdk-rsx/crates/compression/README.md) | Reusable LZ4 block compression and checked decompression. Algorithms use borrowed input and caller-owned output without IC dependencies. |

## Work in this repository

The memory and orchestration packages use the source-available ICP3V license.
Other packages declare their own terms. See the [license map](LICENSE.md) and
[contribution guide](CONTRIBUTING.md).

Use an ordinary clone; SDK and harness source share one commit, with no
submodules. Follow [building](docs/building.md) for the pinned compiler and
canonical artifacts, and [testing](docs/testing.md) to select a crate, suite or
all registered checks with parallel workers and structured reports.

`playground/` and `tmp/` are ignored scratch space. Keep reusable source in its
owning crate, `tests/` or `benches/`, and authored findings under `research/`.
The SDK's original history and former branch tips are retained through
`sdk-archive/` tags; historical reports keep their original source identities.
