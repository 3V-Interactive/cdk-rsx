# cdk-rsx

An Internet Computer SDK for wasm64 (default) and explicit wasm32 with the Nyxus persistent heap engine and
the Hylix stable engine beneath one typed module tree.
This unreleased source fork keeps the CDK call, executor and timer machinery,
with bounded Wire endpoints and checked KEEP upgrades.

The SDK owns typed endpoint macros, the transient allocator and generated root
lifecycle. Store supplies private module ownership and scoped access; the engines
and Collections supply persistent values. Services and SDK futures are transient.

Current application guidance has one home:

- [Conventions](../../../docs/convention.md): versioned owner memory, bound
  services and generated `state = App` root setup.
- [Engines](../../../docs/engines.md) and [collections](../../../docs/collections.md):
  Nyxus and Hylix representation and ownership boundaries.
- [Upgrades](../../../docs/upgrades.md): checked admission, owner-local conversion,
  default full drain and the narrow native RRT local-work opt-in.
- [Wire](../../../docs/wire.md): typed endpoints, messages and client metadata.
- [Building](../../../docs/building.md) and [testing](../../../docs/testing.md):
  prepared artifacts, pinned tooling and actual IC qualification.

Start with the [memory and service examples](../../../docs/convention.md).
Consult [status](../../../docs/status.md) for current limitations and
[source provenance](UPSTREAM.md) for the fork's origin and historical changes.
The package retains its [Apache-2.0 license](LICENSE).
