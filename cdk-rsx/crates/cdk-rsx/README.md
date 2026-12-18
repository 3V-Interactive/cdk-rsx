# cdk-rsx

An Internet Computer SDK for wasm64 (default) and explicit wasm32 with the Nyxus persistent heap engine and
the Hylix stable engine beneath one typed module tree.
The SDK provides CDK calls, an executor and timers, along with bounded Wire
endpoints and checked KEEP upgrades.

The SDK owns typed endpoint macros, the transient allocator and generated root
lifecycle. Store supplies private module ownership and scoped access; the engines
and Collections supply persistent values. Services and SDK futures are transient.

Current application guidance has one home:

- [Conventions](../cdk-rsx-store/docs/authoring.md): versioned owner memory, bound
  services and generated `state = App` root setup.
- [Engines](../../../docs/engines.md) and [collections](../cdk-rsx-collections/docs/guide.md):
  Nyxus and Hylix representation and ownership boundaries.
- [Upgrades](../cdk-rsx-store/docs/upgrades.md): checked admission, owner-local conversion,
  SDK quiescence and application-defined drain boundaries.
- [Wire](../cdk-rsx-wire/docs/guide.md): typed endpoints, messages and client metadata.
- [Building](../../../docs/building.md) and [testing](../../../docs/sdk-testing.md):
  prepared artifacts, pinned tooling and actual IC qualification.

Start with the [memory and service examples](../cdk-rsx-store/docs/authoring.md).
Consult [status](../../../docs/status.md) for current limitations and
[source provenance](UPSTREAM.md) for the fork's origin and historical changes.
The package retains its [Apache-2.0 license](LICENSE).

The [Cargo CLI guide](docs/consumer.md) covers building without a checkout,
finding the resolved crate sources, and installing skills. Follow an
[action through private owners](docs/consumer.md#route-an-action-through-private-owners)
from an update or a Takt step, then
[compare the reducer with its model](docs/consumer.md#compare-the-reducer-with-the-model).
[Deploy with ICP CLI](docs/deployment.md) for installs and upgrades on ICP.
[Profile an application with PocketIC](docs/profiling.md) for local performance work.

## Upgrade dispatch control

The generated typed root exposes one controller-only method to pause or
resume new SDK calls before an upgrade.
[Pause outgoing dispatch for KEEP](docs/dispatch.md)

## Endpoint guards

In a query or update, `guard = path::authorize` names a zero-argument
function returning `Result<(), String>`. Typed, raw and Tripwire endpoints
use the same signature. The generated Wasm calls guards before it copies
or decodes the request. A guard's error string becomes the IC reject
message and the handler does not run. Use a canonical Wasm build to check
the endpoint expansion.
[Bounded Wire interfaces](../cdk-rsx-wire/docs/guide.md)
