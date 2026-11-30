---
name: cdk-rsx-app-create
description: Start a CDK RSX canister and prove its first feature through a generated IC Wire client.
---

# Create a CDK RSX application

Start in prototype mode. Choose one user journey, who can perform it, and an
observable refusal. Start with one canister and add a peer for a distinct
authority or delivery boundary.

Read `docs/consumer.md` in the `cdk-rsx` package. In a release bundle it is
under `crates/cdk-rsx/`. In an existing app, locate the package using
`manifest_path` from `cargo metadata --locked --format-version 1`. In the SDK
checkout it is under `cdk-rsx/crates/cdk-rsx/`.

1. Choose a typed-root starter under **Runnable examples** in the consumer
   guide. Use Quickstart for Nyxus, Hylix Quickstart for stable-record owners,
   or Chat for a shared Reactor scheduler with Rechain and Takt. In the Store
   authoring guide, use **Declare the record** for the derive's direct
   dependencies and **Bind services once, borrow access per call** for read and write scopes.
   Follow the owner-folder conventions for versioned constructors and exact
   child slots. Use the smallest set of SDK components the feature needs.
2. Default to bounded IC Wire for app and peer methods. Set business bounds
   and keep the 400 KiB frame cap and generous visitor defaults above the
   expected traffic. Use the 2 MiB opt-in for file or other large-payload
   directions. Tighten only if the proposed limits pass a realistic populated
   simulation.
   See **Limits and owned values** in the Wire guide.
   For raw or typed guards, see Endpoint guards in the facade README.
3. Build the prepared Wasm with the pinned tools. Install locally and use the
   generated client and its matching runtime to exercise the flow, the refusal,
   and retained readback. Seed realistic data that exercises the largest legal
   request and reply. Include full pages and populated optional fields when
   the app exposes them. Record which build and installed checks ran.

Change prototype contracts in place and reinstall disposable state. Use
`cdk-rsx-app-evolution` when planning a supported baseline or working with
an existing deployment. The typed root already generates the controller
dispatch switch documented in the facade's `docs/dispatch.md`.
