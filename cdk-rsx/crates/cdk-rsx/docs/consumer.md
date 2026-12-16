# Use CDK RSX from Cargo

Cargo resolves the app's SDK libraries from its manifest. The `cdk-rsx` CLI
ships the Rust starters and uses the guides and skills in the app's resolved
packages. For an existing app, use the CLI version that matches its SDK release.

## Agent quickstart

Use Rustup, a native build toolchain, and Node.js 24 or newer. On macOS, install
the [Xcode Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/).
Then give your coding agent this prompt.

```text
Help me build an Internet Computer app with CDK RSX 0.1.5.
Use any app description I've already shared. If I haven't shared one, ask
what I want to build. Ask only the questions you need to build the first
working version, then start building.

Install the SDK toolchain and use it to build the CLI.

rustup toolchain install nightly-2026-10-15 --profile minimal --component rust-src
cargo +nightly-2026-10-15 install --locked cdk-rsx-cli --version 0.1.5

Choose a name for my app and create it with cdk-rsx new. Pass --agent codex
in Codex or --agent claude in Claude Code. Read the installed skills and the
guide printed by cdk-rsx docs cdk-rsx docs/consumer.md from the app directory.
Use cdk-rsx new --help to find starter examples. Run cdk-rsx docs with a
resolved SDK crate's package name to locate its README. Read that crate's
guides and Rust source in the same downloaded package.

Implement my app, run cdk-rsx build, and test its main user flow in local
PocketIC through the generated IC Wire client.
```

## Build Quickstart

The quickstart uses one Rust toolchain for the CLI and canister builds. The
host CLI also builds with stable Rust 1.100 or newer. When an app command needs
the canister compiler, the CLI selects the pinned nightly and installs it with
`rust-src` if needed. It uses Node to emit the Wire JavaScript runtime and codec.

The `--agent` option resolves the starter's Cargo dependencies and installs
the core skills and any matching library skills in the new project. For a
different starter, see [Runnable examples](#runnable-examples).

The first build can fetch dependencies and create the app's lockfile.
If you change dependencies after creating the lockfile, run `cdk-rsx lock`
and review the lockfile diff before building. The command uses the same
pinned Cargo as the builder.
This also applies after `skills sync` creates the initial lockfile.
Use `cdk-rsx build --offline --locked` once the compiler and dependencies are
cached. Keep wasm64 as the default. Select `--wasm-target wasm32-unknown-unknown`
for an app that uses that target. From a workspace, use `--package` to select the
canister and pass the same features you intend to deploy.

The default output directory is `artifacts/`. Install the prepared `<app>.wasm`
and keep its manifest, checksums, and generated IC Wire bindings, runtime, and
codec together. Finish skill sync and scenario edits before starting the build.
Keep growing logs and build caches outside the application source snapshot.
If the builder reports an input change, inspect the first
changed path and retry with frozen inputs. Use `--generated-dir` for generated
trees within the app.

## Try the generated client locally

Choose a PocketIC executable that runs on your host and works with the test
client. The [PocketIC 16.1.0 release](https://github.com/dfinity/pocketic/releases/tag/16.1.0)
has builds for Linux and macOS on x86-64 and ARM64. Set `POCKET_IC_BIN` to its
absolute path. If your Linux PocketIC or profiler build needs a custom
shared-library search path, set `POCKET_IC_LIBRARY_PATH` for the local runner.
From the generated app, follow its README to build and install the test
dependencies. This command tests a fresh install of an app named `counter-app`.

```sh
cdk-rsx test --artifact artifacts/counter-app.manifest.json \
  --scenario test/rehearse.mjs --output artifacts/quickstart-test.json
```

The runner verifies the installed Wasm hash and calls the scenario's
`seed(context)` function. Quickstart uses the generated client to populate the
counter, check refusals, and read back the final count. Put your app's actions
and assertions in `seed`, and export `args(context)` if your constructor takes
a non-unit value. Choose a fresh report path for each run. To exercise retained
state after an upgrade, use the [KEEP rehearsal](#rehearse-locally-with-an-app-scenario).

Keep the starter's pinned test client. The CLI submits each requested PocketIC
tick once. Slow installs can return HTTP 202 and finish with a JSON `null`
result. The report's `ticks.submitted` counts all submissions. Compare
`ticks.asynchronous` with `ticks.completed` for the subset that required polling.
Await calls that advance rounds sequentially. A busy server (HTTP 409) or
an ambiguous submission stops the test. For explicit concurrency, submit
ingress messages first and drive their rounds from a single loop.

Quickstart's `increment(0)` returns `false`. A malformed frame traps before
the handler runs. The test sends raw bytes through PocketIC as the controller
to reach the decoder and checks that the count stays unchanged. See
**Test a rejected Wire request** in `cdk-rsx docs cdk-rsx-wire docs/guide.md`
for the exact rejection messages and how to distinguish a client-side error.

For two canisters, [install a peer and test a cross-canister call](peer-testing.md).
The example uses a separate Wire client for each image, explicit callers,
an unavailable peer, a successful update and a replay.

When writing your own test, use the generated constructor codec even for a
unit constructor. A constructor taking a Rust `(u64, u32)` tuple has one
argument slot, so a client can encode it with `constructor.encode([[1n, 23]])`.
For a unit constructor, use `constructor.encode([null])`.
[Wire client value shapes](../../cdk-rsx-wire/docs/guide.md#calls-clients-and-artifacts)

For an install or upgrade on ICP, use the [ICP CLI deployment guide](deployment.md).

## Design before building

Try `cdk-rsx model init proof` and `cdk-rsx model check --help` for a
two-canister design. The `--example rechain` app has a smaller model and a
native `model compare` test of its pure decision. Choose your own model,
projection, command and finite domain. Use `cdk-rsx model export kit`
to reuse the SDK's modules with an app-specific driver. State which inputs,
outcomes, callers and other writers you actually checked.

## Check a workflow or installed business rule

For a registered Takt workflow, write a property and a reachability witness
before building. This local example uses the state names from the
[timed wait guide](../../cdk-rsx-takt/docs/timed-wait.md). Save the module
as `proof/Venue.tla`.

```tla
--------------------------- MODULE Venue ---------------------------
EXTENDS WorkflowLifecycle
ReviewAfterWait == Committed("Review") => Waited("Hold")
NeverReviewed == ~(phase = "Succeeded" /\ Committed("Review"))
===================================================================
```

Save `proof/Venue.cfg` beside it.

```text
SPECIFICATION Spec
INVARIANT ReviewAfterWait
```

Use Java 21 and the [TLA+ tools 1.7.4 JAR](https://github.com/tlaplus/tlaplus/releases/tag/v1.7.4).
Set `jar` to its path. The CLI verifies the pinned SHA-256. Use fresh output
directories and the same CLI for both commands.

```sh
run=$(mktemp -d)
cdk-rsx build --name app --locked --out-dir "$run/image"
cdk-rsx prove --build-manifest "$run/image/app.manifest.json" \
  --workflow src/workflows/permit/permit.takt.json --tlc-jar "$jar" \
  --invariants proof/Venue.tla --witness NeverReviewed \
  --out-dir "$run/proof" --explain --bounded
```

TLC must reach a successful review and check the invariant on every
explored state. `Committed` denotes the workflow accepting success.
`Waited` denotes crossing the modeled deadline. The search follows
`StartAt` and the generated edges for at most one graph's worth of visits
and two attempts per task. Rust selectors and handler effects are abstract.
Check that the actual deadline and stored rows match the model in PocketIC.

For a remote retry property use `EXTENDS WorkflowData` and add
`CONSTANT Mode = "Safety"` between `SPECIFICATION` and `INVARIANT`.
The CLI selects the compiled participant at each remote node. For example,
use `NoBlindSend == safety = "Reconcile" => issuedAt = 0` with
`NeverDenied == ~(safety = "Reconcile" /\ ~pending /\ phase = "Denied")`.
Select the relevant `task.pointer` in both predicates if the workflow has
several remote tasks. Check the original request bytes, peer effect and
receipt lifetime independently. A peer can evict a valid receipt before
a delayed retry arrives.

For a fresh installation without a Takt graph, use `--installed-scenario`.
This mode requires the local test dependencies and `POCKET_IC_BIN` from
[the local client guide](#try-the-generated-client-locally). It accepts a custom owner schedule
or either of two fixed Wire interfaces. Store the JSON next to `test/package-lock.json`
before building. For a two-slot booking app, the following `test/timer.json`
maps two updates and three queries.

```json
{"kind":"deadline","slots":[0,1],"reserve":"reserve","approve":"approve",
 "ticket":"ticket","occupants":"occupants","timer":"sweep_status"}
```

The driver checks competing reservations, early approval, refusal after
the saved deadline while dispatch is paused, and release after resuming.
The `append-once` profile checks a Rechain issuer with two keys and three
roles. It compares each decision, recorded event and retained projection
through issuance, cancellation and repeated attempts. These profiles assume
the specified protocol. For other interfaces, use an app-specific scenario
with `cdk-rsx test`.

```sh
cdk-rsx prove --build-manifest "$run/image/app.manifest.json" \
  --installed-scenario test/timer.json --bounded --explain --out-dir "$run/local"
```

Read `report.json` for each claim's scope, witness and open assumptions.
Strict mode returns nonzero while implementation obligations remain.
`--bounded` accepts a complete finite check. A failed comparison, missing
witness, unsupported selection or stale input still fails. Use
`--check PATH_TO_REPORT` with a fresh `--out-dir` to repeat the run.

### Check a private owner

Use `--installed-scenario test/owner.json` to exercise your own updates.
The following example targets the generated quickstart counter. The
controller can increment the counter. Zero is a normal refusal, while a
guest request fails the controller guard.

```json
{
  "kind": "owner",
  "args": [7],
  "projection": {"total": {"method": "count", "args": []}},
  "initial": {"total": 7},
  "excludedUpdates": {
    "set_dispatch_paused": "The counter sends no messages.",
    "<cdk-rsx internal> timer_executor": "The counter registers no timers."
  },
  "steps": [
    {"actor":"guest","method":"increment","args":[1],"outcome":"reject","reject":"controller required"},
    {"actor":"controller","method":"increment","args":[1],"outcome":"commit","reply":true,"patch":{"total":8}},
    {"actor":"controller","method":"increment","args":[0],"outcome":"refuse","reply":false}
  ]
}
```

Name every update exported by the prepared Wasm. Exercise at least one
commit per method or give an explicit exclusion reason. Use `--explain`
to see the actual inventory. For a multi-row projection, include an
unchanged neighbor on at least one commit. Write only changed query
results in each patch. For a transfer, add a group such as
`"conserve":{"credits":["/alice","/bob","/fees"]}` to check the initial
sum throughout the run, independently of the expected patches.

Use `$int:42` for a Wire bigint and `$primary`, `$alternate`, `$guest` or
`$controller` for principal bytes. A step can also use `$actor`.
Specify the exact reply, including unit variant values such as
`{"err":{"tag":"Unauthorized","value":null}}`. A deliberate canister trap
uses `"outcome":"trap"` and a `trap` substring. A guard rejection uses
`reject`. Both require unchanged observed state. For Rechain, add
`"history":{"method":"history_page","eventType":"Transfer","chain":0}`
and the expected `event` on each commit. Use `"fixedPage":true` in
`history` for a start-only query with a fixed page of eight.

The CLI exports the reusable map and set model in
`verification/proofs/owner-collections/OwnerCollections.smt2` under the
proof output. Recheck its laws separately with Z3 4.15.4 and
`python3 -B verification/tools/owner_collections.py model --output /tmp/owner-laws`
from that output directory. Choose a fresh output path.
Your queries and expected transitions are still application obligations.
Only the supplied schedule and observed projection are checked. Hidden
writers, peers, callbacks and upgrades need separate evidence.

## Build a supported KEEP candidate

Freeze and populate the installed baseline before modifying its supported
contracts. Retain the prepared Wasm, source and build receipts, lockfile, and
original generated client. Open its original artifact directory for preflight.
[Application phases and retained contracts](../../../../docs/evolution.md)

For an app-only release, build the candidate with the same locked SDK
packages, toolchain, target, and real paths used for the app, Cargo home,
Cargo target, and Rust sources. Use a fresh artifact directory for each
build, for example `--out-dir artifacts-v2`. Path remapping can change the
compiler class even when the SDK versions and app source match.
Keep the exact CLI executable used for the supported baseline. The CLI's
build compiler and profile contribute to its recipe.
To reproduce a v0.1.0 baseline, use that release's exact tools and
instructions. [CDK RSX v0.1.0](https://github.com/3V-Interactive/cdk-rsx/releases/tag/v0.1.0)

```sh
cdk-rsx upgrade preflight \
  --baseline /build/v1/app.manifest.json \
  --candidate /build/v2/app.manifest.json
```

A different target requires a candidate built for the installed target. A
changed compiler class requires qualification of the exact pair. When the
classes match, check any declared predecessor and rehearse a populated
upgrade. Verify supported old-client reads, fresh writes, and rollback on a
rejected upgrade. Keep original artifacts at their recorded paths. Changing
the locked SDK package set or switching build tools can change the build
identity. Qualify that transition before deploying it to production.
[Build compatibility](../../../../docs/compatibility.md)

For an SDK-only bump with a reviewed compatibility registry for your build,
keep the same app memory declarations and bind the rebuild to the original
receipt.

```sh
cdk-rsx build --locked --upgrade-from /build/v1/app.manifest.json \
  --compatibility-registry /build/reviewed/approved.json --out-dir artifacts-v2
```

Before compilation, `--upgrade-from` checks the same Wasm target, app package,
library and **resolved app features**. To see the predecessor's flags and
the feature names Cargo enabled, inspect the saved manifest.

```sh
node -p "const b = require('/build/v1/app.manifest.json').canonicalBuild; [b.feature_options, b.features]"
```

Start with the same `--features`, `--all-features` or `--no-default-features`
options. Check the app's `[features]` table if the sets still differ. A
changed default can enable a new feature even with the same command line.
The CLI accepts equivalent selections in any order and checks the compiled
features again before publishing the artifacts.

For a local rollback test that deliberately enables an incompatible feature,
build that test image separately without `--upgrade-from`. Use a fresh output
directory and [rehearse the expected rejection](#rehearse-locally-with-an-app-scenario).
Keep that image out of the supported upgrade path.

If the exact build still needs qualification, use the compatibility guide
above. The CLI does not treat an unreviewed alias as an approval. A passing
build checks the predecessor's SDK policies. It does not replace the
installed KEEP rehearsal or admit a changed application contract.

Use the installed app's dispatch switch to hold new calls during the KEEP
rehearsal. Check whether outstanding work can be kept and verify that
successful restore resumes dispatch. [Pause outgoing dispatch for KEEP](dispatch.md)

### Rehearse locally with an app scenario

Keep the completed artifact directories at their recorded paths. Install
`@dfinity/pic` and `@icp-sdk/core` beside your scenario, using the versions
in the generated Quickstart's test lockfile. Pass the original V1 and each
successor in upgrade order:

```sh
POCKET_IC_BIN=/absolute/path/to/pocket-ic cdk-rsx upgrade rehearse \
  --baseline /build/v1/app.manifest.json \
  --candidate /build/v2/app.manifest.json \
  --scenario test/rehearse.mjs --output /build/v2/rehearsal.json
```

The runner starts an isolated PocketIC instance, verifies artifacts, and
checks the installed module. In your scenario export:

- `seed({ baseline, call, expectedRejection })` to populate V1 and return
  expected app state. The runner passes the requested trap substring in
  `expectedRejection` for a rejection test. Use its presence to select a
  conflicting population for the same pair of builds.
- `verify({ baseline, previous, current, step, state, call })` to check
  state and fresh writes after each upgrade. Use
  `call(image, method, ...args)` to select the original or successor
  generated client. Each image supplies `wire`, `descriptor`, and the
  matching `createPayloadCodec` for payloads encoded inside replies.
- `args({ image, step })` when the constructor is non-unit. Return the
  full Wire argument tuple. Step zero is the first install.

For a rejection test, pass one candidate and `--expect-rejection 'trap text'`.
Export `rollback({ baseline, state, call })` to check the original app state
and make a fresh write. The runner compares the installed module and stable
memory across the rejected upgrade. It can verify the saved V1 artifacts after
the app's source changes.

For example, use the same schema change twice to add a unique index.
Seed distinct values in the ordinary run, then use a second fresh run with
`--expect-rejection` and seed two rows that share the proposed unique key.
In `rollback`, read both rows through the original client and exercise a
write that V1 still allows. The Ashroot starter uses `expectedRejection`
in `test/rehearse.mjs` to choose the seed population for its separate
unique-index candidate.

The same context supplies `callAs(sender, image, method, ...args)` for access
checks and `pic`, `canisterId`, and the controller `sender` for direct local
PocketIC calls.

## Install skills in the application

After building or fetching the app's locked dependencies, install a skill
from the app directory. The CLI selects the skill from the resolved
SDK packages and writes it into the project's Codex or Claude skill directory.
Choose `--agent codex` or `--agent claude`.

```sh
cdk-rsx skills sync --agent codex
```

To add the optional profiling skill, run `cdk-rsx skills install cdk-rsx-profile --agent codex`.

Run `sync` again after changing the lockfile or enabled features. It selects
the app lifecycle skills and the matching Ashroot, Rechain, and Takt skills
when the selected canister uses those crates. Choose the canister with
`--package` in a workspace and pass the same features as its build. Sync tracks
the source version and file hashes of each managed skill and reports local
edits for review.

| Skill | When to use it |
| --- | --- |
| `cdk-rsx-app-create` | Start a canister and prove a feature through its generated client. |
| `cdk-rsx-app-build` | Build prepared Wasm and generate matching Wire clients. |
| `cdk-rsx-app-test` | Run local PocketIC tests with the prepared Wasm and generated client. |
| `cdk-rsx-app-deploy` | Install or upgrade a canister using ICP CLI. |
| `cdk-rsx-app-evolution` | Change an existing app or plan its first production release. |
| `cdk-rsx-takt-evolution` | Change a workflow definition while preserving admitted executions. |
| `cdk-rsx-rechain-evolution` | Add history actions or fields for independently upgraded readers. |
| `cdk-rsx-ashroot-evolution` | Rehearse evolving tables, indexes, and relationships on a populated canister. |
| `cdk-rsx-profile` | Capture and compare local execution costs with the [RSX profiler](profiling.md). |

## Find the source and guides for the resolved version

Run `cdk-rsx docs PACKAGE` from the application directory after fetching its
locked dependencies. It prints the absolute path of the resolved package's
README. To locate a shipped guide, example or test helper, supply the file's
path relative to the package root. The command prints a path. Open it to
read the file, or copy a helper into your own test directory before editing.
Use `PACKAGE@VERSION` to select among resolved versions of the same name.
Pass the same feature flags as the build for optional dependencies.

```sh
cdk-rsx docs cdk-rsx docs/consumer.md
cdk-rsx docs cdk-rsx-store docs/authoring.md
# In the corresponding Ashroot or Rechain starter
cdk-rsx docs cdk-rsx-ashroot examples/leaderboard.rs
cdk-rsx docs cdk-rsx-rechain docs/verify-history.mjs
```

| Task | Package | File |
| --- | --- | --- |
| Start and build | `cdk-rsx` | `docs/consumer.md` |
| Declare roots, memory owners, scoped services and transient fields | `cdk-rsx-store` | `docs/authoring.md` |
| Test a pair of canisters in one PocketIC instance | `cdk-rsx` | `docs/peer-testing.md` |
| Open or convert an installed memory contract | `cdk-rsx-store` | `docs/upgrades.md` |
| Page through stable keys with a client cursor | `cdk-rsx-collections` | `docs/guide.md` |
| Keep a scheduled workflow and its deadline | `cdk-rsx-takt` | `docs/timed-wait.md` |
| Restore timer registrations | `cdk-rsx-timers` | `README.md` |
| Bound public and peer calls | `cdk-rsx-wire` | `docs/guide.md` |
| Add Wire fields or cases | `cdk-rsx-wire` | `docs/evolution.md` |
| Evolve tables and indexes | `cdk-rsx-ashroot` | `docs/authoring.md` |
| Select retained heap, encoded stable records, or fixed-width stable collections | `cdk-rsx-engine-nyxus`, `cdk-rsx-engine-hylix`, `cdk-rsx-engine-minima` | `README.md` |
| Author exact graph operations | `cdk-rsx-graph` | `docs/guide.md` |
| Start Reactor and send a typed request | `cdk-rsx-reactor` | `README.md` |
| Branch with ordered Choice selectors or evolve a workflow | `cdk-rsx-takt` | `docs/authoring.md`, `docs/evolution.md` |
| Record and evolve history | `cdk-rsx-rechain` | `README.md`, `docs/history-evolution.md` |
| Verify a Rechain certificate, tip and block chain | `cdk-rsx-rechain` | `docs/verify-history.md` |
| Serve certified HTTP and Rechain history | `cdk-rsx-rechain` | `docs/composed-http-certification.md` |

## Runnable examples

Create any of these examples with the installed CLI and follow the generated
README. Each includes an installed test driven by its generated IC Wire client.

| Command | What it exercises |
| --- | --- |
| `cdk-rsx new counter-app` | Typed root, scoped Nyxus access, and a first PocketIC test |
| `cdk-rsx new ashroot-demo --example ashroot` | Mixed-engine tables, Reindex, Recode, and rollback on a rejected migration |
| `cdk-rsx new permit-demo --example takt` | Generated workflow, bounded admission, and retained workflow decisions |
| `cdk-rsx new notices-demo --example rechain` | Shared Reactor startup, retained public history, and generated-client reads |

For larger examples, see the [SDK's integration fixtures](../../../../tests/README.md).

| Fixture | What it exercises |
| --- | --- |
| [Quickstart](../../../../tests/canisters/quickstart/README.md) | A non-unit Wire constructor, scoped Nyxus access, and original-client Wire evolution |
| [Hylix Quickstart](../../../../tests/canisters/hylix-quickstart/README.md) | One stable-memory provider, a private Hylix owner, and KEEP |
| [Chat](../../../../tests/canisters/rrt-chat/README.md) | A shared Reactor scheduler, Rechain reducers, and generated Takt with queued-reply KEEP |
| [Ashroot](../../../../tests/canisters/ashroot-probe/README.md) | Mixed-engine tables, KEEP, Reindex, and Recode |
| [Reactor peer](../../../../tests/canisters/rrt-callback-probe/README.md) | Standalone Reactor delivery and drained KEEP |
| [Pending Takt](../../../../tests/canisters/rrt-pending-local-probe/README.md) | KEEP with pending workflow work |
| [Rechain archive reader](../../../../tests/canisters/rechain-archive-reader-probe/README.md) | Certified history, a retained archive checkpoint, and mixed-history reads by an old client |
| [SDK KEEP qualification](../../../../tests/canisters/engine-composition-probe/README.md) | Package-scoped qualification with native, actual IC, and rollback controls |
