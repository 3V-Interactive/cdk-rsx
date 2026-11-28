---
name: cdk-rsx-app-create
description: Start a Rust canister app with the CDK RSX SDK and prove its first feature through a generated IC Wire client. Use for new apps, scaffolding, and the first canonical build and local install.
---

# Create a CDK RSX application

Start in prototype mode. Choose one user journey, who can perform it, what
state it needs, and one useful refusal to check. Start with one canister.
Add a peer when the journey depends on separate authority or a delivery
boundary. [Application phases](../../../docs/evolution.md#decide-the-application-phase)

## Start from a maintained app

Use [Quickstart](../../../tests/canisters/quickstart/README.md) for the
manifest, one Store root, a private domain owner and typed endpoints. Copy
only the pieces the feature needs. Declare the root attribute on `pub mod
memory`; the enclosing root module can stay private. For a standalone
manifest, replace inherited package fields with explicit values and point SDK
path dependencies at the chosen checkout. For typed constructors, use the
root probe's explicit [`arguments` tuple](../../../tests/canisters/root-authoring-probe/src/root/mod.rs).

- Keep endpoint DTOs and calls at the boundary, domain methods in the
  owner, and attachments, provider startup and binding in the root.
  Put persisted records and the rules that interpret them in the owner's
  `memory/v1.rs`. Use `module_memory!` for named child slots. Pin attached
  owner versions in root memory and use `memory::current` for active
  constructors and services. Keep reads generic over `Access` and put
  mutations on `View<'_, Scope<'_>>`.
  [Store read and write views](../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#bind-services-once-borrow-access-per-call)
- Use Nyxus for ordinary retained maps, sets and records. Pick Hylix when
  the owner needs stable-backed encoded collections, or Minima for its
  specialized fixed-width stable collections. A Minima descriptor can live
  in Nyxus memory. Give physical stable storage a single provider.
  [Engine and provider selection](../../../docs/engines.md) ·
  [Minima provider and root](../../../benches/minima/src/root/mod.rs)
- Pick additional SDK components for the actual invariant. Use
  [Ashroot](../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md) for
  managed tables and relationships, the
  [graph guide](../../../cdk-rsx/crates/cdk-rsx-graph/docs/guide.md) for exact
  adjacency and bounded traversals, and the
  [orchestration guide](../../../docs/orchestration.md) for delivery,
  verifiable history or workflows. Use the typed Quickstart root with
  [Basic Rechain's scheduler wiring](../../../tests/canisters/rrt-rechain-basic/README.md)
  for a new Rechain app. Use the [crypto catalog](../../../cdk-rsx/crates/crypto/README.md)
  to find a precise primitive, its inputs and its interoperability tests.
  Start from a maintained example linked by the component guide.
- Use bounded IC Wire for public and peer calls. Keep business IDs separate
  from storage handles. Use `request_limits` and `response_limits` when an
  endpoint needs specific budgets. Set byte caps first, and tighten visitor
  allowances when the feature needs them. Exercise the largest legal input
  and output. If a frame within the byte cap traps, try the exact bytes, DTO
  and limits with the native Rust codec to identify which allowance failed.
  [Wire authoring](../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values) ·
  [Endpoint guards](../../../cdk-rsx/crates/cdk-rsx/README.md#endpoint-guards)

## Build and prove the first feature

1. Source the pinned environment. For a standalone app, generate its
   lockfile and fetch both its lock and the SDK workspace lock into your
   private Cargo home. Use the canonical builder and a fresh output outside
   the source tree. Follow its stage-specific fetch diagnostic if offline
   preparation fails. [Build a standalone app](../../../docs/building.md#build-your-application)
2. Install the prepared Wasm locally. Import its generated client with the
   matching runtime and codec. Use the host runner pattern to call it as
   both an authorized and a refused caller, where the feature has caller
   rules. [Generated client call](../../../tests/pocketic/packaged-quickstart.mjs) ·
   [PocketIC harness](../../../tests/pocketic/README.md)
3. Exercise the end-to-end outcome, retained state readback where relevant,
   and a refusal or duplicate that leaves the expected state. Report the
   actual build and installed checks.

Apply prototype changes in place and reinstall disposable local state. For
existing installations, release planning or explicit evolution exercises,
use the [maintenance and evolution skill](../cdk-rsx-app-evolution/SKILL.md).
