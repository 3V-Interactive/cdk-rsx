# Check SDK behavior from an application

Use the installed CLI, the pinned Rust compiler and the populated Cargo cache
that built the canister. Run this in a trusted app. Cargo runs its build
scripts and the CLI executes native tests. The check runs offline and needs no
SDK checkout, Java, Kani or replica.

```sh
cdk-rsx build --offline --locked --name payments --out-dir target/payments-build
cdk-rsx proof contracts \
  --build-manifest target/payments-build/payments.manifest.json \
  --require takt --require store --out-dir target/payments-contracts
```

Select at least one family. Use a fresh results directory on every run.
For a proof workspace, place these checks after the design and fault checks
in the app's `proof/verification.toml`. Keep the app's own claim checks.

```toml
[[check]]
name = "canister"
kind = "build"
command = ["{cli}", "build", "--locked", "--name", "payments", "--out-dir", "{out}"]

[[check]]
name = "sdk"
kind = "contracts"
command = ["{cli}", "proof", "contracts", "--build-manifest", "{run}/canister/payments.manifest.json",
           "--require", "takt", "--require", "store", "--out-dir", "{out}"]
```

## Choosing a family

| Family | What a fresh native run exercises | What the app still needs to check |
| --- | --- | --- |
| `takt` | Timeout accounting, request identity, uncertainty, branch resumption and reconciliation | Workflow reachability, actual peer decisions and expiry rules |
| `store` | Prepare, refusal, loan release and a late failure across nested Nyxus and Hylix owners | Owner invariants, the caller's dispatch path and IC rollback |
| `rechain` | Six debit attempts through a recorded Store reducer with replay, refusal, expiry and age cutoff | Identity construction, admission and retention policy for the real action |
| `collections` | 8,192 map and 256 set updates against a separate array model with fault controls | Actual key types, ordering, operations and business invariants |
| `ashroot` | Nyxus unique conflicts, related deletes and rejection before mutation | The app's schema, limits, storage engine and migration |
| `reactor` | Scheduler wakes, stale tickets and yields using a synthetic clock | Delivery, acknowledgement and fairness assumptions |
| `call-adapter` | Refusal of a paused, drained call before the IC system API | The app's callback, trap and recovery paths |

The [scenario catalog](../../contracts/downstream.json) pins test inputs
alongside the [SDK catalog](../../contracts/sdk.json). The CLI verifies the
completed build and derives the selected Wasm library units from Cargo's
build graph. A dependency used only by another workspace member or a build
script cannot satisfy a requirement. The CLI checks reviewed SDK package
versions and implementation hashes, then builds the app's locked native
library in a separate Cargo target. It links probes against matching SDK
package IDs and features, runs the exact named tests and checks the build
and implementation hashes again. Missing, changed, skipped or substituted
cases fail the run. The first run may need to compile native dependencies.

## Read the evidence

Open `report.json` in the output directory. Check `checked`, `wasmSha256`
and each selected `families.<id>.probe.tests`. A `scenarios-checked` status
covers only the listed cases and scope. For example, a successful Takt
probe does not show that the application's retry uses an unexpired receipt.
Exercise that decision with the app's own inputs and a fault control.

Other entries can be `matched-source-only`, `partial-source-match` or
`not-applicable`. In particular, executor, Wire and memory engine families
have no standalone probe in this command. A source match cannot satisfy
`--require`. The report records the compiler, source and catalog identities,
trust assumptions and unresolved obligations. A native test run does not
establish an arbitrary-history theorem or equivalence to installed Wasm.
The CLI sets `importable` to `false`. Keep app-specific models, Rust tests
and installed observations alongside these prerequisites.

For the SDK's full producer suites and third-party dependency review, see
[SDK contracts](sdk-contracts.md).
