# Check business rules on a fresh installation

Use `cdk-rsx prove --installed-scenario` to check a **finite schedule** against
one built canister. The [driver](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/installed.mjs)
makes real Wire calls on a private PocketIC instance. The
[checker](../../../cdk-rsx/crates/cdk-rsx-cli/src/prove/installed.rs) verifies
the installation, caller identities, ordered checkpoints and each comparison.
It can check a reducer without a Takt workflow or a timer without a remote task.
The optional owner law uses TLC. The other installed checks need no Java.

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

The CLI regenerates `installed.mjs` from its embedded driver, chosen schedule
and pinned JSON. It runs `cdk-rsx test` with that script and verifies the
manifest, installed module hash, scenario and PocketIC identities and tick
completion in `installed-test.json`. Read `observations.json` for the
ordered actions, actors and replies. The owner driver records the observed
query results. The fixed schedules record comparison pairs with the expected
value followed by the observation. The report adds the
reducer decisions and the first failing checkpoint per claim. Indices into
the schedule start at one. Ledger block numbers start at zero.

`--check` revalidates the old inputs and evidence, installs again and
compares the new observations and claims. It also checks the Node executable
and installed dependency files because Cargo excludes `node_modules` from
the source snapshot. A stale input, incomplete install, unsupported adapter,
unreached prerequisite or timeout cannot pass. For runner failures read
`installed.log` and the test report. The output directory must be fresh on
each run.

## Check a private owner

Use `kind` = `owner` for a ledger, vote, exchange or another synchronous
operation with a queryable result. The [scores scenario](../../../tests/pocketic/owner-scores.json)
uses a private Nyxus map. It observes two keys and the count through ordinary
queries. It replaces one value, checks the other, removes a row and requests
removal again. It also exercises the controller guard. The
[application law](../../../tests/pocketic/verification/OwnerLaw.tla) specifies
the transition independently. To repeat the entire example from the repository
root, run the following command with [test prerequisites](../../../docs/testing.md),
the pinned [TLC jar](async-delivery.md#run-the-checks) and Z3 4.15.4.

```sh
python3 -B tools/test.py run --task downstream:owner-installed
```

For your own app, put `owner.json` next to the test package lock and
`OwnerLaw.tla` in your app before building. Run the same command as in
[Run and repeat](#run-and-repeat) with `scenario=test/owner.json`.
Add `--owner-law OwnerLaw.tla --tlc-jar "$jar"` on both invocations for an
independent transition check. The owner scenario also works without TLC.

### Choose the projection and writers

* `projection` maps each logical name to a query `method`, `args` and optional
  `actor` (default `guest`). Use 1 to 64 distinct queries. Include a neighboring
  key, counter or second module whenever you claim that a change is local.
  No raw memory key or loan needs to leave the owner.
* `initial` gives every query's exact result after a fresh install.
  A `patch` gives the **complete new result** of each changed query.
  Each step advances the expected state independently of the observed reply.
  With multiple queries, at least one commit must leave a neighbor unchanged.
  With just one query the CLI makes no `UntouchedRows` claim.
* The CLI reads every `canister_update` export from the prepared Wasm,
  including raw methods and SDK endpoints absent from the generated client.
  Exercise each through a commit or map its exact name to a nonempty reason
  in `excludedUpdates`. Calls that only trap or fail a guard do not qualify a
  writer. `--explain` prints the actual inventory. The report separates
  scheduled outcomes, exclusions and lifecycle exports under `inputs.writers`.
  Inspect `<cdk-rsx internal> timer_executor`, `reactor_turn` and
  `set_dispatch_paused` when present. An app with timer or transport effects
  needs separate schedules for those writers.
* Optional `conserve` maps group names to distinct JSON pointers into
  the query results, for example
  `{"supply":["/pool/reserve","/wallet/balance","/fees"]}`.
  Every group needs at least two nonnegative integer values with a sum
  that fits in u128. The reference sum comes from `initial`. The checker
  recomputes it on the installation and every observation, including ticks.
  Verify that the paths count each asset once and include all liabilities.
  Distinct query names alone cannot establish that.

### Describe calls and expected effects

Use 2 to 256 ordered `steps`, at least two actors, a commit and an ordinary
business refusal. Each step names the `actor`, update `method` and `args`.
The actors `controller`, `primary`, `alternate` are self-authenticating
principals from bytes 1, 11 and 22 respectively. The `guest` is anonymous.
Use `$primary`, `$alternate`, `$controller`, `$guest` and in a step `$actor`
for their principal bytes. Use `$int:42` for a BigInt, double the first
dollar sign in literal text and use JSON numbers only for safe integers.
The driver checks the generated argument codec round trip. Expected tagged
values include the unit payload, for example
`{"err":{"tag":"Unauthorized","value":null}}`.

| Outcome | Additional fields | Required observation |
| --- | --- | --- |
| `commit` | `reply`, nonempty `patch`, optionally `event` | Exact success and planned writes. Unlisted query results stay unchanged. |
| `refuse` | `reply` | Exact business error, false or absent option. State and history stay unchanged. |
| `replay` | `reply` | Repeat an earlier commit with the same actor, method, arguments and successful result. State and history stay unchanged. |
| `trap` | `trap` substring | PocketIC reports a canister trap and the observed state and history are unchanged. |
| `reject` | `reject` substring | PocketIC reports a canister rejection with unchanged observed state and history. |

A successful update may return an `ok` value, a present option, true or unit.
The driver distinguishes a unit result from an absent option using the Wire
descriptor. A host failure or a codec exception cannot serve as a trap.
Use `advanceMs` before a call to advance the clock and tick, with a total
budget of one day. The clock starts at 4,000,000,000,000 ms at the start
of the schedule. The intervening tick must leave the projection unchanged.
Use a dedicated timer or multi-canister test when the tick should change it.

For Rechain, supply `history` with `method`, numeric `chain` and `eventType`.
Register a stable Wire payload name in the generated descriptor. A Rust
type used only as an argument can appear under a generated name. The reader
calls the guest query with a u64 start and page size eight. Set
`"fixedPage":true` for a start-only query serving that size.
On each commit specify the complete expected `event`. The driver encodes it
as a one-item payload, checks the codec round trip and compares the new
original disclosure byte for byte. It checks the source, chain, indices,
exactly one append and the previous block prefix. At most 64 public records
and 64 KiB per event are supported. History is optional. Without it there is
no claim about an append, a receipt or certification.

### Check the calls against TLA+

A wrong expected patch can agree with a wrong write. Supply a separate
`OwnerLaw` module to check actual query results and calls without reading
those patches. The module declares `CONSTANT Null` and defines
`Initial(rows)` and `Step(before, role, method, args, kind, answer, after)`.
The example above is a complete module. Use standard TLA+ modules only.

The [replay model](../../contracts/owner/OwnerTrace.tla) calls `Initial`
at checkpoint zero and `Step` once per observed update. Roles and methods
are strings. The response kind is `"reply"`, `"reject"` or `"trap"`.
The answer is the actual decoded reply or message text. JSON objects
become functions on string keys, arrays become one-based sequences and
null becomes the model value `Null`. BigInts keep their `$int:` string
encoding. Empty objects, unsupported text and numbers outside TLC's
supported range leave the law unresolved. Keep laws deterministic and
check the exact role, operation, arguments, reply and affected state.

TLC must visit the installation and every checkpoint. The checker also
reruns the predicate for every scheduled commit with the same successful
reply and the prestate substituted for the poststate. An overly weak law
that allows a lost write fails `RejectsLostWrite` and remains unresolved.
A mismatch against a real observation refutes `MatchesOwner`. Inspect
`OwnerTrace.log` and the generated `owner-model/` files. The repeated run
checks the former model, source, image, tool and observations.

These are finite checks on a fresh instance. The law can still encode
an incorrect policy. Neither the schedule nor the law enumerates unobserved
writes, proves rollback for all traps or establishes how another canister
executed a request. For local data-structure obligations use the exported
[Map and Set laws](owner-collections.md) separately.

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
