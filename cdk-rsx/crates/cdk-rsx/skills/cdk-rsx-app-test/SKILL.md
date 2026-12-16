---
name: cdk-rsx-app-test
description: Test CDK RSX canisters in local PocketIC through generated IC Wire clients. Use for application behavior, populated request and reply limits, and installed lifecycle regressions.
---

# Test a CDK RSX application

Use `cdk-rsx docs cdk-rsx docs/consumer.md` to find **Try the generated
client locally**. It explains how to select a compatible PocketIC executable.
Start from the closest packaged example's test in **Runnable examples**.
Use the linked fixtures for larger lifecycle or old-client rehearsals.
For a second canister, follow `cdk-rsx docs cdk-rsx docs/peer-testing.md`.
Check the installed module hash for each canister. The CLI report covers
the primary image. The peer guide checks the other image in the scenario.
If the caller retains a request, compare its bytes to the generated peer
method's `encodeRequest(args)`. Retry the same identity and check one effect.

1. Install the prepared Wasm for the intended target with the generated
   constructor codec. Use the generated client, its matching runtime, and
   explicit caller principals. Exercise an update and read back its effect.
   Include a realistic refusal and confirm it leaves state unchanged.
2. Populate state through normal app operations. For changed requests or
   replies, check the largest legal values and a full page with a follow-up
   cursor when applicable. Assert decoded values as well as successful calls.
   For key-based cursors, also delete the last row of the previous page
   and continue the scan from its saved key.
   Send a raw test frame to the local canister when the generated client
   would refuse it before sending. Use an authorized caller to reach the
   decoder. See **Test a rejected Wire request** and **Rehearse a maximum-size
   reply** in `cdk-rsx docs cdk-rsx-wire docs/guide.md`.
3. Use a fresh local install for disposable prototypes. For a supported KEEP
   or an explicit rehearsal, freeze the original prepared image, receipts,
   and client. Populate that image before installing the candidate with KEEP.
   Check supported original-client reads, fresh writes, and rollback of a
   rejected upgrade. For a paused dispatcher, check automatic resume after
   success and the saved pause on rejection. Read a status query backed
   by `cdk_rsx::dispatch::is_paused()` before manually resuming dispatch. Follow **Build a supported KEEP candidate** in the
   consumer guide and use `cdk-rsx-app-evolution` for the affected contracts.
4. Record the artifact and PocketIC identities and which cases passed.
   Use one driver for PocketIC rounds. For slow installations check the
   report's asynchronous and completed tick counts in the consumer guide.
   Use focused native tests for pure logic and host tests for codecs.
   When changing the SDK itself, use the checkout's `docs/testing.md` to
   select affected suites with `python3 tools/test.py`.

Use `cdk-rsx model compare --help` for finite native comparisons. The
Rechain starter includes a runnable test. Reuse the design's rule module,
exercise the actual reducer, and read independent projections of neighbors,
index bits and history. Resolve the owner's route again through the public
selector after dispatch. Check that the parent still exposes the updated
record. Require relevant outcomes. Include a mutation in the
write path. For other proof tools use `cdk-rsx model export kit` and supply
an app-owned driver. Record limitations of the projection and any trusted
adapters separately from installed results.

For business invariants, see **Check a workflow or installed business rule**
in `cdk-rsx docs cdk-rsx docs/consumer.md`. Include the property, configuration
and any installed scenario in the original build. Require a witness for the
specific route and compiled participant. Use a negative control that changes
the behavior under test. Report which claim failed, the first divergent
observation, assumption owners and the limits of the model. A finite check
cannot certify an arbitrary handler, receipt lifetime or Wasm execution.
