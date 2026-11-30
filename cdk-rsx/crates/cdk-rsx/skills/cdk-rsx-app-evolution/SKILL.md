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
For local KEEP, start with **Runnable examples** in that guide. It points to
original-client Wire checks, Ashroot migrations, and a package qualification
suite in the bundle.

1. Identify affected contracts separately. Read the Wire evolution guide for
   client or peer messages, Store upgrades for owner and root admission,
   and Ashroot authoring for table or index changes. Treat the SDK and
   compiler as a separate compatibility input.
2. Inspect pending work and retained interpretation. Use
   `cdk-rsx-takt-evolution` for active workflow definitions or the Takt
   evolution guide directly. Use `cdk-rsx-rechain-evolution` for history
   changes or the Rechain history evolution guide directly. Rehearse saved
   archive routing and both certification branches when the app uses them.
3. Before freezing a baseline or shipping a Wire change, test actual DTOs,
   largest legal requests, and populated full replies on the intended Wasm
   target. Leave generous headroom above expected traffic. Test the proposed
   smaller limits before tightening. Preserve larger published caps when
   switching to the 400 KiB default. Follow **Rehearse a maximum-size reply**
   in the Wire guide and run supported original clients on populated candidate
   replies under their published limits.
4. For KEEP, check the build policies using **Build a supported KEEP candidate**
   in the consumer guide. Populate the exact installed baseline locally.
   Follow the resolved facade's `docs/dispatch.md` for the generated controller
   switch, callback counts and owner checks. Rehearse manual resume, failed KEEP
   preserving the pause, and automatic resume after success where dispatch
   matters. Check retained state, changed behavior, and a fresh write. Exercise
   rejection or rollback for memory changes.

When delegating a rehearsal, name the supported baseline and the contracts
under test. Keep production obligations within that rehearsal. Record the
source and artifact identities and what actually ran.
