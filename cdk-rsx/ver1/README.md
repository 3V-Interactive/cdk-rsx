# cdk-rsx SDK workspace

This product workspace contains the wasm64/wasm32 SDK, Store, Nyxus persistent
heap engine, Hylix stable engine, collections, Wire codecs and artifact tools.
Native targets support crate-local tests and tooling.

[Reactor, Rechain and Takt](../../docs/orchestration.md) provide durable delivery,
certified/replayable history and typed workflows. Takt derive and JSON generation
remain separate build-host crates.

[Ashroot](crates/cdk-rsx-ashroot/README.md) is an optional table, index and
relationship layer with Nyxus, Hylix and Minima backends.

[Tripwire](crates/cdk-rsx-tripwire/docs/guide.md) adds explicit header-first endpoints with lazy
field reads and generated borrowed client builders.

Wire uses the published `ic-wire =0.7.21` native codec and official TypeScript
runtime. The SDK owns semantic types and a thin host adapter. Canonical client
generation requires Node 24 or newer and publishes the adapter and codec as `.mts` and
transformed `.mjs` modules; see [Wire](crates/cdk-rsx-wire/docs/guide.md) and
[building](../../docs/building.md).

The [crates](crates/) own implementation and their local tests. [Tools](tools/)
own the pinned compiler environment, canonical builder and client generation.
Current guidance lives in the product [docs](../../docs/README.md):
[conventions](crates/cdk-rsx-store/docs/authoring.md), [building](../../docs/building.md),
[testing](../../docs/sdk-testing.md), [upgrades](crates/cdk-rsx-store/docs/upgrades.md) and
[status](../../docs/status.md). Deploy prepared artifacts from the canonical builder.

The [memory conventions](crates/cdk-rsx-store/docs/authoring.md) include examples of owner-private
records, scoped services and root wiring. Start with the
[SDK facade](crates/cdk-rsx/README.md),
[Store](crates/cdk-rsx-store/README.md) and
[collections](crates/cdk-rsx-collections/README.md) for package APIs.
All documented source paths and crate-local checks are available in this checkout.
The [crate map](../../docs/crates.md) explains the runtime, optional library and host-tool boundaries.
