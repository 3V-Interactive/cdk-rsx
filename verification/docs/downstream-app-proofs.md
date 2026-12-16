# Downstream application verification

Developers should state business invariants and identify external dependencies.
The SDK should supply the ICP execution rules, generate proof obligations and
explain exactly which claims hold for the built application. No app author
should have to assume what commits across an asynchronous call or a trap.

## What an app can check

Start with the [CLI guide and property example](../../cdk-rsx/crates/cdk-rsx-cli/README.md#check-a-takt-workflow-with-tlc).
After building the app, select its workflow, state a business invariant and
supply a negated reachability predicate. The SDK owns the transition system.
A successful bounded run can still leave Rust handlers, peer behavior and
reconciliation evidence unresolved. Read the report before relying on a claim.

**The CLI currently imports no SDK implementation guarantees.** It checks
the identity of the build, generates a retry model and runs TLC. The SDK's
Rust proofs and native scenarios run separately. The [packaged app trials](../../research/verification/experiments/2026-12-16-downstream-apps/README.md)
found identical model results for builds with different installed behavior.
In particular, the retry model selects a remote state and a safety mode
after an unknown outcome. Reaching that model state does not establish that
the app can take the route or uses the selected mode.

| Question | Check | Boundary |
| --- | --- | --- |
| Can the SDK publish a blind retry? | [Takt source harnesses](workstreams/takt-retry.md) and [generated policy model](../../cdk-rsx/crates/cdk-rsx-takt-generator/README.md) | One task with saved bytes and a selected policy. Rust predicates remain obligations. |
| What survives a trap or an upgrade? | [IC rules and three-canister model](workstreams/ic-protocol.md) | Pinned spec correspondence with bounded operations, permits and symbolic funding. |
| Does the implementation produce the same observations? | [PocketIC replay](workstreams/delivery-replay.md) | Committed checkpoints, including a real counterexample to permanent deduplication. |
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

Checked items apply to the named models and fixtures. Open items identify
where an app still needs a connection to its own code or evidence. Start
with the pending timeout and participant mode checks in section 3 before
using model traces as application witnesses.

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

### 2. Export versioned SDK contracts

- [x] Define a machine-readable [contract](foundation.md#what-a-downstream-proof-may-consume)
  with source and tool identities, target, preconditions, guarantees, trusted
  dependencies, bounds and exclusions. Start with the call adapter, Executor,
  Store, Reactor and Takt. Extend to Wire, Rechain and memory engines.
- [ ] Check the actual implementation against each contract. Revalidate the
  producer and prove each caller precondition before importing a guarantee.
  Keep the [experimental contract stubbing path](composition.md) disabled for
  qualification until its instrumentation and admission gaps are resolved.
  The [scenario checker](workstreams/sdk-contracts.md) currently matches
  installed sources. Its example caller covers one paused dispatch case.
  Start with one Takt retry guarantee, require the matching producer run
  and show that each concrete transition satisfies the model under the
  caller's actual policy, target, request and resource bounds.

### 3. Generate obligations from Takt

- [x] Emit finite TLA+ data from the same validated representation as the
  Rust bindings. Preserve state order, JSON pointers, operation identities,
  retry and deadline policies. Keep app properties in a separate module.
  Test automatic retries on a graph that declares them.
- [ ] Use the [locked generator and source maps](../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md)
  to enumerate remote operations, retry rules, handlers and participant
  declarations. Flag unsupported Rust paths explicitly. Distinguish the
  declared operations type from the actual implementation of `Bindings`.
  Keep generic policy tests separate from witnesses for the installed
  participant. A Reconcile witness must require a reachable Reconcile task.
- [ ] Represent a logical timeout with an outstanding Reactor address.
  Check the ReadOnly case with a remaining budget against the engine.
  Preserve the blocked request and refuse retry while the address is live.
- [ ] Require evidence for peer idempotency, including receipt retention
  across the full retry window. Test immediately before, at and after expiry.
  Also test capacity eviction before the last retry arrives. The current
  model assumes duplicate suppression on delivery. Require a producer
  guarantee or leave every dependent application property conditional.

### 4. Compose the asynchronous lifecycle

- [x] Extend the [single-frame model](workstreams/async-delivery.md) to
  competing operations and three canisters. Cover batching, lost acknowledgements,
  reordered business replies, shared permit limits, timers and upgrade admission.
  Track saved bytes per frame even when later transport batches regroup them.
- [x] Follow one operation from admission through dispatch, callback, cleanup,
  retry or reconciliation and restore. Check exact saved bytes, ownership,
  scope release before suspension and separate logical and physical counts.
  Derive reachable states beyond the [current KEEP snapshots](workstreams/takt-keep.md).
- [ ] Connect the generated workflow to the lifecycle model. Start from
  `StartAt`, follow the actual branches, waits and replies, and expose
  committed application changes. Check that the selected app's successful
  and refused outcomes are reachable. The shared protocol examples run
  independently of the generated retry checks today.

### 5. Expose application invariants and diagnostics

- [x] Implement `cdk-rsx prove` with workflow selection and
  `--explain`. Bind the invariant and generated obligations to the
  [build receipt](../../cdk-rsx/crates/cdk-rsx-cli/src/build.rs), locked SDK,
  features, compiler, target and Wasm hash.
- [ ] Report each claim as proved, bounded, conditional, unresolved or
  refuted. Show each assumption’s owner, justification and dependent claims.
  Missing evidence, unsupported paths, timeouts and unreachable required
  cases must prevent an unconditional pass. The current report groups
  application invariants into one result. Map obligations such as receipt
  retention to every named invariant that relies on them.
- [ ] Support local Takt workflows and Rechain applications. Give unsupported
  selections a structured report even when no remote task exists. Check
  timer guards against the installed workflow and expose the correspondence
  between a reducer, recorded events and its retained projection.

### 6. Replay counterexamples

- [ ] Map model steps and state changes to canister, workflow, operation key
  and original JSON location. Reduce failing schedules while preserving the
  violated property. Check the same observable state after each replay step.
  The [delivery replay](workstreams/delivery-replay.md) handles authored
  fixture schedules. Connect a downstream application's own counterexample
  to its installed clients and expected observations.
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


## What remains the app's responsibility

No blanket guarantee follows from choosing `Reconcile` or `Idempotent`.
The [Chat invariant](../contracts/chat/ChatDelivery.tla) checks the first
mode after an unknown outcome. The installed peer suppresses a duplicate
while the receipt is retained. A fresh execution with the same sender and
nonce after eviction creates a second effect. A transport retry of the
original frame has a different identity and deduplication rule.

To rely on idempotency, bound receipt retention through the last possible
delivery or prove durable duplicate suppression. To resolve an uncertain
operation, tie the evidence to the exact key and the actual peer effect.
An operator assertion, a successful transport acknowledgement or a declared
Rust safety mode cannot discharge those obligations on its own.

Unbounded peer delivery, refinement of arbitrary compiled Wasm,
trustworthy operator evidence and general verified Rust stubbing remain
outside those scopes. Progress also needs the [explicit scheduling and
environment assumptions](workstreams/delivery-induction.md).
