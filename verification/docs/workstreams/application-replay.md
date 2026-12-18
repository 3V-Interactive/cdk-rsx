# Replay a manual retry on two installed canisters

A failing TLA+ invariant gives a sequence of abstract states. To see which
states the application can actually reach, use the compiled policy and the
app's generated clients. Keep the same blocked execution, operation key and
request bytes throughout. A new submission with the same nonce tests a
different property.

## Run the Chat example

Follow [the packaged rehearsal](../../../docs/building.md#qualify-the-packaged-proof-inputs)
with `--proof-pocket-ic`. The rehearsal builds Chat with the local
`delivery-pilot` feature, creates a variant with Idempotent safety and
Receipt evidence, and installs two fresh instances per scenario. The
[adapter](../../../tests/pocketic/verification/replay-chat.mjs) verifies
the peer module hash. The fresh-test runner verifies the sender.

| Check | Expected observation |
| --- | --- |
| `BoundBlindRetry` on Reconcile | The faulty model issues a retry. The installed sender returns `UnsafeRetry` and keeps the original request blocked. |
| `BoundShortReceipt` on Idempotent | The sender admits attempt two after eviction. The same stored operation produces two effects, at sequences 1 and 302. |
| `Application` with `RequireRetry` | The application incorrectly requires every eligible manual retry to be accepted. TLC finds the refusal and the installed sender reproduces it. |

The pilot damages the business reply after the first commit. The controller
observes the resulting block before attempting any recovery. It submits
distinct messages through position 300, checks the original receipt, adds
one more and confirms eviction. It pauses peer dispatch for the manual
decision so it can observe attempt two before the peer consumes it.

The peer has a capacity limit. Elapsed time plays no role in the eviction
test. The operation uses the default absent retry deadline. The adapter
relies on that implementation fact because the snapshot does not expose
the saved Takt policy deadline. Transport expiry, logical timeout and the
retry policy deadline have different meanings. The compiled-policy tests
separately partition time before, at and after a possible deadline.

The installed Chat request has 37 argument bytes. Compare this with the
[native Takt fixture](takt-retry.md#import-one-manual-admission-guarantee)
in `replay.nativeRequest`. Its two eight-byte arrays represent the original
and saved arguments. Neither truncating Chat's request nor padding a shorter
one preserves the contract. The comparison uses the original bytes even
when the final observation has retired the task.

Add `--takt-producer "$checkout"` to a Reconcile replay to exercise this
boundary. Expect the producer's own evidence to be bounded, the installed
refusal to be observed and the combined result to be unresolved. The native
contract must have `imported: false`. On an eight-byte request the diagnostic
is `length-matched-only`. The caller must still establish the key, time,
resource and target conditions.

The [expiry pilot](transaction-expiry.md) runs separately on fresh shards.
It fixes a deadline in the transaction, protects live receipts under pressure
and rejects a retry queued before expiry that arrives after eviction. Keep
the original short-receipt case as a control for peers without that contract.

## Adapt the scenario

Include the app-owned `.mjs` adapter, test package lock and TLA+ property
in the source snapshot before building. Use the local
[client prerequisites](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#try-the-generated-client-locally).
Set `POCKET_IC_BIN` and `jar` to the selected PocketIC executable and
[pinned JAR](async-delivery.md#run-the-checks). With the packaged Chat
consumer as the working directory, set `manifest` to its build manifest.

```sh
out=$(mktemp -d)
cdk-rsx prove --build-manifest "$manifest" --offline \
  --workflow src/workflows/send/send.takt.json --tlc-jar "$jar" \
  --invariants proof/AlwaysRetry.tla --witness NeverRefused \
  --replay-scenario test/replay-chat.mjs --replay-case Application \
  --bounded --explain --out-dir "$out/refusal"
```

This command should exit nonzero. Read `claims` for the refuted application
claim and `replay.comparison` for the reproduced checkpoints. Use the check
ID of a different failed invariant to select it. For the single applicable
compiled control, omit `--replay-case`. The CLI uses TLC's breadth-first
counterexample to the named invariant. It retains the full trace and
projects the shortest failing path to these observable checkpoints.

| Model action | Observation |
| --- | --- |
| Initial unknown outcome, ResolveUnknown | The live task is blocked with one peer effect and attempt one. Unknown and blocking can occur in the same turn. |
| Wake | Before manual admission, check the unchanged request and first effect. The eviction workload runs between these checkpoints. |
| Retry | Record the actual reply. A refusal retains the blocked request. An accepted call exposes attempt two and its pending address. |
| Deliver, if present | Query the completed result and the peer effect. The live task has retired, so record null key and request and keep the last observed attempt. |

Read `schedule.json` beside `process.env.CDK_RSX_OBSERVATIONS` from the
adapter's `seed` function. Use the generated Wire client and explicit
principals. Record a JSON object at that environment path with these fields.

* `operation` contains distinct `canister` and `peer` principals, the
  `workflow`, `signatureHex`, `pointer`, `step`, `contract`, `execution`,
  `key` and `requestHex`. Use decimal strings for execution and all five
  key fields in namespace, execution, node, visit and version order.
  The workflow step index and the runtime node ID can differ.
* `observations` contains one row per scheduled checkpoint in order.
  Record `modelStep`, `execution`, the live `key` and `requestHex`,
  `phase`, `attempt`, `pending`, the cumulative `effects` for the original
  operation, and `reply` at the decision. Include the peer receipt and
  check its contents against the original input. Never derive an observed
  effect count from the model's prediction.
* `retention` can record app-specific checkpoints such as message counts
  and their corresponding receipt queries.

The [Rust checker](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/replay.rs)
validates operation identity, request, ordered decisions and observed effect
counts. `observed` covers the measured execution. A divergence from a
deliberately faulty transition can be the expected result. A blind retry
or a repeated effect refutes the corresponding obligation. Inspect the
installed test report, observations, schedule and TLC log together.
The adapter is trusted application code. Unmapped actions, automated
retries, pending-address timeouts, deadline-specific schedules, and
arbitrary lifecycle traces remain outside this adapter. It does not impose
an order on internal steps within one IC turn.
