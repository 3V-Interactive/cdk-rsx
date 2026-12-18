# Downstream application verification

Developers should state business invariants and identify external dependencies.
The SDK should supply the ICP execution rules, generate proof obligations and
explain exactly which claims hold for the built application. No app author
should have to assume what commits across an asynchronous call or a trap.

See the [next assignments](downstream-proof-next.md) for concrete checks
connecting model induction, observed business actions and installed recovery.

## What an app can check

Use [the application kit](workstreams/app-kit.md) before building. The
[CLI model commands](../../cdk-rsx/crates/cdk-rsx-cli/README.md#design-an-app-before-building)
ship the execution models. Run `cdk-rsx model targets` to inspect the
[target catalog](../contracts/targets.toml). Use `--target portable` for
business decisions and native comparisons without platform assumptions.
For canisters, run `cdk-rsx model export --target ic kit` in a fresh
directory. Under `kit/verification/`, start with the designs in
`targets/ic/examples/`, the platform rules in `targets/ic/` and the
shared libraries and protocol models in `proofs/`. The matching runners
live in `tools/`. Use [`--standard icrc`](../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#choose-a-token-standard)
with `ic` to select the optional token modules under `standards/icrc/`.

Check [ordered traversal](workstreams/owner-ordered.md),
[receipt windows](workstreams/owner-sequences.md) and
[Ashroot indexes](workstreams/owner-indexes.md) against app-defined keys,
ordering and retention rules. Use [induction](workstreams/induction.md)
for safety across arbitrary finite model histories. Keep native collection
coverage and the model's proof obligations separate.

Reuse the decision operators with `cdk-rsx model compare`. The
[native comparison](workstreams/reducer-graph.md) checks every supplied
action at every reachable projected state. On `ic`, add `--build-manifest` and
`--installed-scenario` to compare [one PocketIC path](workstreams/reducer-graph.md#compare-an-installed-path)
with the same graph. The app supplies the mapping from calls, replies
and selectors to graph coordinates. Unvisited Wasm transitions and
hidden state remain open.

For a compiled workflow, use the [CLI guide and property example](../../cdk-rsx/crates/cdk-rsx-cli/README.md#check-a-takt-workflow-with-tlc).
After building the app, select its workflow, state a business invariant and
supply a negated reachability predicate. The SDK owns the transition system.
A successful bounded run can still leave Rust handlers, peer behavior and
reconciliation evidence unresolved. Read the report before relying on a claim.

For [concurrent workflows](workstreams/workflow-composed.md), add
`--compose N` to check one graph with N executions. Supply
[owner and thunk transitions](workstreams/owner-turns.md) with
`--operations` and your own libraries with `--module`. Add `--interleave`
for independently scheduled owner steps and use `--progress` to check
temporal properties on the same graph. Review fairness, cutoff states,
and any `--compose-window` or `--compose-fault-limit` pruning.
The [packaged rehearsals](../../research/verification/experiments/2026-12-17-proof-lab/README.md)
show a credit invariant that passed with a limit of one fault and failed
without pruning. The CLI now separates the sibling window and fault
limit. The [recovery trials](../../research/verification/experiments/2026-12-17-local-recovery/README.md)
check the installed repair and compare the auction policies. Require evidence
of the final business action even when the workflow reports success.

The [original packaged trials](../../research/verification/experiments/2026-12-16-downstream-apps/README.md)
showed how two builds could pass the same checks with different installed
behavior. The [follow-up trials](../../research/verification/experiments/2026-12-16-downstream-apps/recheck.md)
caught three faulty Rust changes on PocketIC and a mismatch between Chat's
saved request and the native proof fixture. Interpret the results by scope.

* **Generated model.** The CLI binds remote modes to constants in the built
  Wasm. [WorkflowLifecycle](workstreams/workflow-lifecycle.md) starts at
  the application's entry point and can track app state across async
  polls. [WorkflowParallel](workstreams/workflow-parallel.md) checks
  multi-step branches, joins and the continuation. Generic policy controls and shared IC
  examples remain separate. Rust branch conditions, payloads and transport
  choices in prebuilt operations are abstract.
* **SDK evidence.** With [a matching Takt producer](workstreams/takt-retry.md#import-one-manual-admission-guarantee)
  the CLI rechecks one bounded native manual admission result against the
  same finite guard as TLC. The report lists the remaining preconditions.
  Source matching alone imports no guarantee. The other contract families
  still require separate producer and caller proofs.
* **Execution evidence.** The [installed checks](workstreams/installed-apps.md)
  compare projected owner writes, histories and deadline guards in PocketIC. The
  [manual retry adapter](workstreams/application-replay.md) exercises the
  selected counterexample on a fresh pair of canisters. Samples can refute
  implementation assumptions. Passing samples cannot prove them for all inputs.

| Question | Check | Boundary |
| --- | --- | --- |
| Can the SDK publish a blind retry? | [Takt source harnesses](workstreams/takt-retry.md) and [generated policy model](../../cdk-rsx/crates/cdk-rsx-takt-generator/README.md) | One task with saved bytes and a selected policy. Rust predicates remain obligations. |
| What survives a trap or an upgrade? | [IC rules and three-canister model](workstreams/ic-protocol.md) | Pinned spec correspondence with bounded operations, permits and symbolic funding. |
| How many attached cycles return? | [Cycle accounting](workstreams/ic-cycles.md) | A two-turn peer and twelve installed schedules. An optional balance credit is distinct from a callback refund. Fees are outside the model. |
| Can restoring one participant repeat a payment? | [Restore and expiry](workstreams/ic-platform.md#can-restoring-the-sender-pay-twice) | One sender image and a separate receiver. Includes an installed replay and a control without duplicate suppression. |
| Can another callback run after we reply? | [Sibling callbacks](workstreams/ic-services.md#two-outstanding-callbacks) | One incoming call, two child calls and one optional third call. |
| Can we stop while waiting for HTTPS? | [Management calls](workstreams/ic-services.md#management-calls) | One target, concurrent stop requests, status, deposits, timeouts and restart. Four installed stop and callback schedules. |
| Does an HTTP retry duplicate the business effect? | [Inbound HTTP](workstreams/ic-services.md#inbound-http) and [outbound HTTPS](workstreams/ic-services.md#outbound-https) | Two inbound submissions or one replicated outcall can reach an operation more than once. The application supplies authentication and receipt semantics. |
| Can we retry after an uncertain payment? | [Payment peer rules](workstreams/peer-payment.md) | One withdrawal, two attempts, one selected provider policy. Ledger deployment correspondence remains open. |
| Does the implementation produce the same observations? | [PocketIC replay](workstreams/delivery-replay.md) | Committed checkpoints, including a real counterexample to permanent deduplication. |
| Can an expired retry safely outlive its receipt? | [Transaction expiry](workstreams/transaction-expiry.md) | One immutable transaction in a finite FIFO model, plus a separate 300-slot installed test. The original effect can remain unknown. |
| Did this installed owner follow its rule? | [Owner scenarios and TLA+ replay](workstreams/installed-apps.md#check-a-private-owner) | Named queries, exported updates and a finite schedule. Hidden writes remain open. |
| Can each child pass while the group is wrong? | [Nested owner laws](workstreams/owner-laws.md) and [Rust snapshot checks](workstreams/reducer-graph.md#compose-rust-checks-across-private-owners) | The app declares the participants and joint law. A missing writer can escape the model. |
| Which key is first in a price range? | [Ordered Map and Set laws](workstreams/owner-collections.md#choose-the-best-crossing-order) | Symbolic selection and removal, plus finite native comparisons on Nyxus and Hylix. The app owns the ordering and settlement rules. |
| Can a timeout justify a refund? | [Peer recovery](workstreams/peer-recovery.md) | Two orders compete for capacity. A refund requires a retained final refusal. Progress assumes funding and fair scheduling of recovery requests and callbacks. |
| Can a guarantee cross a package boundary? | [SDK contract inventory and caller](workstreams/sdk-contracts.md) | Exact producer and caller checks for their stated domains. No automatic native-to-Wasm import. |
| Can an order ship without a confirmed payment? | [Initialization and preservation](workstreams/delivery-induction.md) | Arbitrary trace lengths for the specified finite order model. No claim about arbitrary apps or peer code. |

Use the [test prerequisites](../../docs/testing.md) and [pinned TLC tool](workstreams/async-delivery.md#run-the-checks).
Run `python3 -B tools/test.py run --suite tla --suite downstream` for the
models, installed replay and native contracts. The
[`downstream:automatic-retry` task](../tools/automatic_retry.py) checks the
[automatic graph](../../cdk-rsx/crates/cdk-rsx-takt-generator/tests/fixtures/remote.takt.json)
under a remaining and an exhausted retry budget. It requires an actual
automatic wake and a counterexample to scheduling at expiry. For a property
over multiple peers, see the [cluster extension](workstreams/ic-protocol.md#add-an-application-property-to-the-cluster).

Run `--task proof:takt-retry`
in a clean checkout with the provisioned Kani installation. The
[packaged rehearsal](../../docs/building.md#qualify-the-packaged-proof-inputs)
exercises a separate registry consumer. None of these commands publishes a
release or upgrades a live canister.

## First milestone — one delivery between two canisters

Start with [Chat’s `DeliverRemote` state](../../tests/canisters/rrt-chat/src/workflows/send/send.takt.json),
its [participant contract](../../tests/canisters/rrt-chat/src/workflows/send/rules.rs)
and [Rust operation](../../tests/canisters/rrt-chat/src/workflows/send/operations.rs).
The property to prove is that an uncertain delivery under `Reconcile` cannot
trigger a second business operation before the first outcome is resolved.

- [x] Check the [finite TLA+ pilot](workstreams/async-delivery.md). Let the
  peer commit a delivery, then trap in the transport acknowledgement callback.
  Check rollback, cleanup and replay of the same frame with one peer effect.
  Separately check that an unknown business reply blocks a new Takt attempt.
- [x] Compare both traces with actual SDK executions. Distinguish a Reactor
  acknowledgement trap from a native Takt callback trap in the
  [callback fixture](../../tests/pocketic/callback-safety.mjs). Feed Chat a
  malformed business reply and try a manual retry before reconciliation.
- [x] Reach both normal completion and the uncertain state. Exercise malformed
  replies, interleaved updates, explicit reconciliation, upgrade refusal with
  active callbacks and a populated KEEP after draining.
- [x] Require a model counterexample for blind retry and for treating
  transport acceptance as business confirmation.
- [x] Reproduce the blind retry control against the generated app model.
  Check the retention bound when the [receiver evicts receipts](../../tests/canisters/rrt-chat/src/chat/mod.rs).
- [x] Run the pilot from a separate consumer app with the packaged SDK.
  Point each result back to `/States/DeliverRemote` and the relevant Rust
  binding. Require no app-authored assumptions about ICP behavior.

## Implementation checklist

Checked items cover the named workflow subset, evidence domain and fixtures.
Open items track SDK implementation proofs and application-specific obligations.

### 1. Model ICP execution centrally

- [x] Register the existing Reactor models and a reusable TLA+ example in
  the optional `tla` suite. Check safety without fairness and progress with
  explicit scheduling assumptions. Require a progress counterexample when
  acknowledgement fairness is removed.
- [x] Pin the [System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
  and [abstract behavior](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/)
  revisions. Map each rule to an executable transition and an observable check.
- [x] Model message commit and rollback, immediate dispatch failure without a
  callback, committed dispatch, intervening messages and reply or reject.
  Include a Rust future that completes immediately. Neither an `.await` nor
  closing a Store scope establishes an IC commit boundary.
- [x] Distinguish returned business errors, traps, cleanup success and cleanup
  traps. Include best-effort `SYS_UNKNOWN` with and without a peer effect.
  Cover timer recovery, resource exhaustion and synchronous upgrade rollback.
- [x] Check [IC service boundaries](workstreams/ic-services.md) against pinned
  sources. Exercise sibling callbacks, management stop and restart, HTTP
  upgrades, streamed replies, outcall decisions and late charges. Compare
  selected schedules to installed canisters.
- [x] Inventory [System API contexts and management methods](workstreams/ic-platform.md).
  Check identity, query side effects, system tasks, memory, resource limits,
  code replacement, snapshot replay and asynchronous service results.
- [x] Check [uploaded metadata and data](workstreams/ic-platform.md#can-restoring-the-sender-pay-twice),
  partial loads, receiver replay, timer metadata and fleet observations.
- [ ] Verify coordinated recovery of multiple installed participants
  against their actual histories, outstanding calls and replay guards.
- [ ] Establish correspondence beyond the tested schedules, including
  actual gateway certification, validator behavior and outcall pricing.

### 2. Export versioned SDK contracts

- [x] Define a machine-readable [contract](foundation.md#what-a-downstream-proof-may-consume)
  with source and tool identities, target, preconditions, guarantees, trusted
  dependencies, bounds and exclusions. Start with the call adapter, Executor,
  Store, Reactor and Takt. Extend to Wire, Rechain and memory engines.
- [x] Recheck [one native Takt guarantee](workstreams/takt-retry.md#import-one-manual-admission-guarantee)
  with the matching Rust sources, compiled participant declarations and
  caller graph. Require a fresh Kani result, the intended counterexample
  for a broken guard and 48 distinct guard states per remote. The native
  theorem stops at admission to the ready queue.
- [x] Compare an installed [replay](workstreams/application-replay.md)
  with the native fixture's argument length. Refuse the combined import
  when the request lies outside its domain, even after the task retires.
  Length agreement leaves the other preconditions open.
- [ ] Establish each [SDK contract](workstreams/sdk-contracts.md) on the
  consumer's target and prove its concrete caller preconditions. For Takt
  this still includes the runtime identity, actual saved request, resource
  bounds and Wasm correspondence. As a first case, cover the actual
  37-byte Chat request through capture, block and refusal. Verify the
  retained contents and available queue capacity on that path.
  Extend beyond the one-task harness before
  claiming general orchestration correctness. Keep [experimental stubbing](composition.md)
  outside qualification until the instrumentation and admission gaps close.

### 3. Generate obligations from Takt

- [x] Emit finite TLA+ data from the same validated representation as the
  Rust bindings. Preserve state order, JSON pointers, operation identities,
  retry and deadline policies. Keep app properties in a separate module.
  Test automatic retries on a graph that declares them.
- [x] Enumerate handlers, operations, retry rules, declarations and generated
  lines with the locked generator. Distinguish the declared operations type
  from unresolved concrete Rust bindings. Require a compiled participant
  and reachable route for remote witnesses. Report unsupported paths.
- [x] Model a logical timeout with a live Reactor address. Check the ReadOnly
  case with retry budget left in TLC, the engine test and the Kani guard.
  Require the blocked request and address to survive manual refusal.
- [x] Require receipt retention as a peer obligation of Idempotent operations.
  For possible deadlines check delivery before, at and after expiry, plus
  refusal at and after expiry. Exercise real capacity eviction during the
  [same blocked task](workstreams/application-replay.md). A failed premise
  prevents dependent claims from passing. General retention remains open.

### 4. Compose the asynchronous lifecycle

- [x] Extend the [single-frame model](workstreams/async-delivery.md) to
  competing operations and three canisters. Cover batching, lost acknowledgements,
  reordered business replies, shared permit limits, timers and upgrade admission.
  Track saved bytes per frame even when later transport batches regroup them.
- [x] Check [recovery after a lost reply](workstreams/peer-recovery.md)
  with `tla:recovery`. Require a counterexample when the desk refunds
  based on a lookup that preceded delivery of the order.
- [x] Follow one operation from admission through dispatch, callback, cleanup,
  retry or reconciliation and restore. Check exact saved bytes, ownership,
  scope release before suspension and separate logical and physical counts.
  Derive reachable states beyond the [current KEEP snapshots](workstreams/takt-keep.md).
- [x] Connect the [generated sequential workflow](workstreams/workflow-lifecycle.md)
  to dispatch, callback, cleanup, timeout, retry and reconciliation. Witness
  the modeled choices, waits, committed results, success and refusal paths.
  Include suspended handlers, competing successes and delayed physical retirement.
- [x] Check [parallel joins](workstreams/workflow-parallel.md) for a single
  fork with independent chains of tasks.
- [x] Generate a [composed execution model](workstreams/workflow-composed.md)
  for all eleven state kinds. Exercise nested forks, child scheduling, signals,
  competing replies and concurrent executions of one graph. Preserve the
  source visit, attempt and join order. Require one execution to explain
  all installed checkpoints.
- [x] Connect workflow steps and independent owner actions to
  [thunk decisions and message commits](workstreams/owner-turns.md).
  Check stale selectors, multi-dispatch refusal, trap rollback, explicit
  resolution after a committed write and reopening the recovery watch.
- [x] Compare [installed checkpoints](../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#match-an-installed-execution-to-a-workflow)
  against one path through either generated graph, optionally composed
  with application state. Preserve the ordinary safety search and test
  individually reachable observations that cannot occur together.

### 5. Expose application invariants and diagnostics

- [x] Implement `cdk-rsx prove` with workflow selection and
  `--explain`. Bind the invariant and generated obligations to the
  [build receipt](../../cdk-rsx/crates/cdk-rsx-cli/src/build.rs), locked SDK,
  features, compiler, target and Wasm hash.
- [x] Report each named invariant independently, including its model
  result, reachability witness, assumptions, owners and failed premises.
  Strict mode remains nonzero while implementation obligations are open.
- [x] Check local Takt workflows and return structured unsupported selections.
  Check a [two-slot timer and a Rechain issuance ledger](workstreams/installed-apps.md)
  on the built image. Compare the retained projection with decoded events
  and a separate reducer decision after each action.

### 6. Replay counterexamples

- [x] Map the shortest TLC manual retry counterexample to workflow, source
  pointer, canister pair, operation key and saved bytes. Compare the durable
  observations with the [application's own client adapter](workstreams/application-replay.md).
  Report unmapped schedules and internal steps the host cannot observe.
- [x] Translate reproducible traces into local PocketIC scenarios. Compare
  committed state, replies and resource counts with the model using the
  [callback](../../tests/pocketic/callback-safety.mjs) and
  [timer](../../tests/pocketic/lifecycle/timer-recovery.mjs) fixtures.
  Report cases the host cannot force. Keep execution evidence separate from proofs.

### 7. Distribute and recheck proofs

- [x] Package matching contract manifests and reproducible proof inputs in
  the CLI for each qualified SDK release. Test a clean downstream install. Change the
  workflow, SDK, target and ICP model independently and reject stale evidence.

### 8. Extend beyond bounded histories

- [x] Prove initialization and preservation across every admitted transition
  of the [single-operation Order model](workstreams/delivery-induction.md)
  before claiming safety for arbitrary histories of that model. State fairness, funding,
  wakeup and peer responsiveness requirements separately for progress.
- [x] Expose [application induction](workstreams/induction.md) with checks for
  nonempty initial states and steps, invariant establishment, preservation,
  safety and named covers. Keep the symbolic model separate from native evidence.
- [x] Check temporal properties under explicit application fairness premises.
  Drop the premise and require a counterexample with a cycle.

### 9. Verify a reducer through its private memory

The [DAO, ledger, DEX and marketplace rehearsals](../../research/verification/experiments/2026-12-16-owner-proofs/README.md)
showed how an application could pass a decision check while changing state
on refusal, writing the wrong amount on commit or refunding a paid order
through a separate endpoint. The [second round](../../research/verification/experiments/2026-12-16-owner-rehearsals/README.md)
checked these cases on installed apps. It also exposed matching errors in
the app and its expected patches, which motivated an independent owner law.

- [x] Check [native Rechain ordering and Nyxus point updates](workstreams/sdk-contracts.md)
  in selected SDK scenarios and a separate consumer. Keep the bounded tests
  distinct from reusable implementation theorems.
- [x] Bind a [logical projection](workstreams/installed-apps.md#check-a-private-owner)
  to a prepared image. Check initial values, explicit update inventory,
  observed neighbors, ordinary refusals, exact replays, rejections,
  traps and sums across selected calls.
- [x] Explore a [multi-canister design](workstreams/app-kit.md) without a Rust
  build. Model distinct owners, admission, rollback and replay.
- [x] Import application modules from separate directories. Rehearse
  [payment and history](workstreams/peer-payment.md) with opt-in SDK
  standards and a custom peer. Check that the CLI reports the imports.
- [x] Compare [attachment refunds](workstreams/ic-cycles.md) across
  same-message, later-message, caller and cleanup traps on PocketIC.
- [x] Compare [all labeled transitions](workstreams/reducer-graph.md) in a
  finite model with a native command. Include typed refusals, destination
  states, witnesses and deliberately faulty implementations.
- [x] Share [private transitions](../../cdk-rsx/crates/cdk-rsx-rechain/README.md#keep-the-decision-separate-from-the-write)
  across Store and Rechain. Retain the checked binding and write function,
  use native Nyxus or Hylix operations and exercise overlapping loans,
  wrong chains and compile failures. Check [single-use plans and nested owners](workstreams/rechain-pure.md)
  against a bounded loan model.
- [x] Check [private and joint laws](workstreams/owner-laws.md) with
  `tla:owner-laws`. Reject a counter that increases twice for one new row
  even though every child passes its own checks.
- [x] Compare a nested dispatch with an Ashroot child and a local preference
  against a [finite design](workstreams/reducer-graph.md) in `tla:nested-owner`.
  Require a counterexample when the unlogged value changes a recorded outcome.
  Check a [fresh installed path](workstreams/reducer-graph.md#compare-an-installed-path)
  in `downstream:nested-owner` separately from replay and populated KEEP.
- [x] Compare exact recorded events and planned writes on an installed
  schedule. Check the observed steps against an independent TLA+ law.
  Require the law to reject a lost write even with a successful reply.
- [x] Prove [logical Map and Set laws](workstreams/owner-collections.md)
  and compare bounded native operations on Nyxus and Hylix with
  `downstream:owner-collections`. Include guarded edits, replacement,
  removal, membership, length, neighboring keys, range endpoints,
  first-key removal and price priority with arrival order breaking ties.
- [x] Exercise [ordered pages](workstreams/owner-ordered.md),
  [sequence and receipt laws](workstreams/owner-sequences.md) and
  [Ashroot projections](workstreams/owner-indexes.md) in `downstream:owner-kit`.
  Compare actual scans and refusals with the finite model.
- [x] Use the consumer CLI for an independent [DEX bid design](workstreams/dex-bids.md).
  Catch a cancellation that conserves wallet funds but leaves a bid
  underfunded. Check symbolic selection on a separate three-bid book.
- [ ] Identify every internal writer, including initialization, maintenance,
  callbacks, timers and upgrade conversion. Prove the frame across all
  reachable keys and modules, including writes outside direct dispatch.
- [ ] Prove the full reducer path, including aliases, user callbacks,
  record transforms and listeners. Establish exact plan refinement for
  arbitrary admitted states and IC rollback beyond sampled executions.
- [ ] Prove the concrete map and set implementations for arbitrary
  histories. Bind the allocator, key ordering, engine and target. Require
  separate proofs for Nyxus and Hylix before importing a container law.
- [ ] Generate application obligations for authorization, replay, conservation,
  vote eligibility and settlement from the actual entry points. Bind every
  reachable transition to the implementation and real peer evidence before
  qualifying a composed claim.

## What remains the app's responsibility

No blanket guarantee follows from choosing `Reconcile` or `Idempotent`.
The [Chat invariant](../contracts/chat/ChatDelivery.tla) checks the first
mode after an unknown outcome. The installed peer suppresses a duplicate
while the receipt is retained. A fresh execution with the same sender and
nonce after eviction creates a second effect. A transport retry of the
original frame has a different identity and deduplication rule.

One way to bound storage is the [expiry pilot](workstreams/transaction-expiry.md).
Keep a single deadline in the saved transaction, retain the receipt until
the receiver stops accepting the transaction and reject late copies at the
point of effect. Refuse an admission that would evict a live receipt.
Expiry alone cannot establish that the earlier action never committed. To resolve an uncertain
operation, tie the evidence to the exact key and the actual peer effect.
An operator assertion, a successful transport acknowledgement or a declared
Rust safety mode cannot discharge those obligations on its own.

Unbounded peer delivery, refinement of arbitrary compiled Wasm,
trustworthy operator evidence and general verified Rust stubbing remain
outside those scopes. Progress also needs the [explicit scheduling and
environment assumptions](workstreams/delivery-induction.md).
