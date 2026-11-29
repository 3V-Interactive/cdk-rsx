---
name: cdk-rsx-app-evolution
description: Change a CDK RSX app, plan a first production release, or rehearse a supported KEEP upgrade.
---

# Maintain and evolve a CDK RSX application

## Decide the phase first

- **Disposable prototype.** Keep the standard owner layout and replace
  superseded memory, table, and Wire definitions in place. Reinstall local
  state that can be discarded. Rehearse an upgrade when explicitly asked.
- **Deployed on ICP.** Ask if it is in production when the status is unclear.
  Preserve its state while you wait. Obtain authorization for the specific
  live operation separately.
- **User-declared production.** Freeze the installed prepared Wasm, source and
  build receipts, exact owner declarations, and supported generated clients
  with their runtimes and codecs. Start from those baselines.

## Trace the change

Use `docs/consumer.md` in the resolved `cdk-rsx` package to find the
app's matching guides. Resolve packages with
`cargo metadata --locked --format-version 1` and open their `manifest_path`
directories. The same files are under `crates/` in the SDK release bundle.

1. Identify affected contracts separately. Read the Wire evolution guide for
   client or peer messages, Store upgrades for owner and root admission,
   and Ashroot authoring for table or index changes. Treat the SDK and
   compiler as a separate compatibility input.
2. Inspect pending work and retained interpretation. Use
   `cdk-rsx-takt-evolution` for active workflow definitions or the Takt
   evolution guide directly. Use `cdk-rsx-rechain-evolution` for history
   changes or the Rechain history evolution guide directly. Rehearse saved
   archive routing and both certification branches when the app uses them.
3. Before freezing the baseline, test the largest legal request and reply
   using **Rehearse a maximum-size reply** in the Wire guide. Check the target
   and compiler policies using **Build a supported KEEP candidate** in the
   consumer guide. On a supported KEEP path, populate the exact baseline
   locally. Follow **Pause outgoing dispatch for KEEP** in the resolved
   facade's `docs/dispatch.md`. Check the callback counts and rehearse
   automatic resume after KEEP. Test retained state, the changed behavior
   and a fresh write.
   Exercise a rejection or rollback for memory changes. Run the original
   client on actual replies containing any new optional fields.

When delegating a rehearsal, name the supported baseline and the contracts
under test. Keep production obligations within that rehearsal. Record the
source and artifact identities and what actually ran.
