# Check business rules on a fresh installation

Use `cdk-rsx prove --installed-scenario` to check a **finite schedule** against
one built canister. The [driver](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/installed.mjs)
makes real Wire calls on a private PocketIC instance. The
[checker](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/installed.rs) verifies
the installation, caller identities, ordered checkpoints and each comparison.
It can check a reducer without a Takt workflow or a timer without a remote task.
Neither selection requires Java or TLC.

## Run and repeat

Use a disposable local app with one of the interfaces below. The JSON files
map an app's methods and data to the checks. Copy the relevant file into the
app's `test/` directory, alongside its `package-lock.json`, before building.
Install the [local test prerequisites](../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#try-the-generated-client-locally)
and set `POCKET_IC_BIN` to the chosen executable. From the app directory,
with a current Cargo.lock and the same CLI for the build and both checks, run

```sh
npm ci --ignore-scripts --prefix test
run=$(mktemp -d)
scenario=test/ledger.json
cdk-rsx build --locked --name app --out-dir "$run/image"
check_app() {
  cdk-rsx prove --build-manifest "$run/image/app.manifest.json" \
    --installed-scenario "$scenario" --explain --bounded "$@"
}
check_app --out-dir "$run/first"
check_app --check "$run/first/report.json" --out-dir "$run/second"
```

For the timer use `scenario=test/timer.json`. If a scenario or lockfile
lives outside the app, include each with `--source-file` at build time.
Use the normal build options for [local package archives](../../../docs/building.md).
Keep proof output outside the source snapshot. Protect these files as test
data since they include actual calls, payloads and replies.

The CLI regenerates `installed.mjs` from its embedded driver, fixed schedule
and pinned JSON. It runs `cdk-rsx test` with that script and verifies the
manifest, installed module hash, scenario and PocketIC identities and tick
completion in `installed-test.json`. Read `observations.json` for the
ordered actions, actors, replies and comparisons. Each comparison lists
the expected value followed by the observation. The report adds the
reducer decisions and the first failing checkpoint per claim. Indices into
the schedule start at one. Ledger block numbers start at zero.

`--check` revalidates the old inputs and evidence, installs again and
compares the new observations and claims. It also checks the Node executable
and installed dependency files because Cargo excludes `node_modules` from
the source snapshot. A stale input, incomplete install, unsupported adapter,
unreached prerequisite or timeout cannot pass. For runner failures read
`installed.log` and the test report. The output directory must be fresh on
each run.

## Issue and cancel once

The [ledger adapter](../../../tests/pocketic/verification/ledger.json)
describes the calibration registry from the
[downstream trials](../../../research/verification/experiments/2026-12-16-downstream-apps/README.md).
Use `kind` = `append-once` for this contract. The two decimal strings in
`keys` select distinct u64 identifiers. The constructor `args` can include
`$primary` and `$alternate` for two authorized principal byte strings.
The anonymous guest is unauthorized.

| Mapping | Required Wire behavior |
| --- | --- |
| `submit` | Update taking the key and an `issue` or `cancel` tagged value. The reply returns the committed block number or a business error. Use `$key` inside the operation for the current u64. |
| `history` | Query taking a u64 start and page size 8. Return a Rechain page under `ok`, with consecutive IDs, the installed source principal and original disclosures. |
| `projection` | Query by key returning an optional row. Both rows start absent. |
| `eventType` and `event` | Registered single-item Wire event type and its field mapping for `$key`, `$actor` and `$operation`. |
| `row` and `cancellation` | Map `$actor`, `$index` and `$value` from each recorded action. The issued row also includes `$cancellation`, initially absent. |

The schedule spans three prior states, two actions and three roles in
18 updates. The expected reducer admits four updates. Each authorized
principal issues one key and cancels the other principal's key. All
other attempts must be refused, including another cancellation.

* `ReducerDecision` checks admission against the independent two-key model.
  `NoRepeatCancellation` isolates the three repeated cancellation attempts.
* `SingleMatchingEvent` compares the unchanged block prefix, returned index
  and exactly one new payload against the encoded request, caller and key.
* `RefusalUnchanged` compares both rows and the entire history before and
  after every refusal.
* `RetainedProjection` decodes and replays the observed history after each
  update. It compares issuer, values, cancellation and block references with
  both query results. An unknown key or invalid transition fails this check.

The reader accepts at most 64 public records and a 64 KiB event codec.
It checks observed block contents and source identities. Certificate trust
and commitment validation have a [separate procedure](../../../cdk-rsx/crates/cdk-rsx-rechain/docs/verify-history.md).
The schedule does not exercise archive redirects, redactions or KEEP.

## Approval before and after a wait

The [timer adapter](../../../tests/pocketic/verification/timer.json) uses
`kind` = `deadline` and two distinct u8 slot indices. It maps updates
`reserve(slot)` and `approve(id)` plus queries `ticket(id)`, `occupants()`
and `timer(id)`. A reservation returns a u64 ID, and a ticket exposes
`slot`, `stage` and `deadline_ns`. The timer query returns an optional
tagged status. The controller must be able to pause and resume dispatch
through `set_dispatch_paused`. The default constructor arguments are `[null]`.

1. Pause dispatch, reserve two slots under distinct principals and try
   taking the second slot again. `ExclusiveReservation` requires `Occupied`
   and both original occupants.
2. Approve the first reservation before its deadline. `EarlyApproval`
   requires a successful reply and the `Booked` stage.
3. Resume until both timer queries return `Waiting` with the exact retained
   deadlines. Pause again and advance the PocketIC clock past the second
   deadline. While that ticket is still `Held`, `DeadlineGuard` requires
   `TooLate` and unchanged ticket and occupants.
4. Resume dispatch. `TimeoutRelease` requires `Preserved` and `Booked` on
   the first slot, `Released` and `Expired` on the second, and only the
   first slot occupied.

Each drain or timer wait has a 40-tick limit. The driver fixes the initial
clock for repeatability and advances it by less than a day. It checks
before and after the deadline at millisecond resolution. It does not force
equality at a specific nanosecond or simultaneous ingress.

## Exercise a failure

Use separate disposable copies of the app for these controls. Keep the
adapter unchanged, rebuild each copy, and point the command at its own
manifest. For the example mappings, require the following failures.

| Deliberate change | First counterexample |
| --- | --- |
| Accept cancellation of any existing row, even an already cancelled one | At update 16 the primary inspector cancels the first key again. `NoRepeatCancellation` and `ReducerDecision` fail. |
| Have the recording hook increment the event key while committing the original row | At update 5 the first issuance breaks `SingleMatchingEvent` and `RetainedProjection`. |
| Pass zero to the approval deadline guard instead of the current time | At checkpoint 3 `DeadlineGuard` sees approval after the deadline. The second slot stays booked at checkpoint 4. |

Inspect the refuted claim and its `firstFailure` in `report.json`. A build
error, missing comparison or failed installation cannot serve as a successful
negative control.

## Interpret the result

A successful sample reports `observationStatus: bounded` and a conditional
claim. The app owns the mapping between the selected endpoints and its
committed business state. The local execution also depends on PocketIC,
Node dependencies and generated clients. These are explicit assumptions
in the report. An observed mismatch refutes that claim on the indicated
schedule. A missing observation leaves the affected checks unresolved.

Only `--bounded` accepts a complete passing sample for CI. Strict mode
returns failure. The implementation remains unresolved across other values,
histories, schedulings and deployments. These checks supply no general Wasm
proof or SDK theorem.
