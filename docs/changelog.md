# CDK RSX changelog

## Changes since 0.1.5

- Takt keeps accepted replies when limits shrink, recognizes the bound graph
  during inspection and carries queued timed waits through migration. Use
  `resolve_reactor` for a call with a pending Reactor address. Plain `resolve`
  now returns `PendingAddress` for that case.
- Reactor retires unmatched results. Takt checks the encoded subscription
  topic before reserving an address. Rechain considers the next block's
  size when choosing an archive.
- Workflow generation reads integer-valued JSON numbers consistently.
  Regenerate workflows that used decimals or exponents and review their
  retry limits, deadlines and signatures before upgrading.
- Rerun application models. The proof runner reports ignored TLA+ field
  updates. The composed retry model tracks each rule's count separately.
  Properties reading `lane.ruled` directly should index it by rule number.
- [Builds](building.md) respect the app's overflow policy, reserve intermediate
  artifact names and reject symlinks in Rust source trees.
- Candid checks complete sequences and byte types. The derives diagnose
  skipped fields that would still be sent and conflicting Candid names.
  Use a shared Candid name or a matching deserialization alias.
  Give custom Wire adapters an explicit `#[wire(as = ...)]` description.

## 0.1.5 (unreleased)

**Existing apps** should follow the [0.1.5 migration guide](../cdk-rsx/crates/cdk-rsx/docs/migrating-0.1.5.md).
It includes the three-line port for a direct Rechain reducer, Hylix range
queries, Wire client compatibility and populated upgrade checks.

- The [agent workflow](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#turn-an-idea-into-an-app)
  now starts with product decisions, executable examples and a design
  review before implementation. Skill sync includes `cdk-rsx-profile`
  for measured optimization after verification and testing.
- [Local interactive views](../cdk-rsx/crates/cdk-rsx-cli/README.md#inspect-local-workflows-and-profiles)
  open in dark mode with plain-language Takt step guides, recorded
  paths, matched observations, profiler comparisons and system timelines.
- [App proof workspaces](../cdk-rsx/crates/cdk-rsx-cli/README.md#run-an-application-proof-workspace)
  keep claims, assumptions, TLA+ rules and implementation checks in the app.
  `cdk-rsx proof init` starts with an IC pickup design. Run `proof doctor`
  to check the tools and `proof check --design-only` before implementation.
  After implementation, `proof check --qualify` requires each claim to
  match an installed workflow path or link installed and native steps
  to induction. Explain different operators or guarantees in `mapping`.
  Temporal claims remain design-only. Try `cdk-rsx new desk --example settlement --agent codex`
  for a payment, competing withdrawal and recovery across two canisters.
- `cdk-rsx proof contracts` reruns selected native SDK scenarios against
  the application's locked packages. [Model steps](../verification/docs/workstreams/step-check.md)
  checks the mapped inputs, outputs and states from a native or installed
  comparison against the same transition relation used by induction.

- Workflow proofs with several claims now require explicit witness
  assignments. Use `--witness Paid=NeverPaid` or name every claim sharing a
  path with `--witness Paid,Charged=NeverPaid`. Single-claim commands still
  accept bare witness names. See the [CLI guide](../cdk-rsx/crates/cdk-rsx-cli/README.md#check-a-takt-workflow-with-tlc).

- [Induction](../verification/docs/workstreams/induction.md) can check an
  independent action domain and reference result with `--enabled` and
  `--successor`. This catches a transition that omits an entire class of
  valid inputs while preserving its invariant on everything it accepts.
  The optional [paired payment model](../verification/docs/workstreams/peer-payment.md)
  checks receipt ownership across equal amounts, beneficiaries and ledgers.

- Takt saves the current Local continuation when a success or error
  exceeds its storage bound. A blocked retry clears any earlier error.
  Oversized unsent requests fail with `Capacity`. Oversized immediate
  replies retain their continuation for explicit resolution.
  Expiry before the first attempt fails with `Timeout` and releases
  the slot when the execution finishes. A previous attempt can still
  require reconciliation.
  [Review older blocked executions](../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md#inspect-an-older-storage-limit-block)
  before attempting recovery. Use `CoordinatorView::resume_for_visit`
  to recheck a retained child notice by its exact waiting key.
  The composed proof now checks the
  continuation. `--compose-window` limits siblings only. Use
  `--compose-fault-limit` separately to restrict exceptional outcomes.

- [Compose Takt executions](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#compose-workflows-and-shared-owners)
  with shared owner state, nested forks, event delivery, independent
  actions and temporal properties. [Check collection and owner invariants](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#use-collection-laws-and-induction)
  with app-defined rules and inductive SMT checks.

- [Choose a proof target](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#choose-a-proof-target)
  with `cdk-rsx model targets`. The default `ic` kit includes IC services.
  Use `--target portable` for platform-independent designs and native
  comparisons. IC examples moved to `verification/targets/ic/examples/`.

- [Model IC execution and recovery](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#model-ic-execution-and-recovery)
  before writing Rust. The kit adds System API context checks and examples
  for authorization, query effects, callbacks across upgrades, timers,
  snapshot replay, asynchronous services and receiver-side expiry.
- [Model HTTP and management calls](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#model-ic-services)
  with the packaged TLA+ kit. Track sibling callbacks after an early reply,
  request ordering across retries and separate cycle credits after timeouts.
- [Opt into token models](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#choose-a-token-standard)
  with `--standard icrc` on `model check`, `compare` and `export`. The
  separate library includes ICRC-1, ICRC-2 and ICRC-3.
- Share [app-owned TLA+ modules](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#model-a-peer-you-depend-on)
  across designs with `cdk-rsx model check --module`. The kit adds
  [attached cycle accounting](../verification/docs/workstreams/ic-cycles.md)
  and models a response consumed without running the Wasm callback.
- [Compare a path on installed Wasm](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#compare-an-installed-path)
  against the same finite graph as the native reducer. The exported kit
  adds [nested owner laws](../verification/docs/workstreams/owner-laws.md),
  [ordered Map and Set laws](../verification/docs/workstreams/owner-collections.md)
  and a [peer recovery model](../verification/docs/workstreams/peer-recovery.md).
- [Store reducers](../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#decide-and-apply-a-private-change)
  compose nested owners for local and [recorded actions](../cdk-rsx/crates/cdk-rsx-rechain/README.md#compose-private-children).
  Ashroot's `check_inserts` checks a bounded group before admission.
  The Store implementation fingerprint changed. Before upgrading a
  populated installation, [check build compatibility](compatibility.md)
  and rehearse KEEP with the exact predecessor and successor images.
- [Design and compare](../cdk-rsx/crates/cdk-rsx-cli/README.md#design-an-app-before-building)
  finite TLA+ models with `cdk-rsx model`. The Rechain starter includes
  a runnable comparison of its Rust reducer with the same design rules.
- The packaged guides and app skills now show how to [call a thunk from
  Takt](../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md#call-a-thunk-from-a-local-step),
  [distinguish recorded actions from private writes](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#route-an-action-through-private-owners)
  and [check an installed counter against a TLA+ rule](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#check-an-independent-rule-on-the-installed-counter).
- [Rechain](../cdk-rsx/crates/cdk-rsx-rechain/README.md#direct-stable-recording)
  can record blocks directly in stable memory for a fresh owner.
  Existing owners should keep their storage mode. Reader now resumes at
  the first missing block even when a later archive route is already known.
- For [Hylix ranges](../cdk-rsx/crates/cdk-rsx-collections/docs/guide.md#hylix)
  borrow non-`Copy` bounds with `map.range(&low..&high)` and retain the
  owners. Recursive Hylix records can derive their codecs and retirement.
- Regenerate Wire clients to pick up corrected fixed and evolving type
  metadata, recursive types, exact byte lengths and plain floating-point
  values. Pair byte metadata with a [Serde byte adapter](../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#client-numbers-and-byte-buffers).
- Build verification tracks inherited workspace manifests. The CLI locates
  guides and companion files for selected optional dependencies. Builders reject artifact
  names that would break generated client imports.
- Local tests and KEEP rehearsals now accept PocketIC's completed asynchronous
  tick on slow installs. The CLI polls the accepted round without resubmitting it.
- The Nyxus graph compiles on wasm32. The SDK's BLAKE3 package 1.8.8
  fixes subtree reset and the maximum length split while retaining the
  upstream 1.8.7 algorithm.

- Updated IC Wire to `0.34.10`. The [default frame limits](../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)
  rise from 400 KiB to 2 MiB per direction. The traversal budgets allow
  dense integer lists with the existing encoding. Leave space for signed
  ingress overhead. Older clients retain their original caps and can reject
  a reply after an update has committed. Update direct Wire pins and
  [rehearse supported client combinations](../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md#check-both-message-directions-before-upgrading).

## 0.1.4

- Added ML-DSA-44, SLH-DSA-SHAKE-128s with optional signing, X-Wing,
  experimental leanSPHINCS and verification-only leanXMSS. See the
  [crypto guide](../cdk-rsx/crates/crypto/README.md) for the status and
  limits of each implementation.
- Added incremental SHAKE and paired SIMD128 hashing and verification.
  The existing Ethereum Keccak-256 entry point keeps its original backend.
- Added an opt-in [scratch workspace](../cdk-rsx/crates/cdk-rsx-platform/README.md)
  for temporary Wasm heap bytes. Returning the bytes to zero in the same
  update can reduce committed heap changes. Clearing sparse or short
  requests may cost additional instructions.
- [Predecessor-bound builds](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#build-a-supported-keep-candidate)
  now report mismatched Cargo features before compilation. The CLI compares
  the features Cargo resolves for the selected app library.
- Added worked examples for [Wire refusals](../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#test-a-rejected-wire-request),
  [transient fields](../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#bind-transient-service-fields),
  [Takt routes](../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md#branch-with-ordered-choice-selectors),
  [Rechain certificates](../cdk-rsx/crates/cdk-rsx-rechain/docs/verify-history.md)
  and [two-canister tests](../cdk-rsx/crates/cdk-rsx/docs/peer-testing.md).

The platform source fingerprint changes in this release. Keep the original
build receipts and clients, and [qualify a populated KEEP upgrade](compatibility.md)
before switching a deployed app. No app storage schema change is required
to use the new libraries.

## 0.1.3

This release keeps IC Wire at `0.34.0`. It includes runtime, tooling and codec
fixes. The separate IC Wire 0.37 upgrade is not part of this release.

### Changes you may notice

- **Rechain** sources default to 1,000 ranges per block request. Apps can
  set a source limit at binding time and opt into a limit for each archive
  endpoint. Apps can expose these limits through a Wire query without
  changing existing log metadata or retained history. Readers should batch
  to the serving app's advertised limit. Request and reply byte bounds still
  apply.
- **Takt** keeps the caller's trace budget when `Tracing` is omitted from a
  workflow. With `Tracing: true`, the budget is at least 128 events and larger
  caller budgets are kept. With `Tracing: false`, the configured budget is
  zero. A saved namespace override still takes precedence.
- **Service macros** support `#[cfg(...)]` on non-actor service fields.
  Use it directly on the field. The macro rejects conditional actor fields
  and `#[cfg_attr(..., cfg(...))]` on service fields.
- **Tripwire** adds UTF-8 checked text-view helpers. The existing checked
  nested encoder and its encoding are unchanged.
- **CLI** fresh-install tests and upgrade rehearsals work with a long
  `TMPDIR` on Unix. PocketIC uses a short private path for its socket.
  For SDK-only KEEP, `build --upgrade-from` now checks the installed
  predecessor, and `--compatibility-registry` loads reviewed approvals for
  the exact build without changing the app's stored schema.
- **Runtime** tightens cleanup for failed async work and makes Reactor
  scheduling updates more robust when work is rejected or unwinds in native
  tests.

### Upgrading from 0.1.2

1. Keep the deployed Wasm, the original completed build directory and its
   manifest, the source and `Cargo.lock` used to build it, and the generated
   client your users run. Keep the build directory at its original path so
   the CLI can verify the receipt.
2. Update the CDK RSX dependencies you use together, including build
   dependencies, and use the matching `0.1.3` CLI and pinned compiler. Update
   any exact Serde `1.0.229` pins to `1.0.230` before refreshing the lockfile.
   Check Rechain range batching and regenerate workflow code and clients as
   part of the build. Keep the old client for testing.
3. Build the candidate in a separate artifact directory. Run
   `cdk-rsx upgrade preflight --baseline /path/to/old.manifest.json --candidate /path/to/new.manifest.json`.
   A passing preflight checks compiler policy. It does not show that the
   installed canister can reopen its state.
4. Rehearse a KEEP upgrade locally with representative populated state.
   Read the retained state with the old client, write and read new state, and
   verify that a rejected upgrade leaves the old code and data working. If
   KEEP rejects a changed retained contract or implementation, follow the
   [compatibility guide](compatibility.md) and [Store upgrade rules](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)
   before deploying. Do not reinstall over data you intend to keep.

See the [app evolution guide](evolution.md) for a complete rehearsal workflow.
A successful fresh install does not establish KEEP compatibility with an
existing deployment.

## 0.1.2

Initial public SDK release. See the [0.1.2 release notes](https://github.com/3V-Interactive/cdk-rsx/releases/tag/v0.1.2).
