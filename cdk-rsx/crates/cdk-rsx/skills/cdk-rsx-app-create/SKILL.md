---
name: cdk-rsx-app-create
description: Start a CDK RSX canister and prove its first feature through a generated IC Wire client.
---

# Create a CDK RSX application

Start in prototype mode. Choose one user journey, who can perform it, and an
observable refusal. Start with one canister and add a peer for a distinct
authority or delivery boundary.

Use `cdk-rsx new PATH --agent codex` for Codex or `--agent claude` for Claude.
Select `--example ashroot`, `--example takt` or `--example rechain` when the feature
needs tables, workflows or certified history. The generated
README shows the first build and local test. In an existing app, use
`cdk-rsx docs cdk-rsx docs/consumer.md` to find the resolved release's guide.

For protocols with multiple owners or asynchronous effects, try
`cdk-rsx model init proof` before building. Edit the model, require a
reachable success and try a deliberately wrong decision. Use
`cdk-rsx model export kit` to run a different driver or compose your own
protocol. Keep app-specific extensions with the app.

Put authentication, selectors across owners, business policy, workflow
coordination and responses in the thunk. Each private owner validates its
own invariants and prepares a change or refusal. Use Store's
`reducer::pure(view, decide, apply)` with native collection operations.
Compose child reducers in nested tuples. Use one
`reducer::dispatch(&action, &tree)` when local changes must succeed
together. For recorded changes, wrap the whole tree once inside the
service with Rechain's `recorded::<Chain, _>(tree)`. Expose only the
authorized method. A private Ashroot service can implement Store's
`Prepare` and `Commit` with its own plan. Test actual writes, indexes,
refusals and replay with different local settings.

1. Start from the generated typed root. In the Store authoring
   guide, use **Declare the record** for the derive's direct
   dependencies and **Bind services once, borrow access per call** for read and write scopes.
   For scratch, providers or timers, see **Bind transient service fields**
   in `cdk-rsx docs cdk-rsx-store docs/authoring.md`.
   For stable data see **Attach the Hylix arena** there. For client cursors
   see **Continue a read-only page after a text key** in
   `cdk-rsx docs cdk-rsx-collections docs/guide.md`.
   Follow the owner-folder conventions for versioned constructors and exact
   child slots. Use the smallest set of SDK components the feature needs.
2. Default to bounded IC Wire for app and peer methods. Set business bounds
   within the default 2 MiB encoded frame in each direction. Leave room
   for signed ingress overhead and cross-subnet method names. Test any
   tighter request or reply limits in a realistic populated simulation.
   See **Limits and owned values** in the Wire guide.
   For a peer retry, use **Save the bytes of a typed peer request** there
   and bind the operation ID to its caller, payload and result.
   For raw or typed guards, see Endpoint guards in the facade README.
3. Run `cdk-rsx build` and install the prepared Wasm locally. Use the
   generated client and its matching runtime to exercise the flow, the refusal,
   and retained readback. Seed realistic data that exercises the largest legal
   request and reply. Include full pages and populated optional fields when
   the app exposes them. When a job needs several log entries to finish,
   test admission near capacity with other jobs already in progress.
   Record which build and installed checks ran.

Change prototype contracts in place and reinstall disposable state. Use
`cdk-rsx-app-evolution` when planning a supported baseline or working with
an existing deployment. The typed root already generates the controller
dispatch switch documented in the facade's `docs/dispatch.md`.
