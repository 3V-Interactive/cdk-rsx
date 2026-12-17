---
name: cdk-rsx-app-create
description: Design and build a CDK RSX canister with private Store modules, optional Rechain history and Takt workflows. Check its first feature through a generated IC Wire client.
---

# Create a CDK RSX application

Start in prototype mode. Choose one user journey, who can perform it, and an
observable refusal. Start with one canister and add a peer for a distinct
authority or delivery boundary.

Use `cdk-rsx new PATH --agent codex` for Codex or `--agent claude` for Claude.
Select `--example ashroot`, `--example takt` or `--example rechain` when the feature
needs tables, workflows or certified history. The generated
README shows the first build and local test. From the app directory,
open the guide printed by `cdk-rsx docs cdk-rsx docs/consumer.md`.

## Design the action

Name the invariant, who owns each fact, which changes must succeed together
and what replay must reconstruct. For a protocol with multiple owners or
async effects, try `cdk-rsx model init design` in a fresh directory before
building. Adapt the rules, require reachable success and exercise a fault.
For a custom protocol, write the provider rules in the app. Keep what
the caller knows separate from what the peer committed. Choose two
histories with the same visible result and predict the next reply from
each. See **Model a peer you depend on** and **Check the ticket provider**
in the consumer guide for an editable TLA+ and Rust example. The Rechain
starter pairs its model in `proof/` with alternate histories and
an installed scenario. See **Route an action through private owners**
for the implementation.

- Use an ordinary application function (a thunk) for policy. Authenticate,
  read selectors across modules, choose actions, coordinate workflows and
  assemble the reply. Bind trusted inputs into the action.
- A private service can bind its own reducer with
  `cdk_rsx_store::reducer::pure(view, decide, apply)`. Decide from the
  action and that owner's data alone. Use native searches and iterators.
  Return an owned change or typed refusal. Apply only that change.
- Compose distinct owners as `(parent, (child, index))` with a common action
  and refusal type. Use one Store `reducer::dispatch(&action, &tree)` for a
  local joint update. For recorded actions, wrap the private tree once with
  `cdk_rsx_rechain::reducer::recorded::<Chain, _>(tree)` inside the authorized
  service and pass it to the chain's dispatch. History stores the action
  representation. Plans are temporary.
- Specialized owners such as a private Ashroot directory can implement
  Store's `Prepare` and `Commit` directly. Propagate every commit error.
  Keep the database slot and key private to the directory.
- A Takt `Local` handler can call a thunk using its existing write scope.
  Keep sequencing in workflow JSON. Carry owned input across waits,
  recheck authority and current state, and reconcile uncertain effects.
  When sharing Reactor with Rechain, attach a Takt driver on install
  and restore. Return the admitted ID and expose a status query.
  Even a local graph can yield before its first step.
  Bound success and error payloads before writing. A `StorageLimit`
  block can follow a committed write or an admitted child. Keep enough
  evidence under the operation key to reconstruct the exact outcome.
  See **Call a thunk from a local step** and **Recover a Local result**
  in `cdk-rsx docs cdk-rsx-takt docs/authoring.md`.

## Build and exercise the feature

1. Start from the generated typed root. Keep its `arguments` type in
   sync with the install function. A tuple is one Wire argument.
   In the Store authoring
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
   Use `cdk-rsx-app-test` to check the model, writes and installed behavior.
   For a rehearsal, keep notes from the first attempt, including commands,
   surprising failures, fixes and gaps in the supplied guidance.

Change prototype contracts in place and reinstall disposable state. Use
`cdk-rsx-app-evolution` when planning a supported baseline or working with
an existing deployment. The typed root already generates the controller
dispatch switch documented in the facade's `docs/dispatch.md`.
