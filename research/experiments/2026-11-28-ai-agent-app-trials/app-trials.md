# RSX application trials for AI coding agents

Build one end-to-end feature in each of 20 realistic products. Use the trials to
find where an AI coding agent can proceed from public guidance, where it needs
help, and which failures reduce to an SDK bug or a small authoring improvement.
The first six apps cover the three storage engines, orthogonal persistence,
Ashroot, Rechain, a real Takt/Reactor call boundary, and three forms of IC Wire
schema evolution.

## Wave 1 results

Six agents built the first six slices in parallel, each in its own ignored
`playground/xxN/` directory. All six passed installed checks using canonical
wasm64 artifacts and the qualified PocketIC 16.1.0 binary. The reports retain
exact source and artifact identities, commands, diagnostics and fixes. Each app
has a local `notes.md` with its working notes. Apps 7–20 remain in the portfolio.

| Lane | Installed result |
| --- | --- |
| xx1 | The V1 forum client read the V2 response with a present tagged optional field after KEEP. The V2 client also read V1. Moderation, malformed input, bounded pagination and post-upgrade replies passed. [Forum report](wave-1/xx1-neighborhood-forum.md) |
| xx2 | Ashroot enforced the frozen electorate and one vote per member. Payout happened once, and an independent verifier checked Rechain award commitments and parent links. Populated KEEP preserved the grants and audit prefix. [DAO report](wave-1/xx2-grants-dao.md) |
| xx3 | A ledger commit followed by a malformed business reply left the original order pending after physical work drained. Reconciliation found the original receipt and proved one debit and one attempt. KEEP refused unresolved work and preserved the paid order after drain. [Marketplace report](wave-1/xx3-equipment-marketplace.md) |
| xx4 | The V1 maintenance client read the V2 nested list after Hylix KEEP. The V2 projection saw present labels on the same reply bytes. Full pages, tenant access, `Restrict` and `SetNull` passed. [Maintenance report](wave-1/xx4-rental-maintenance.md) |
| xx5 | A stale tool return was refused after actual slot reuse. Two live loans and availability survived KEEP with a byte-identical stable image, and the original client still read both loans. [Tool library report](wave-1/xx5-tool-library.md) |
| xx6 | A partial Hylix upload and the previous publication survived KEEP. The V1 archive client skipped the new optional tuple slot and finished the 256 KiB replacement byte for byte. [Archive report](wave-1/xx6-local-history-archive.md) |

### What changed after the trials

- The standalone build guide now shows how to generate the initial app lock and
  fetch both the app and SDK workspace before an offline build. Multiple lanes
  recovered using those commands. [Build guide](../../../docs/building.md)
- The Wire evolution guide now shows `Fixed<T>` for ordinary Serde subtrees.
  The published 0.34.0 upstream derive rejected `#[wire(fixed)]` on both the
  field and the Wire-derived container in a standalone reproduction. The
  replacement encoded, decoded and produced metadata. [Evolution guide](../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)
- The Wire guide now explains how to turn a named payload schema into a
  runtime codec, and documents the record prototype observed by lower-level
  generated clients. It also calls for testing maximum replies against the
  Rust encode allowance. The maintenance lane's 20-row reply fit its 4 KiB
  byte cap and exceeded its initial 32 KiB allocation allowance. With 128 KiB
  both versions passed the installed full-page check. The marketplace
  separately tuned its small peer receipt allowance while keeping its
  128-byte cap. [Wire guide](../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md)

The installed runs used the frozen SDK before the guide updates. For a replay
from the updated checkout, build fresh artifacts so the source receipts cover
the edited files. The first wave measured correctness and authoring friction.
It supplied no matched performance or site-assisted usability comparison.

The release follow-up exercised the smallest SDK package set used by
Quickstart, improved two authoring paths, and replayed the three Wire cases
with frozen original clients. [Packaged Quickstart and fresh replays](release-replay/packaged-quickstart.md)

[Release and evolution readiness](release-replay/readiness.md) records the
no-checkout skills path and the follow-up Takt and Rechain rehearsals.
[Controller dispatch pause](release-replay/dispatch-pause.md) checks the
generated switch and retained Takt work through Running KEEP.
[Ordinary and large Wire frame limits](release-replay/wire-default-limits.md)
records full-frame checks and installed file payloads.

## Round 2 rebuilds

The six original agents rebuilt the same app slices in fresh ignored folders
against the release follow-up commit. All six passed on PocketIC, including
the forum, maintenance desk, and archive checks with both V1 and V2 clients.
Three lanes reproduced an intermittent KEEP rejection tied to the order of
equal-length path remaps. The builder fix passed a separate populated
upgrade across two Python hash seeds. The round-two reports capture the
remaining authoring friction, skill inputs, and exact evidence for each lane.
[Round 2 results and controls](round-2/overview.md)

The follow-up compares the six apps with the maintained benchmarks and records
the authoring fixes and external mixed-engine Ashroot package rehearsal.
[Authoring and release follow-up](round-2/follow-up.md)

The cross-wave review records what is fixed and what each next trial should
exercise. [Wave review](round-2/wave-review.md)

## Round 3 application follow-ups

The same six agents continued their apps in fresh folders and passed the
installed follow-up checks. The marketplace now keeps durable status after
workflow expiry, the DAO verifies certified awards, and the maintenance desk
reindexes populated state in one upgrade. The forum checked exact Wire request
limits, and the Minima and Hylix apps checked late-trap rollback and recovery.
[Round 3 results and skill inputs](round-3/overview.md)

## Wave 2 app trials and SDK skills

The next six portfolio apps cover client-side HPKE, signed release manifests,
restored timers, native graph adjacency, stable sorted indexes, and resumable
graph traversal. The wave exercises the project skills for creating and
maintaining an app alongside the installed feature checks.
[Wave 2 reports](wave-2/overview.md)

## Wave 3 complete local apps

Fresh agents continued with the six projects numbered 13–18. Each project
includes a documented client, a runnable demo, an installed acceptance test,
and working notes. The recorded scope covers daily metrics, branch inventory,
depot dispatch, purchasing history, outage status, and sensor ingestion.
[Wave 3 reports](wave-3/overview.md)

## Wave 4 release consumption and evolution apps

Six fresh agents built the remaining product recall registry and permit portal,
plus new implementations of the forum, grants DAO, courier dispatch, and outage
status briefs. The wave exercised the release bundle, Takt continuation, Rechain
record-family evolution, standalone Reactor delivery, and composed certification.
[Wave 4 app reports and guide changes](wave-4/overview.md)

## Wave 5 no-clone application trials

Six agents authored fresh apps using version-matched skills and actual staged
Cargo archives outside Git. The trials covered the ordinary and large Wire
profiles, original clients across KEEP, and the controller dispatch switch.
[Wave 5 reports](wave-5/overview.md)

## Wave 6 packaged SDK application trials

Six fresh agents built from the 61-archive staging replay of the SDK after
the release and lifecycle cleanup. The wave covers optimized crypto,
Minima cursor retention, mixed-engine conversion, pending Takt definitions,
Rechain projections and standalone Reactor delivery.
[Wave 6 results and package identities](wave-6/overview.md)

## Wave 7 packaged SDK application trials

All twelve fresh apps recorded passing installed results from one verified
61-archive stage and packaged skills. Eight rehearsed populated KEEP. The
wave repeated the public PocketIC idle timeout and frozen-artifact loader
friction, and isolated a DDSketch constructor documentation error.
[Wave 7 results and findings](wave-7/overview.md)

## Wave 8 consecutive application upgrades

Six fresh apps each kept one populated canister through two consecutive
upgrades using the packaged SDK and skills. The trials cover public Wire,
versioned owners, Ashroot, package-scoped qualification, Takt and Reactor,
and Rechain. Each report includes client and refusal checks plus a runnable
local replay. The follow-up records a packaged host clock defect and gaps
in the distribution of multi-image examples.
[Wave 8 reports and findings](wave-8/overview.md)

## Wave 9 varied packaged app rehearsals

Fresh apps exercise retained graph adjacency, Minima Rateless IBLT, composed
certification, Hylix archives with checked LZ4, Takt cold workflow evolution,
and packaged RSA-PSS verification. The reports record installed controls,
original-client KEEP, and what the packaged skills and guides supplied.
[Wave 9 reports and findings](wave-9/overview.md)

## Wave 10 Cargo CLI app trials

Five apps used the Cargo-installed CLI and staged packages to exercise skill
sync, Wire manifests, Takt diagnostics, Ashroot and Rechain evolution, and
local profiling. [Wave 10 report](wave-10-cli/overview.md)

The [SDK integrity review](release-replay/sdk-integrity-review.md) records
the release baseline, regression checks, and follow-up tooling fixes.

[PR 7 local release checks](release-replay/pr-7-local-checks.md) records the
required check replay, matched benchmark runs, and archive rehearsal.

## Wave 11 public-registry CLI trials

Five fresh apps exercise the candidate CLI with the published SDK libraries.
A separate package rehearsal checks the CLI and the updated guides and skills
at the proposed release versions. [Findings and release checklist](wave-11-registry-cli/overview.md)

## Wave 12 published onboarding prompt

Six local prototypes used the public 0.1.1 CLI, crates, skills, guides and
Rust sources after receiving the pasteable prompt and business descriptions.
[Release checks, installed app results and onboarding findings](wave-12-agent-prompt/overview.md)

## Wave 13 browser and CLI coverage

The six apps gained React clients using generated IC Wire and a real local IC
HTTP gateway. Fresh apps exercise the published CLI's build targets, exports,
profiling and workflow tooling. [Trial report](wave-13-browser-cli/overview.md)

## Wave 14 checkout and Cargo onboarding

Three business briefs each go to one agent starting from a public SDK checkout
and one starting from the published Cargo quickstart. [Briefs and comparison method](wave-14-checkout-cargo/README.md)

## Wave 15 packaged SDK 0.1.4

Seven new agents each built a different application with the staged release,
the installed skills and a local PocketIC server. A separate large-upload
exercise used the Claude skills directory. The [rehearsal report](wave-15-sdk-014/overview.md)
records first attempts, upgrade checks and where agents had to read package source.

## Wave 16 packaged SDK 0.1.5

Seven agents built and tested seven new apps. Two more exercises checked
the improvements to the packaged guides. The [rehearsal report](wave-16-sdk-015/overview.md)
covers the extra PocketIC round, the revised skills and two follow-up
tests of admission and upgrade behavior.

## Source baseline

Inspected 28 November 2026 at unified repository commit
`1d8ed59866a47dcd54c332e4790356524873f15a`, SDK tree
`c699daad6688a2bb1338634be5f223e58736ea58`. Each report records the exact
feature-selected source closure and installed artifact.

The neighboring `docs_research/cdksite-next` checkout provides the site brief
(`content/guide/brief.ts`), benchmark copy (`components/home/data.ts`), collection
and crypto catalogs (`content/catalog/`), and film catalog
(`content/lessons/catalog.json`). Its parent holds the Remotion series and render
scripts (`scripts/newstack-series.mjs` and `scripts/render-newstack.mjs`), the
developer and internal-system scripts, and the architecture and whole-app
storyboards under `research/`.

- The developer films lead from Quickstart through module composition, typed
  calls, KEEP and data revisions. They were drafted from SDK commit
  `d8e99603848d87935b776cdce73b6c2a213aa0c6` with local edits and rechecked at
  `5af68e8a0c293b239b3f11eb0de749432f9f31f0`. Use the current SDK source to settle
  API questions, and record when the film or site gave the agent an outdated
  answer. The site importer (`scripts/import-docs.py` inside `cdksite-next`)
  omits test-only source listings. Check whether the film or article still gets
  the agent to the runnable fixture in the checkout.
  [Quickstart fixture](../../../tests/canisters/quickstart/README.md) ·
  [Current support](../../../docs/status.md)
- Matinee introduces typed tables, Tool Library teaches module ownership and
  lifecycle, and Crew Cards rehearses cross-canister authority. Crew Cards
  supplies a good acceptance pattern for the marketplace: a remote commit
  followed by a lost result stays pending until an authenticated receipt
  settles the original operation. [Orchestration guide](../../../docs/orchestration.md)
- The site’s Harbor Forum, Heavy16 and Showtime numbers come from particular
  PocketIC artifacts and workloads. The new forum and marketplace test the
  agent’s ability to build a product slice. The historical app trials already
  surfaced principal feature cascades, child composition discovery, chunked
  upload authoring and ambiguous reclamation progress. Targeted fixes landed
  at those historical revisions. Use the prior reports to choose regression
  checks and confirm behavior on the pinned trial build.
  [Harbor Forum record](../2026-10-21-forum-comparison/README.md) ·
  [Earlier app trials](../2026-10-17-trial-investigation/BRIEF.md) ·
  [Authoring fixes](../2026-10-17-trial-fixes/authoring/report.md) ·
  [Reclamation fixes](../2026-10-17-trial-fixes/cleanup/report.md)

## Application portfolio

Every canister app starts with a canonical wasm64 build, Store where it holds
durable state, and a generated IC Wire client for a typed endpoint. Use IC Wire
for public and peer calls. Tripwire is an experimental performance path for a
deliberate comparison. The table names each app's additional focus. Start with
one canister and add a peer when the
feature depends on separate authority or delivery. A small client that completes
the user journey is enough. Use local peers, simulated payments and synthetic
data. Keep user-facing IDs separate from internal storage handles.

| # | App and first usable feature | SDK focus | What the trial must prove |
| --- | --- | --- | --- |
| 1 | **Neighborhood forum.** Residents post repair questions, reply, and browse a board. Moderators close or remove discussions. | Store, Nyxus `Map`, `Set` and `SharedString` | Seed a board and perform a populated KEEP upgrade. Check that replies, permissions and bounded pagination still work, including a page with tied sort keys. |
| 2 | **Cooperative grants DAO.** Members propose grants, vote and see which awards used the cooperative’s sandbox budget. | Ashroot on Nyxus for unique votes, Rechain reducers and verifiable history | Freeze eligibility at proposal opening. Reject a repeat vote and a second payout, then verify the resulting decision history independently. |
| 3 | **Used-equipment marketplace.** Buyers reserve a listing, pay with a mock ledger, and track or cancel an order. | Takt JSON and generator, Reactor, Nyxus workflow and delivery state, bounded Wire peers | Have the ledger commit but withhold the result. Keep the order pending and settle the original attempt from its receipt without a second debit or sale. |
| 4 | **Rental maintenance desk.** Tenants submit work orders. Managers assign contractors and filter jobs by property, status and due date. | Ashroot on Hylix, composite indexes, `Restrict` and `SetNull` relationships | Removing a contractor clears optional assignments. A property with attached work orders is protected. Verify both integrity rules and queries after KEEP. |
| 5 | **Community tool library.** Staff issue and return tools and browse availability by branch. | Minima `SlotArena` and `BitmapSet`, Nyxus-owned descriptors | Return a loan, issue a new one that reuses the slot, and reject a delayed duplicate return. After KEEP the live checkout still agrees with the availability index. |
| 6 | **Local history archive.** Editors upload a large oral-history attachment, then publish, replace or cancel it. | Hylix `Blob`, bounded Wire chunks, Store owner lifecycle and reclamation | Upgrade after only part of the upload has arrived. Verify the old version remains visible, resume to byte-identical publication, and separately check cancel and retirement. |
| 7 | **Sealed procurement inbox.** Suppliers file a confidential quote for a designated reviewer, then track receipt. | Client-side Base HPKE, Nyxus `SharedBytes` for bounded ciphertext, Wire caller identity | Verify interoperability with an independent recipient, reject altered ciphertext and wrong recipient keys, and test uploader authorization separately. Persist ciphertext and receipt metadata. |
| 8 | **Signed release registry.** A maintainer registers a signed artifact manifest so users can check who published a release and what digest it carries. | Ed25519, BLAKE3, Nyxus signer and release maps | Accept an independently signed fixture. Reject an unauthorized key or altered manifest, and ensure repeated submission cannot republish the release. |
| 9 | **Community hall bookings.** Organizers claim a temporary hold and confirm or renew it before another group takes the room. | Nyxus deadline index, SDK timers, persisted deadlines and transient timer restoration | Upgrade with an open hold and drive expiry while a renewal is due. Verify the business rule for the tie and one release of the room. |
| 10 | **Volunteer skills exchange.** Organizers discover tutors or repair volunteers through referrals and shared affiliations. | `NyxusGraph`, reverse adjacency, bounded sorted-neighbor intersection | Page through a high-degree group and compare common neighbors with an exact fixture. A withdrawn referral disappears from both directions. |
| 11 | **Civic services directory.** Residents find services by district and category. Editors publish new versions of a mostly read-only catalog. | Minima `FrozenSortedMap`, bounded range scans and explicit replacement | Swap a populated index, define stale page-token behavior, and retire the old version. Compare the same build, publish and lookup work with a Nyxus `Map` control. |
| 12 | **Component dependency explorer.** A maintainer asks which packages depend on a library through several levels. | Minima `PagedGraph`, persisted bounded `BfsCursor` | Stop a traversal mid-query, resume across calls, and compare the result to exact reachability. A graph revision invalidates the old cursor. |
| 13 | **Support operations dashboard.** Team leads view p95 response times and estimated unique requesters by period. | Minima `DDSketch` and `MinimaHll` | Compare approximate outputs with exact fixtures using declared tolerances. Check range rejection and merges of compatible, disjoint windows for the combined fixture. |
| 14 | **Multi-branch library inventory.** Branches reconcile catalog snapshots and report which titles exist on only one side. | Minima Rateless IBLT, bounded Wire peer exchange | Resume a bounded reconciliation across calls. Accept a difference only after completion on authenticated, version-matched snapshots, and compare it with an exact set difference. |
| 15 | **Courier dispatch network.** A central dispatcher sends pickup jobs to depot peers and shows delivery progress. | Standalone Reactor ordered queues, prefix ACKs, exact retries and shared permits | Inject partial acceptance and a lost ACK. Verify FIFO within the configured route, duplicate handling, eventual permit recovery under known completions, and progress for a quiet depot under competing load. |
| 16 | **Public purchasing archive.** Residents search municipal awards while a separate indexer builds a searchable view from history. | Rechain certified log, archive transfer and Reader, Reactor permits | Replay through an archive redirect. Stop after accepting a prefix and restart the indexer from its saved cursor. Compare the exact projected rows and reject an invalid chain or prefix. |
| 17 | **Utility outage status page.** Operators publish outage updates and resolutions, while subscribers browse public history. | Rechain record hooks, certified tips and composed HTTP certification | Append an update with an internal note omitted from the public record. Verify the HTTP response and the history against the composed root, including after restoration. |
| 18 | **Field sensor batch upload.** Registered stations submit batches and operators spot missing readings. | IC Wire baseline and an experimental Tripwire comparison for synchronous header-first ingest | Keep status on IC Wire. Compare equivalent accepted and rejected work and exercise the largest valid batch and malformed inputs. In the Tripwire variant, use the explicit Rust builder and reject an unauthorized station before opening readings. |
| 19 | **Product recall registry.** Manufacturers publish text bulletins and searchable affected serial numbers. | Ashroot with Hylix bulletins and Minima fixed-width serials under one stable-memory authority | Start with Nyxus serial rows and explicitly recode them to Minima on a populated upgrade. Preserve matches and verify that a failing conversion restores V1. Plan shared stable authority from V1. |
| 20 | **Event permit portal.** An applicant submits a request. Independent reviewers decide in parallel and the applicant can supply missing evidence. | Takt `Parallel`, `AwaitEvent` and `Wait`, Nyxus typed progress and generated bindings | Deliver approvals out of order and repeat a document event. Verify a single terminal outcome and a deadline path. Use a separate local-wait case if exercising cold workflow migration. |

Store selects Nyxus or Hylix per memory declaration. Nyxus holds admitted native
Rust values. Hylix puts encoded domain records in stable memory under retained
kernel anchors. Minima puts fixed-width collection data in stable blocks under
Nyxus-owned descriptors and is available as an experimental Ashroot backend.
KEEP admits the saved declaration and interpretation contract, then rebinds
transient services. Make representation changes owner-local and test them on
populated state. Keep guards and views inside a synchronous scope and reacquire
access after an await. Plan to drain remote work for ordinary upgrades.
[Engine and provider guide](../../../docs/engines.md) ·
[Upgrade rules](../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md) ·
[Mixed-engine lifecycle fixture](../../../tests/canisters/engine-composition-probe/README.md)

Give the agent a route from each target to its owning guide.
[Ashroot](../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md) ·
[Minima](../../../cdk-rsx/crates/cdk-rsx-collections-minima/README.md) ·
[Graphs](../../../cdk-rsx/crates/cdk-rsx-graph/docs/guide.md) ·
[Crypto](../../../cdk-rsx/crates/crypto/docs/algorithms.md) ·
[Timers](../../../cdk-rsx/crates/cdk-rsx-timers/README.md) ·
[Tripwire](../../../cdk-rsx/crates/cdk-rsx-tripwire/docs/guide.md) ·
[Reactor](../../../cdk-rsx/crates/cdk-rsx-reactor/README.md) ·
[Rechain](../../../cdk-rsx/crates/cdk-rsx-rechain/README.md) ·
[Takt](../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md)

## Reference apps and conventions

Give each agent the governing convention and a maintained canister that shows
the relevant SDK pattern. Start with Quickstart for a declarative root,
`module_memory!` for named child slots, private owner `memory/vN.rs` files,
and public endpoints that delegate to domain methods. Pin exact child versions
and keep the rules that interpret retained state in the owning version.
[Store conventions](../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) ·
[Quickstart](../../../tests/canisters/quickstart/README.md)

| App pattern | Reference to copy |
| --- | --- |
| Managed tables and relationships | Use the Ashroot conventions for domain-local schemas, opaque database ownership and bounded writes. The mixed probe shows composition. The overhead benchmark shows explicit source policies and versioned table sets. [Ashroot conventions](../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/convention.md) · [Mixed probe](../../../tests/canisters/ashroot-probe/README.md) · [Overhead benchmark](../../../benches/ashroot-overhead/src/domain/checked/memory/v1.rs) |
| Durable workflows and history | Use Heavy16's workflow registration, versioned ledger and separation of business effects from delivery. The smaller Chat and Rechain fixtures isolate one path. [Heavy16 source layout](../../../benches/rrt/README.md#source-layout-and-native-checks) · [Chat](../../../tests/canisters/rrt-chat/README.md) · [Basic Rechain](../../../tests/canisters/rrt-rechain-basic/README.md) |
| Minima and Hylix ownership | Use the Minima benchmark's single stable provider and retained descriptors, or the Hylix probe's arena reopening and retirement. Use the shared authority fixture where the app needs both. [Minima root](../../../benches/minima/src/root/mod.rs) · [Hylix probe](../../../tests/canisters/hylix-probe/README.md) · [Mixed engine fixture](../../../tests/canisters/engine-composition-probe/README.md) |

Take the ownership and verification patterns into the app. Keep load generation,
profiling and generated scale matrices in their benchmark harnesses. In the trial
notes, name a relevant SDK capability that the slice omits, why it was omitted,
and what evidence would justify using it later.

## Trial method

Assign each new app as a prototype. Replace superseded Wire, data and table
formats in place and reinstall disposable local canisters when a fresh image
is needed. Mark a production transition only in an explicit compatibility
test. In that assignment, identify the simulated shipped baseline and the
contracts the agent must preserve. If a real ICP deployment's production
status is unclear, ask the user whether it has entered production before
choosing a compatibility or reinstall path. Real deployment and upgrade work
requires separate authorization.
[Application evolution policy](../../../docs/evolution.md) ·
[Agent skill](../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md) ·
[Installed admission source review and replay](round-3/handling/evolution-admission.md)

1. Group work in waves of six apps, starting with apps 1–6. Use at most five
   active subagents and start the sixth as an agent finishes. Give each agent the
   product rules, an entry point to the SDK docs, an agreed budget, the mock
   contracts and the visible acceptance checks. Start from the site's planning
   brief. Ask for a state owner per fact,
   a proposed API, open-work and upgrade behavior, and an executable feature.
   Use the component and test columns as the evaluator's assignment. For one
   pilot, withhold the component name until after the agent proposes a design
   to see whether it discovers an appropriate API on its own.
2. Pin the agent model, tool access, compiler, SDK source, PocketIC binary,
   input fixture and budget across repeats. Run with private targets and fresh
   artifact directories. Track clean setup time separately from iteration time.
   Have an evaluator run a small independent test against the actual installed
   artifact. Each slice checks the normal path, a refusal or duplicate, and the
   feature-specific condition in the table. For an assigned upgrade test,
   create the baseline records in V1 and use a separate V2 artifact. Give the
   agent one small change request after the first working slice to exercise
   day-two work.
3. Repeat selected tasks with fresh agents using checkout-only guidance or
   checkout plus the site and film transcripts. Keep tasks, tools and budgets
   identical. Compare where agents found the first runnable example, inferred
   a wrong API, made a design choice, or reached a clear diagnostic. Use a
   separate source-grounded reproducer to investigate incorrect behavior.
4. Review findings after the first six slices, then continue in waves of up to six.
   Reproduce a product issue in the smallest useful example, classify it as
   incorrect SDK behavior, tooling or diagnostic friction, missing or stale
   documentation, an unsupported feature, or an app bug. For repeatable
   friction, try one small fix and replay the same task with a fresh agent.
   [Canonical build](../../../docs/building.md) ·
   [Wire client contract](../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) ·
   [Test harness and reporting](../../../docs/testing.md)

Keep a short record per run. Capture time to first canonical build, first real
generated-client call, feature acceptance and failure or upgrade proof. Record
failed commands, build iterations, human interventions, first actionable
diagnostic, and app glue the agent had to write. Attach the first exact failure,
minimal reproducer, expected and observed behavior, source path, and smallest
candidate fix. Report partial and blocked results with the stopping point.
Preserve authored findings in this experiment directory. Each agent owns one
ignored app directory, starting at `playground/xx1/`, and updates its `notes.md`
while it builds. Continue numbering through later waves. Keep app code and
local notes in `playground/`, and place raw transcripts, build caches and run
output in fresh private directories under `tmp/`.

## IC Wire schema evolution

Simulate a production transition on disposable PocketIC canisters for these
assigned cases. Before implementing V2, record which V1 interfaces and
persisted state the test treats as shipped. Build V1 and V2 canonically into
separate output directories. Freeze the generated V1 client, runtime, codec
and descriptor from the actual V1 artifact and reuse them in the replay.
Run V1 on V1, then use that same V1 client against installed V2 with populated
state. Verify old fields and behavior while V2 emits a present extension.
Use the generated V2 client to check the new values and, where exercised, to
read V1 replies with the new fields absent. Record the exact matrix executed.
[Wire evolution guide](../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)

| App | Evolution case |
| --- | --- |
| 1. Forum | Tagged optional field additions in request and reply records, including a missing V1 request field and an emitted V2 reply extension. |
| 4. Maintenance desk | Tagged optional addition to an evolving nested record returned in a list. Verify retained rows and the old projection for all items. |
| 6. History archive | Append an optional tagged tuple slot while a chunked upload is live. Verify the old status shape and exact stored content. |

Declare evolving DTOs at V1 and keep IDs and positional core slots stable.
Change Wire DTOs independently of persisted layouts. Verify the message
compatibility matrix and Store KEEP admission as distinct acceptance checks.
Test malformed, absent or oversized data separately from forward-compatible
unknown fields. The canonical `check-wire` check validates a Wasm and its own
descriptor. Agreement across versions needs both shipped clients and the
installed artifacts. If the mock supports durable retries, retain the exact
request bytes from the attempted operation.

## Notes for future skills and publication

Record the first task prompt, the actual starting file, the minimum command
sequence that worked, the first misleading diagnostic, the failed technique
and corrected technique, and an acceptance check an agent can rerun. Capture
how the agent selected an engine, found the crate and feature, obtained the
generated client, and decided where memory, delivery and version boundaries
belong. Mark which steps came from public guidance, from a maintainer-only
fixture, or from inspecting generated code. Preserve short, real examples and
the exact docs or source pointers that an eventual skill should use.

For future crates.io publishing, also record any dependency on workspace-only
features, local checkout paths, builder scripts, package assets or generated
client tooling that an external app author needs to discover. Check these
against local manifests where possible. Keep packaging readiness separate
from app correctness and from the release decision.

## Wave 1 setup and packaging findings

The observations below describe the first-wave source. The later local
rehearsals verify updated metadata and the packaged Quickstart and Ashroot
closures. [Release follow-up](round-2/follow-up.md#local-package-rehearsal)

- The first offline app lock attempts found older Wire releases in the warmed
  dependency cache. Fetching dependencies into each private cache resolved
  `ic-wire` and `ic-wire-derive` 0.34.0. The downloaded archives matched the
  hashes already pinned in the SDK lockfile. An app-only fetch can still leave
  the canonical builder blocked because it runs metadata for the SDK
  workspace too. Under the pinned environment, fetch both manifests before
  building with `--offline --locked`.
  [Build guide](../../../docs/building.md) ·
  [SDK lockfile](../../../cdk-rsx/Cargo.lock)
- The published Wire 0.34.0 packages declare Rust 1.100.0 while the SDK
  workspace metadata declares 1.99. This wave uses the pinned
  `nightly-2026-10-15`, which reports Rust 1.101.0-nightly. For a release,
  validate the effective toolchain requirement of the full published closure.
  [SDK workspace manifest](../../../cdk-rsx/Cargo.toml) ·
  [Toolchain pin](../../../cdk-rsx/rust-toolchain.toml)
- `cargo package --list` for `cdk-rsx` listed files. A local `cargo package
  --no-verify --allow-dirty --offline --locked --manifest-path cdk-rsx/Cargo.toml
  -p cdk-rsx` then failed manifest validation on `cdk-rsx-executor`, a path
  dependency without a version requirement. The facade, Wire wrapper, Wasm
  tool and source-policy crate explicitly disable publishing. The memory ABI
  and source-policy crate also resolve code from the SDK-level compatibility
  directory. A release dry run needs both the dependency graph and a
  standalone source closure, including canonical build and client tools.
  [Facade manifest](../../../cdk-rsx/crates/cdk-rsx/Cargo.toml) ·
  [Memory ABI build script](../../../cdk-rsx/crates/cdk-rsx-memory-abi/build.rs) ·
  [Source-policy input](../../../cdk-rsx/crates/cdk-rsx-source-policy/src/lib.rs)

The build snapshot includes files in a local Cargo package directory, even
notes and host runners. Keep mutable notes beside the package, for example
`playground/xx6/notes.md` with `playground/xx6/canister/Cargo.toml`, and keep
artifacts outside both. Freeze both versioned inputs before recording the
installed compatibility run. [Source snapshot](../../../cdk-rsx/tools/build-app.py)

Carry these repeated failures into future skill examples:

- Add the direct Nyxus engine dependency when the retained derive emits
  `::cdk_rsx_engine_nyxus`. Bring up a canonical target build while choosing
  retained types. Native checking alone accepted a non-niche persisted
  `Option<u64>` in the DAO, then wasm64 rejected its representation in an
  outer memory macro. The DAO and marketplace used explicit tagged carriers.
  Record the offending field before changing the app's public DTO.
  [Memory ABI rules](../../../cdk-rsx/crates/cdk-rsx-memory-abi/README.md)
- Choose the minimum orchestration wiring for the feature. The DAO only needed
  local Rechain append and replay. The market needed Reactor delivery and Takt
  uncertainty. Verify the app effect count independently of the transport
  attempt count before designing reconciliation or upgrades.
  [Orchestration guide](../../../docs/orchestration.md)

Research questions for the first cycle are whether the site leads to the right
runnable example, whether engine-specific Cargo features and provider wiring
are discoverable, whether generated-client paths and Wire bounds are clear, and
whether Takt's existing `check-project` and `scaffold` get the agent from a
graph error to the right JSON or Rust location. Candidate fixes depend on the
observed misses. A targeted link, an output-path hint, a compiled recipe or a
more actionable diagnostic can each be tested independently.

Only take performance measurements where the comparison answers an application
question. The frozen-directory trial can compare full publish and read work
under the same population. The batch-ingest trial can compare explicitly
equivalent accepted and rejected work at the same bounds. Record completed work,
replicated instructions, simulated latency, and Wasm and stable-memory capacity
separately. Include build, index replacement or retirement work where they are
part of the operation. Qualify SDK runtime changes separately with matched
Heavy16 and an IC source review. [Measurement guide](../../../docs/benchmarks.md)
