# Building applications with the packaged 0.1.5 candidate

16 December 2026 · Linux x86-64 · local PocketIC 16.1.0

**Seven agents delivered seven working prototypes.** All seven first
canonical wasm64 builds succeeded. Six first installed scenarios passed.
The seventh agent corrected a JavaScript clock assumption and passed with
identical Wasm. One other agent fixed a Rust visibility error in a native
check before starting the canonical build.

## Method

The first five agents got a domain, an SDK technology, required outcomes
and a private directory under `playground/rsx-015-rehearsal/`. They received
the [creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md),
the repository orientation, a staged CLI, a read-only mirror of packaged
Cargo sources, a compiler and local PocketIC. Each used a private Cargo home,
build target and npm cache. For lifecycle checks they also received the
[evolution guide](../../../../docs/evolution.md). They froze local prototype
state to simulate production for that rehearsal only.

The agents used the installed skills, generated IC Wire clients and real
prepared Wasm. They kept implementation notes, attempts, limitations and a
replay script with each project. We inspected the implementations and tests
and assigned separate reviewers to the first five. After updating the CLI and
guides, two new agents received different briefs with the
same underlying technologies. Neither used another agent's project. The
checkout remained visible for orientation. This exercise measures development
after setup. It does not measure unaided package installation or establish
a statistical success rate.

## What worked and what remains open

| Brief | Installed evidence | Limits of the exercise |
| --- | --- | --- |
| Grove, a garden catalog on Hylix | Each Wasm width checked 372 successful writes and 172 pages against a separate sorted model. Deleting the boundary row still returned the correct next page. A full page used 6,925 bytes. | Text keys are 24-byte padded arrays. Stable strings store metadata. This does not measure reclamation or arbitrary string range seeks. |
| Museum intake with a scanner and a custody service | Two installations of one image enforced separate roles. A 512 KiB image survived an unavailable peer and a byte-exact retry. The tests distinguished a 524,399-byte success, a business refusal one byte later and a frame refusal one byte beyond that. | Replays after confirmation passed. The test did not lose a reply after a remote commit or race two retries. |
| Field Desk with Ashroot | Both clients read all four technicians and sixteen visits after Reindex added a unique technician and slot constraint. A different V1 population rejected the same V2. The old client read the old tie order and wrote again. | The rejection case manually resumed dispatch without first reading its pause flag. The exercise kept the engine and primary keys fixed. |
| Kiln with direct stable Rechain | Verified nine retained events and eleven subsequent events, independent balance replay, certificate, tip, links and refusals of modified records. | The 20-entry limit tests pressure. More than five interleaved starts could leave no room to finish every lot. The app has no archival policy. |
| Relief desk with generated Takt | Three deadlines survived KEEP. A separate rejected restore preserved paused dispatch and overdue work. The test finished 30 allocations totaling 84 parcels and checked duplicate protection. | The rejection was a deliberate trap before rebinding. It exercised rollback without converting a workflow. |
| Orchard harvest ledger with Rechain | Verified nine retained records, seven writes after KEEP, overship and duplicate-harvest refusals, and rejection of altered history. The agent reported no SDK implementation lookup. | The ledger has a local cap, controller writes and no shipment deduplication. |
| Ferry standby desk with Takt | Two holds retained IDs, versions and exact deadlines across KEEP. Confirmed and expired seats settled separately. Late requests, capacity, malformed input and recovery passed. | Same-image KEEP only. The agent also consulted runtime and generator references. The extra clock assertion in the initial test assumed whole milliseconds. |

These are useful reference implementations for their assigned behavior.
A deployment would need its own admission model, trust decisions, retention
limits, retry semantics and supported upgrade plan.

## Changes prompted by the notes

- **Slow installations.** Two original tests passed after approximately 318
  seconds each. In a separate kiln diagnostic with a shorter timeout, a
  PocketIC tick received HTTP 202. The result later returned HTTP 200 with
  JSON `null`. The client kept polling the completed result and submitted
  another tick before reading ingress status. The extra round changed a
  timestamp-dependent certified tip. The CLI now uses the repository's
  [single-submission adapter](../../../../tests/pocketic/strict-tick.mjs).
  For the first five revised app replays, four asynchronous ticks completed
  in nine scenarios. The kiln tip matched both one-submission controls.
  Counts for delayed results appear in the [consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#try-the-generated-client-locally).
- **Finding working code.** `cdk-rsx docs` can locate a Rust example,
  JavaScript verifier or example patch in the resolved package. The
  [Ashroot guide](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md)
  explains table visibility. The consumer guide documents the
  `expectedRejection` input for selecting a conflicting seed.
- **Stable memory.** The [Store guide](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#attach-the-hylix-arena)
  shows initial format and subsequent reopen with an unambiguous Store
  error. The [Collections guide](../../../../cdk-rsx/crates/cdk-rsx-collections/docs/guide.md#continue-a-read-only-page-after-a-text-key)
  covers deleted cursors and names an ownership example. Quickstart keeps
  construction in the owner and leaves the version selector declarative.
- **Retry and history.** The [Wire guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#save-the-bytes-of-a-typed-peer-request)
  shows how to save a fixed request, bind its interpretation to its owner
  and send it unchanged. The [peer example](../../../../cdk-rsx/crates/cdk-rsx/docs/peer-testing.md)
  checks the second installed image. The [Rechain example](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/verify-history.md#pin-your-own-record-contract)
  pins the chain and the identity hook IDs independently of the response.
- **Timed work.** The [venue extension](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/timed-wait.md)
  connects the Wait rule, factory, scheduler, source digest and lifecycle.
  It queues eight applications and exercises a ninth refusal before
  checking deadlines and a new submission. The host rounds the current time
  down and the requested wake time up to whole milliseconds. Equality checks keep
  the original nanoseconds. The example pins the complete root file, so a
  change there also changes its pending-work contract.

## Review follow-ups

We preserved both original projects and tested two separate prototypes on
the final candidate.

- **Field Desk** added a controller-only query for
  `cdk_rsx::dispatch::is_paused()` to both versions before freezing V1.
  The old client checked the pause immediately after a rejected upgrade,
  before any writes or manual resume. On success both clients saw dispatch
  resume automatically. The install, KEEP and rejection tests passed with
  zero pending callbacks.
- **Kiln** reserved three future log positions when accepting the first
  event for a lot. At 6, 9, 10 and 19 recorded events the ledger refused a
  sixth lot. All five admitted lots reached pickup. The ledger returned
  `StorageFull` at 20 events and the history and certified tip verified.
  Abandoned lots still tie up their reservations.

## Candidate checks

We updated the creation, build, test and evolution skills and the Ashroot,
Rechain and Takt skills. All nine installed skill definitions passed
validation. We compiled the Hylix and Wire guide snippets and ran the
peer and timed-work examples from the packaged guides.

With the candidate we rebuilt the original seven projects from unchanged
application sources, refreshing their locks and installed skills. Those
projects and the two worked examples produced 13 verified Wasm images and
13 passing local test reports using 30 different SDK packages. Of 1,414
submitted ticks, seven needed asynchronous completion across six scenarios.
All seven completed. The two follow-ups added three images and four passing
reports, bringing the total to 17 scenarios.

Separately, the packaged Quickstart, Ashroot, Takt and Rechain starters
passed all six install, KEEP and rollback scenarios on seven wasm64 images.
We verified the output hashes of each image and checked the six original
reports against the combined result. Its SHA-256 was
`f2bc0d1033cf00de9a4bf35795bd767e02366d5bf8b9f0ac7d6a4f519dd6edfa`.

| Root harness run | Passed tasks | SHA-256 of results.json |
| --- | ---: | --- |
| First kit, full run | 438 of 438 | `eaa280ac581375fbfd230e4cca4bc3a07dcf8367847717f76075237a9a2df21a` |
| Candidate, affected suites | 37 of 37 | `70eaa5ba07c8bb874bda2bf28f6303aa0b1de3af7a19f166808f91440b86b0da` |

Both runs qualified clean, unchanged source. The candidate selection
covered five static checks, 24 tooling tasks, six native packages and two
host tasks. An intermediate checkout needed `npm ci --ignore-scripts` in
`tests/pocketic` before the host tests could run.

## Reproduction and limits

Use the [local packaging workflow](../../../../docs/building.md#publish-the-cargo-release)
with the previous public 0.1.4 archive manifest. For each frozen checkout run
`python3 tests/tools/rehearse-packaged-sdk.py --cli --all-packages` with
`--previous-public-packages`, a fresh external `--output` and the local
`--pocket-ic` path. All three builds use the version string 0.1.5. Keep their
directories and locks separate. The CLI used stable Rust 1.100.1, the
canisters used nightly-2026-10-15 and the host used Node 24.22.3. The
PocketIC executable SHA-256 was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Kit | Unified commit | SDK Git tree | SHA-256 of release inputs |
| --- | --- | --- | --- |
| First five apps | `3d4993e310ac39beb0d4d558ea8e473595ecded4` | `3de3039a32ed9476d9156b803e773a7de2616514` | `ec8252eed29901ca1a8b11b49f6aa0485dcb2dcef1f3415eaf8791c7d1686b46` |
| Revised runner and two new apps | `8c1b672a04e2aeb9e2789081cf1856acb2c61f1e` | `e9811ae08a8205cf74ca5fe86e90c074a93257a9` | `350351c03e45ea14a944d5289c67f707bfee80660c512eb9e2db5e793b3ce5f1` |
| Packaged examples and full replay | `6911f446be1ecd3fee5e4dd6b3a831850c245159` | `f00ea421ae091fdfa132c025154c3962ee49b1de` | `b20c0fffd0a2a7c3d0b7ec2ea26fb969ad048e995db082ac765d1df0c65781a0` |

The candidate contains 51 new archives and 16 unchanged public archives.
We verified all 1,884 crate files against the archives, checked
320 SDK dependency checksums in the new lockfiles and
verified all 2,011 entries in the tools source index.
The SHA-256s are `9304b9f00227f3de40ec891408177e4eed2cf18ad11682c6b8976db0e6f3d819`
for `SDK-SOURCE.json`, `5a21f5f3abc08dc3ba1ce608221af604311cf6ecadbf5af8c06d7b4863715eba`
for the tools bundle and `2f574db3fcca4782affe95732cf917c99bee8f4b53b686a4ab2ea7174a7e9c34`
for the installed CLI.

The local apps use ordinary Cargo version requirements and the staged
directory source. Use `cdk-rsx lock --offline` and
`cdk-rsx skills sync --agent codex --offline` on a copy of each unchanged
app before switching kits. Build each target using `cdk-rsx build --offline
--locked --compatibility-package-archives "$ARCHIVES"`, then verify the
manifest. For the two Field Desk versions keep the same physical build path
and compare the archived V1 inputs with the frozen source. The enclosing
checkout's commit can differ from the packaged SDK commit. We verified each
SDK package against its archive and lockfile, checked the selected source
files and skills and matched test reports to the prepared images.

The lab, original briefs, notes, replay scripts and full local evidence are
under the ignored `playground/rsx-015-rehearsal/` directory on the test host.
The peer and venue examples are reproducible from the candidate guides
without these local projects.

For the candidate, the following digests cover the SDK source files named
in each build manifest. Sort the UTF-8 lines
`<vendor-relative path> <size in bytes> <file SHA-256>` with an LF after
each line, concatenate and take SHA-256. The local project manifests
identify the enclosing checkout at `3d4993e31`. The archive manifest
identifies the packaged SDK at `6911f446b`.

| Application | Files | SHA-256 of selected SDK sources |
| --- | ---: | --- |
| Grove and museum intake | 317 | `341891b1da57148ae60c70756c12783facc68f08645b6b6bb0de113ca72942d1` |
| Field Desk, both variants | 363 | `f03378468a98682437c4d4d3202408a02b257ae19141ea0cf05f1d89ab3a7c2b` |
| Kiln, both variants, and Orchard | 486 | `90fc3dd51a46b5f14f20b27e0fcf896a2c64a5e9c48325dbdf60dc9a5e962c74` |
| Relief desk, Ferry and timed venue | 634 | `668fa2757496d2aed12403bb362b881f56a1a261bd290656181bf7433613b2ff` |
| Desk and depot | 277 | `284043ce841d9910b7fcc3bc07f71fb50fb0386ba54308d0ccbb1574c5731ab7` |

The local distribution archive has SHA-256
`8ebdb46d663a74f79cdf15c10fba17bdd204f253c64cc2a74d82b0f815356a85`.
We did not publish or deploy anything. Before publication the
[release KEEP rehearsal](../../../../docs/release-keep.md) must still
exercise the supported 0.1.2 → 0.1.3 → 0.1.4 → candidate chain on the
exact release archives.
