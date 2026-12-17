# Check a thunk across an IC message boundary

A vault holds a credit, then records a notice. Each dispatch runs pure
reducers over private owner slices. The thunk selects the new hold before
sending the second action. What should the next message see if the second
dispatch fails?

| Outcome in one message | Committed actions | Effect on the vault |
| --- | --- | --- |
| Both dispatches succeed | Hold, Notify | One credit reserved and one notice |
| Notify returns a business refusal or the chain is busy | Hold | One credit reserved without a notice |
| Notify traps, the caller traps afterward, or the host rejects the message commit | None | Neither dispatch takes effect |
| Both succeed, then Takt blocks on an oversized result in a successful message | Hold, Notify | The reservation and notice remain |

This distinction matters to recovery. Retrying Open after a partial success
must preserve the existing hold. A second hold for the same key would
debit the customer twice. If a partial hold is unacceptable, make both
changes in one dispatch or model an explicit repair.

## Check the design

From a fresh directory, set `jar` to the [pinned TLC JAR](async-delivery.md#run-the-checks).
Export the [application kit](app-kit.md) and copy the editable example.

```sh
cdk-rsx model export --target ic kit
mkdir proof
cp kit/verification/proofs/owner-turns/Settlement.* proof/
cp kit/verification/proofs/owner-turns/VaultOps.tla proof/
cdk-rsx model check --target ic --model proof/Settlement.tla --tlc-jar "$jar" \
  --witness NeverPartial --witness NeverRecovered --out-dir settlement
```

[VaultOps](../../proofs/owner-turns/VaultOps.tla) checks conservation of
two credits, uniqueness of holds, notice membership, action counts and
replay from empty memory. The history contains the accepted actions.
The proof recomputes owner state from those actions. The thunk's selected
authorization becomes an action field so replay can use the original decision.

[Settlement](../../proofs/owner-turns/Settlement.tla) exercises one reservation
and two outstanding read-only inquiries about a lost confirmation.
Check `NeverPartial.log` for the one-action history. In `NeverRecovered.log`
both callbacks trap, both cleanups commit, KEEP rebuilds the recovery watch,
and reconciliation posts the authenticated result once.

Try changing `Fault = "None"` to `Fault = "MissEpoch"` in
[Settlement.cfg](../../proofs/owner-turns/Settlement.cfg). Run again with a fresh
output directory. The `Authority` counterexample revokes permission and grants
it again during a suspension. The old snapshot still says enabled. Its generation
has expired. Restore the configuration before checking other properties.

## Choose a projection and a turn

[OwnerTurns](../../proofs/app-kit/OwnerTurns.tla) works on either proof target.
Supply your own image, request type, dispatch function and host rule.

```tla
T == INSTANCE OwnerTurns
IC == INSTANCE ICRules
View(p) == <<p.enabled, p.epoch>>
Permit(p, snapshot) == p.enabled /\ T!Fresh(snapshot, p, View)
Declared(p, q, snapshot) == T!Depends(p, q, snapshot, View, Permit)

CommitBatch(before, requests, returned, fits) ==
    LET run == T!Run(before, requests, Dispatch)
    IN T!Finish(before, run, returned, fits, IC!Commit)
```

- Compare decisions, action payloads and replies on pairs of states with
  equal selector results. Vary every omitted field you want to test.
  The example flips one unrelated display setting. `HiddenRead` makes
  it affect permission and fails `Selectors`. This checks the chosen pairs.
- Capture `View` before an await. Revalidate it against current memory
  immediately before the dependent write. Use an epoch when the path
  between equal values matters.
- `Dispatch(current, request)` can read the latest tentative state and
  construct an action. Return a record with `kind` and `state`, as in
  [Rechain](../../proofs/app-kit/Rechain.tla)'s `Dispatch` or unlogged
  `Transition`. Use [owner laws](owner-laws.md) for private and joint invariants.
- `Run` stops on the first noncommit. `RunWhile(before, requests, Dispatch,
  Continue)` lets a thunk continue after a refusal or busy result according
  to `Continue(result)`. A trap always stops and restores the turn's starting
  image. The `results` sequence still describes tentative prefixes.
- Put all writes that can roll back together in one image. `Finish` applies
  the supplied host rule to the entire turn. On IC, `fits` represents the
  host commit limit. Model a later Takt payload limit independently. Split
  at suspension and allow competing messages before resuming.
- `Restored(before, after, Durable, Volatile, Rebuild)` compares durable
  projections and independently reconstructs transient data from the old
  durable projection. Supply the actual supported upgrade contract.

## Attach the same reducer to a Takt workflow

The example assumes the local task `Open` is the only writer, each execution
uses its own hold key, and each invocation runs in its own message. Adapt
these assumptions before reusing it. If other operations share that message,
group their writes under the same rollback rule.

`Initial(first)` returns a singleton containing the empty vault.
`Advance(chain, b, c)` receives the shared vault and the workflow observations
before and after each transition. It uses `c.execution` as the key and selects
outcomes by `c.kind`, `c.name` and `c.event`. It includes both an early refusal
and a refusal after the first write. Unrelated steps preserve the image.
An empty set of successors fails the check. Bind a real application's
operation key, distinct from attempt identity, if it can span executions.

In an application with a local Open task, save the following as `proof/Holds.tla`
next to `VaultOps.tla`.

```tla
---- MODULE Holds ----
EXTENDS WorkflowOperations
V == INSTANCE VaultOps
Conservation == V!Safe(owner)
NeverBoth == ~(owner.memory.held = {1, 2})
NeverPartial == ~(owner.memory.held = {1} /\ owner.memory.notices = {})
====
```

Save `proof/Holds.cfg` and include all three files in the
[build snapshot](../../../cdk-rsx/crates/cdk-rsx-cli/README.md#check-a-takt-workflow-with-tlc).

```text
SPECIFICATION OperationSpec
INVARIANT Conservation
```

Use the application's manifest and workflow paths.

```sh
cdk-rsx prove --build-manifest artifacts/vault.manifest.json \
  --workflow src/workflows/local/local.takt.json --tlc-jar "$jar" \
  --compose 2 --compose-window 1 --operations proof/VaultOps.tla \
  --invariants proof/Holds.tla --witness NeverBoth --witness NeverPartial \
  --out-dir artifacts/vault-proof --bounded --explain
```

This checks two concurrent executions over one vault with a window of one
unsettled branch and one exceptional outcome per execution. Remove
`--compose-window 1` to explore the full configured graph. A witness for
both holds requires that the executions can both write. A partial hold
requires that the model includes a failure after writing.

## What recovery assumes

The standalone example assumes a durable issuer decision and uses
[Recovery](peer-recovery.md) to match the source and full request, including
the nonce. The first valid answer wins. A late answer cannot post again.
[ICRules](../../proofs/ic-protocol/ICRules.tla) applies cleanup to the state
before a trapped callback. Skipped callbacks and trapped cleanups leave the
desk unchanged. Installation waits for both physical inquiries to retire.
A rejected install preserves the old image. A successful KEEP reconstructs
the pending watch. This fixture has a single fixed request. For multiple
orders, include each outstanding request's identity in the durable projection
and derive the pending set from those records.

Safety holds across 113 reachable states without fairness. Progress starts
only once probing has begun. Under weak fairness of callback handling and
authenticated reconciliation, both inquiries eventually retire and a decision
is saved. Without reconciliation fairness the caller can wait forever after
losing both replies. The checks assume a result is available for reconciliation.
They leave issuer behavior outside this scenario, correspondence to Rust and
installed Wasm, and the actual schedule of host commits to separate evidence.

From a checkout, run [the complete control suite](../../proofs/owner-turns/check.py)
with a fresh output directory. It checks safety, progress, eight witnesses,
ten faulty implementations of the model rules and the missing fairness case.

```sh
python3 -B verification/proofs/owner-turns/check.py --jar "$jar" --output "$scratch/owner-turns"
```
