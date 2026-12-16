# TODO — Downstream application verification

Developers should state business invariants and identify external dependencies.
The SDK should supply the ICP execution rules, generate proof obligations and
explain exactly which claims hold for the built application. No app author
should have to assume what commits across an asynchronous call or a trap.

## First milestone — one delivery between two canisters

Start with [Chat’s `DeliverRemote` state](../../tests/canisters/rrt-chat/src/workflows/send/send.takt.json),
its [participant contract](../../tests/canisters/rrt-chat/src/workflows/send/rules.rs)
and [Rust operation](../../tests/canisters/rrt-chat/src/workflows/send/operations.rs).
The property to prove is that an uncertain delivery under `Reconcile` cannot
trigger a second business operation before the first outcome is resolved.

- [ ] Write the regression first. Let the peer commit a delivery, then trap in
  the caller’s reply callback. Check that the peer effect survives, callback
  writes roll back and successful cleanup releases physical capacity once
  while preserving the unresolved operation’s identity.
- [ ] Reach both normal completion and the uncertain state. Exercise malformed
  replies, interleaved updates, explicit reconciliation, upgrade refusal with
  active callbacks and a populated KEEP after draining.
- [ ] Add a negative control that permits a blind retry. Require a trace that
  violates the retry rule at the intended assertion. Show why a claim of
  indefinite deduplication needs additional evidence when the
  [receiver evicts receipts](../../tests/canisters/rrt-chat/src/chat/mod.rs).
- [ ] Run the pilot from a separate consumer app with the packaged SDK.
  Point each result back to `/States/DeliverRemote` and the relevant Rust
  binding. Require no app-authored assumptions about ICP behavior.

## Work in dependency order

### 1. Model ICP execution centrally

- [ ] Pin the [System API](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/)
  and [abstract behavior](https://docs.internetcomputer.org/references/ic-interface-spec/abstract-behavior/)
  revisions. Map each rule to an executable transition and an observable check.
- [ ] Model message commit and rollback, immediate dispatch failure without a
  callback, committed dispatch, intervening messages and reply or reject.
  Include a Rust future that completes immediately. Neither an `.await` nor
  closing a Store scope establishes an IC commit boundary.
- [ ] Distinguish returned business errors, traps, cleanup success and cleanup
  traps. Include best-effort `SYS_UNKNOWN` with and without a peer effect.
  Cover timer recovery, resource exhaustion and synchronous upgrade rollback.

### 2. Export versioned SDK contracts

- [ ] Define a machine-readable [contract](foundation.md#what-a-downstream-proof-may-consume)
  with source and tool identities, target, preconditions, guarantees, trusted
  dependencies, bounds and exclusions. Start with the call adapter, Executor,
  Store, Reactor and Takt. Extend to Wire, Rechain and memory engines.
- [ ] Check the actual implementation against each contract. Revalidate the
  producer and prove each caller precondition before importing a guarantee.
  Keep the [experimental contract stubbing path](composition.md) disabled for
  qualification until its instrumentation and admission gaps are resolved.

### 3. Generate obligations from Takt

- [ ] Use the [locked generator and source maps](../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md)
  to enumerate remote operations, retry rules, handlers and participant
  declarations. Flag unsupported Rust paths explicitly.
- [ ] Require evidence for peer idempotency, including receipt retention
  across the full retry window. Test immediately before, at and after expiry.
  A declared safety mode alone cannot establish peer behavior.

### 4. Compose the asynchronous lifecycle

- [ ] Follow one operation from admission through dispatch, callback, cleanup,
  retry or reconciliation and restore. Check exact saved bytes, ownership,
  scope release before suspension and separate logical and physical counts.
  Derive reachable states beyond the [current KEEP snapshots](workstreams/takt-keep.md).

### 5. Expose application invariants and diagnostics

- [ ] Design a proposed `cdk-rsx prove` command with workflow selection and
  `--explain`. Bind the invariant and generated obligations to the
  [build receipt](../../cdk-rsx/crates/cdk-rsx-cli/src/build.rs), locked SDK,
  features, compiler, target and Wasm hash.
- [ ] Report each claim as proved, bounded, conditional, unresolved or
  refuted. Show each assumption’s owner, justification and dependent claims.
  Missing evidence, unsupported paths, timeouts and unreachable required
  cases must prevent an unconditional pass.

### 6. Replay counterexamples

- [ ] Translate reproducible traces into local PocketIC scenarios. Compare
  committed state, replies and resource counts with the model using the
  [callback](../../tests/pocketic/callback-safety.mjs) and
  [timer](../../tests/pocketic/lifecycle/timer-recovery.mjs) fixtures.
  Report cases the host cannot force. Keep execution evidence separate from proofs.

### 7. Distribute and recheck proofs

- [ ] Publish matching contract manifests and reproducible proof inputs with
  each qualified SDK release. Test a clean downstream install. Change the
  workflow, SDK, target and ICP model independently and reject stale evidence.

### 8. Extend beyond bounded histories

- [ ] Prove initialization and preservation across every admitted transition
  before claiming safety for arbitrary histories. State fairness, funding,
  wakeup and peer responsiveness requirements separately for progress.
