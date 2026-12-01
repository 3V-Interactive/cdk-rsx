---
name: cdk-rsx-app-test
description: Test CDK RSX canisters in local PocketIC through generated IC Wire clients. Use for application behavior, populated request and reply limits, and installed lifecycle regressions.
---

# Test a CDK RSX application

Open `docs/consumer.md` in the resolved `cdk-rsx` package. Find it from
`manifest_path` in `cargo metadata --locked --format-version 1` or under
`crates/cdk-rsx/` in the matching tools bundle. **Try the generated client
locally** shows how to start the pinned PocketIC server and run Quickstart.
Choose an app-shaped fixture under **Runnable examples**. For a custom
runner, start with the bundled `tools/pocketic-quickstart/` examples and
reuse `loadGeneratedArtifact` and `callGenerated` from `generated-artifact.mjs`.

1. Install the prepared Wasm for the intended target with the generated
   constructor codec. Use the generated client, its matching runtime, and
   explicit caller principals. Exercise an update and read back its effect.
   Include a realistic refusal and confirm it leaves state unchanged.
2. Populate state through normal app operations. For changed requests or
   replies, check the largest legal values and a full page with a follow-up
   cursor when applicable. Assert decoded values as well as successful calls.
   Send a raw test frame to the local canister when the generated client
   would refuse it before sending. See **Rehearse a maximum-size reply** in
   the resolved `cdk-rsx-wire` package's `docs/guide.md`.
3. Use a fresh local install for disposable prototypes. For a supported KEEP
   or an explicit rehearsal, freeze the original prepared image, receipts,
   and client. Populate that image before installing the candidate with KEEP.
   Check supported original-client reads, fresh writes, and rollback of a
   rejected upgrade. Follow **Build a supported KEEP candidate** in the
   consumer guide and use `cdk-rsx-app-evolution` for the affected contracts.
4. Record the artifact and PocketIC identities and which cases passed.
   Use focused native tests for pure logic and host tests for codecs.
   When changing the SDK itself, use the checkout's `docs/testing.md` to
   select affected suites with `python3 tools/test.py`.
