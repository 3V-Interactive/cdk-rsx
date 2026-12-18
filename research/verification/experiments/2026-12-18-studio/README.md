# A studio owner asks for bookings and the developer starts with user safety

On 18 December 2026 two agents rehearsed a new application and a subsequent
change. One played a pottery studio owner, the other an AI developer. Both
started without the maintainer conversation. The developer received the
customer's words and setup instructions for the packaged CLI, private
registry, toolchain and local test environment. We asked it to use the
installed creation skill and, for the later change, the evolution skill.
Neither customer brief requested a model, proof or specific implementation.

## What was already in place

At the starting commit `3b39b5eb2e1b00d6bd2015f3d892ead621271701`,
`new --agent` already installed matching skills. The packaged CLI already
supported TLA+ design, fault checks, induction, native comparisons and
installed scenarios. [Five earlier builders](../2026-12-17-protocol-rehearsals/README.md)
had used those tools in isolated projects. Their briefs requested modeling.
This trial asked whether the installed guidance would prompt a developer
to do the same for an ordinary request and a follow-up change. It demonstrates
one successful run. We did not compare the two skill versions on the same brief.

The [creation skill](../../../../cdk-rsx/crates/cdk-rsx/skills/cdk-rsx-app-create/SKILL.md)
now recommends starting from user harm for any consequential action,
including a single-canister feature. Previously it specifically suggested
trying a model for protocols with multiple owners or asynchronous effects.

## What the two agents did

1. The owner wanted a public schedule, one seat per signed-in visitor,
   cancellations, and a guest list that only the owner could see. The
   developer asked for the time zone and what guests should provide.
   The owner chose Chicago time and a check-in name.
2. Before implementing the feature the developer replaced the sample vault
   with a four-actor TLA+ model. The capacity and privacy checks each
   explored 22 states for one workshop with one seat. The witnesses
   reached a lost confirmation, readback, contention, cancellation and
   reuse. Allowing an extra guest or exposing the list failed the
   corresponding invariant.
3. The developer built a private Nyxus owner using Store's decision and
   application functions. Seat availability came from the guest map. It
   exercised the compiled Wasm via generated Wire calls on PocketIC.
   Both visitors submitted before the network advanced. Only one got
   the final seat. The unrelated canister controller could not read
   guest names. Installed cases also filled 128 workshops and a
   32-person guest list, tested identical names, invalid frames and the
   start-time cutoff.
4. The owner then asked to pause bookings for just one class while
   preserving existing reservations and cancellations. Before editing
   Rust, the developer added a two-workshop model. It explored 192 states,
   reached cancellation during a pause, refusal and reopening, and
   caught a deliberate bypass. The final plan passed all nine checks,
   including the three deliberate faults.
5. The developer exercised the desktop and phone layouts with a browser
   set to Tokyo time. The customer reviewed three screenshots and the
   developer's summary, accepted the prototype and distinguished visible
   behavior from the checks it relied on the developer to run. This was
   simulated feedback. The demo uses temporary local identities and
   disposable state.

The app model assumes authenticated callers and atomic turns. The sets
encode uniqueness by construction. The scenario separately tests the
actual map, guards and public reply shape. No exhaustive correspondence
between the UI, the model and all Wasm executions follows from this run.

## What changed in RSX

The [app plan](../../../../verification/tools/proof_workspace.py) runs the
existing checkers together and records which evidence the developer selected
for each user-facing property. Apps can also rerun selected native SDK
scenarios against their own resolved dependencies with `proof contracts`.
The app author still has to justify that mapping. A custom command can pass
on exit status alone. Even a passing plan leaves general implementation
correspondence unresolved.

- The developer initially could not discover the collections guide in
  Quickstart's locked graph. The [creation skill](../../../../cdk-rsx/crates/cdk-rsx/skills/cdk-rsx-app-create/SKILL.md)
  now explains how to add the matching dependency. The
  [testing skill](../../../../cdk-rsx/crates/cdk-rsx/skills/cdk-rsx-app-test/SKILL.md)
  points single-canister authors to the existing deferred Wire submission
  example. It had been easy to overlook in the peer guide.
- A reviewer found that a demo graph, a previously collected graph, a
  previous image and a different model with the same operator name could
  masquerade as app evidence. The [runner](../../../../verification/tools/proof_workspace.py)
  now checks the model sources, the live comparison and induction identities,
  and the tested artifact or last KEEP candidate. It distinguishes an app
  command's success from an SDK checker result. We also excluded the
  in-progress report directory from canonical builds when Cargo writes
  its target outside the app.
- The [Rechain example](../../../../cdk-rsx/crates/cdk-rsx-cli/templates/rechain/README.md.in)
  already had a model and native and installed comparisons. We added an
  induction plan and automated the step mapping previously left to apps.
  Both the original relation and one missing a valid publication passed
  17 induction obligations. The [step checker](../../../../verification/docs/workstreams/step-check.md)
  accepted 168 native transitions and six installed calls with no
  exclusions for the original. It rejected the omission at installed
  call six, publishing number 3 with both text fields at their byte
  limits. The shipped plan adds an independent input domain and expected
  result. Its 20 checks pass on the corrected relation. Reintroducing
  the omission now fails the input coverage obligation before any
  comparison with installed calls. It checks numbers, reply codes and
  lengths. It abstracts text bytes and block contents.
- The [Settlement example](../../../../cdk-rsx/crates/cdk-rsx-cli/templates/settlement/README.md.in)
  covers a separate asynchronous path. Eleven design states yielded four
  witnesses. Both a refund during uncertainty and trusting a missing
  receipt failed. One installed execution matched the compiled workflow
  at steps 6, 7 and 12. The vault credited 37 units. The desk held 37
  and left 63 spendable through refusal, then settled against the receipt.
  The two populated canisters accepted same-image KEEP. This case assumes
  one order and a trusted vault. Eventual completion remains open.

## Repository checks

All 183 selected tasks passed on `a440fb564` with unchanged sources.
The selection included the verification and static suites, native CLI
tests and the downstream workflow-ops, owner-kit, owner-installed,
installed-transfer and nested-owner tasks. In the existing nested-owner
control the original image matched 1,480 native transitions and eight
installed calls. The deliberately altered image matched the same native
graph and diverged on the first installed call. The payload check also
caught the hidden display dependency. Same-image KEEP passed on the
original image.

## Reproduce the checks

Use the [packaging procedure](../../../../docs/building.md#qualify-the-packaged-proof-inputs).
For the app workspaces, install the staged CLI with its registry set, set
`TLC_JAR`, `POCKET_IC_BIN` and use 64-bit Z3 4.15.4 for Rechain. Generate
each app with `cdk-rsx new PATH --example settlement --agent codex` or
`--example rechain`. From each new app run `cdk-rsx proof check --design-only`,
`npm ci --ignore-scripts --prefix test`, then `cdk-rsx proof check --offline
--compatibility-package-archives PATH` using the matching package directory.
For a fresh human-role rehearsal give the developer the product requirements
above, withhold the pause change until delivery and inspect the app's own
claim mappings, fault traces and installed assertions.

## Source identities and limits

These are local development packages of 0.1.5, built with nightly-2026-10-15,
TLA+ tools 1.7.4 and PocketIC 16.1.0. No public release or external
deployment was involved.

| Checkpoint | Unified commit | SDK tree |
| --- | --- | --- |
| First customer and developer trial, packaged Chat controls | `8dd4fe554919bb96b8fcfa664d903d1dce3cc70b` | `8beaa3c9d33a89195104815122a3a121bf32b4a0` |
| Matched Takt trace and Rechain omission control | `a6e8a3faafecaaa9322b9f992fccf3a0276c5772` | `a7d78ba2319e76de7e0ffddc06cf9e8f5e78b543` |
| Updated skills and shipped Rechain plan | `a440fb5644cd5a402ce934936c07a5c9d0574984` | `e8baaf6d44ffdafab465eb1d711ad76fa81be1e9` |

The developer’s final studio build in the customer trial installed Wasm
`44b69a85ccf0cc3697c00654faee99c53952721d4bc0050464d3d50624aa4298`.
All 29 declared inputs matched its build. A fresh archive set requires a
fresh app lock because the projected documentation includes the source
commit. Earlier reports belong to their original builds.

The final SDK replay used the 33-crate development set from the last row.
Its source bundle SHA-256 was
`2ce0c928c592e0a7edc722c1d3b6fafe7abf85d34ad74dd29bc63307f5605869`,
and the installed CLI SHA-256 was
`fc53f871e7c65935da4d7a249d9718063ae6a89ade01a0df3ae90b91f32f50f0`.
We regenerated the studio lock, synced the updated skills, reran the
plan on an independent installation and verified all 29 inputs against
the new build. Its installed Wasm SHA-256 was
`25b1b38bae1bc614e5cd30e1c3167b3eb0259d526736bd30f123524aad74b64a`.
A separate control ran the scenario on an older image. PocketIC passed
the scenario, but the workspace refused to credit the image. An
unrelated same-name TLA+ module, an invalid config, missing implementation
evidence and a reused output directory also failed as expected.

The full packaged Chat trial on the first revision passed its 13 controls.
The saved 37-byte request remained outside the narrower native fixture.
An intermediate rerun stopped after Settlement. We kept its results
separate. These trials do not qualify the supported predecessor chain or
authorize a release.
