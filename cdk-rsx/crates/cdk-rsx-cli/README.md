# CDK RSX CLI

`cdk-rsx` creates a canister project, builds installable Wasm and IC Wire
clients, finds documentation for resolved SDK packages, and installs their
agent skills. Use `cdk-rsx build --upgrade-from <predecessor.manifest.json>`
to check the target, app package, library and resolved Cargo features before
compilation. Use `cdk-rsx upgrade preflight` to compare compiler policies on
two completed builds. [Build a supported KEEP candidate](../cdk-rsx/docs/consumer.md#build-a-supported-keep-candidate)

Install the CLI through Cargo using the pinned toolchain for your SDK release.
The host CLI also builds with stable Rust 1.100 or newer. Run
`cdk-rsx new --help` for packaged examples and `cdk-rsx --help` for commands and flags.
[Agent quickstart](../cdk-rsx/docs/consumer.md#agent-quickstart) ·
[Build compatibility](../../../docs/compatibility.md)

For an optional dependency, pass the same Cargo features to `docs`,
`skills sync` or `skills install` as to `build`. For example, if the
`workflow` feature enables Takt, run
`cdk-rsx docs --features workflow cdk-rsx-takt docs/authoring.md`.

For host tools that use the generic IC Wire codec, `cdk-rsx tool wire-runtime-js`
exposes the [Wire runtime exporter](../cdk-rsx-wasm/README.md).

## Inspect local workflows and profiles

Both commands write a new, interactive HTML snapshot to a fresh path.
They open in dark mode with a light theme available in the header.
They work offline without Cargo, a viewer server or a running canister.
Keep the snapshots outside the build inputs. In a chat host, follow
[Show workflows and profiles in chat](../cdk-rsx/docs/consumer.md#show-workflows-and-profiles-in-chat).
Check labels before sharing. The view omits raw payloads and source files
but still includes identifiers such as operation names and function symbols.

### Walk through Takt

From a Settlement starter, use the actual workflow document.

```sh
views=$(mktemp -d)
flow=src/workflows/payout/payout.takt.json
cdk-rsx takt view "$flow" --guide workflow-guide.json \
  --focus Credit --output "$views/design.html"
```

Select a state or follow a route. Use `--tab steps` for a list. A guide
explains each operation in user language. Technical details disclose the
bindings. The workflow document supplies the routes, handlers and policies.
The view also works on a proposed graph.
Validate it with `cdk-rsx takt check` and check Rust bindings separately.
A diagram alone cannot establish what ran or which effects committed.

For your own graph, create a draft with
`cdk-rsx takt view "$flow" --write-guide "$views/guide.json"`. Ask the
developing agent to fill each step using the design, its fields and
the code implementing it. Keep a plain-text `title` (100 characters)
and `what` (640) for each step. Add `next` and `risk` (480 each) when
useful. Render with `--guide "$views/guide.json"`. The CLI works offline.
Without a guide the description is limited to the kind of operation.
The guide must match all supplied workflows, versions, displayed graph
digests and step names. Check handler and policy changes separately.
Explanations are for readers and carry no verification authority.

Pass several documents with distinct workflow IDs to switch between
workflows. If your application starts `vault.release` from the state
`Pay` of `market.sale`, for example, show that connection explicitly.

```sh
cdk-rsx takt view sale.takt.json release.takt.json \
  --connect market.sale/Pay=vault.release --focus market.sale/Pay \
  --output "$views/handoff.html"
```

Repeat `--connect` for more links. The CLI checks that both endpoints
exist. These are app descriptions. Confirm them against handlers and
routing. A Rust operation name alone cannot identify the destination.

Supply `--report PATH` for an app proof report from
[`prove --trace-scenario`](#check-a-takt-workflow-with-tlc). Use the
workflow report inside a full plan, such as `workspace/workflow/report.json`.
The view requires a matching document digest, workflow ID and version,
and consistent named checkpoints in order on one modeled execution.
It trusts the supplied report. Rerun verification for current evidence.
Only the labeled checkpoints describe installed observations. Choose
`--tab timeline` to walk through them in model order without inferred timing.

For recorded visits use a saved Takt Inspector JSON export with a graph
(a snapshot, bundle or Snapshot response). Build the guide against that
export. Different runs of the same exported graph can share it.

```sh
cdk-rsx takt view --recording purchase.json --write-guide "$views/purchase.json"
# Have the agent fill in the step explanations before rendering.
cdk-rsx takt view --recording purchase.json --guide "$views/purchase.json" \
  --focus DeliverNFT --tab graph --output "$views/purchase.html"
```

Switch to `timeline`, `history` or `instructions` to inspect recorded
visits, attempts and charges. Check retention warnings before interpreting
a missing event. A recording supplies its own graph and cannot be combined
with documents, `--connect` or `--report`.

The graph connects successful branch returns to the fork's normal
continuation. Select a step to inspect a branch failure or possible failure
that returns to the fork. Inspector exports use `Wait` for both timed waits
and event waits. Check the workflow source before describing the trigger
in a guide. Regenerate a guide if its graph fingerprint has changed.

### Inspect a profiler capture

Use [RSX Profiler exports](../cdk-rsx/docs/profiling.md#show-a-capture-in-chat)
in JSON or gzip, up to 256 MiB expanded.

```sh
cdk-rsx profile view trace.json.gz --focus 1 --output "$views/charges.html"
cdk-rsx profile view candidate.json --baseline original.json --tab compare --output "$views/pair.html"
cdk-rsx profile view run.icprofile --system --tab components --output "$views/host.html"
```

Select a charge for the next measurement to try. The view shows up to
64 executions and 20 functions, with retained totals when available.
`--focus` counts from one in trace or cost-ranked summary order.
Use a symbolized report for attributed functions. Untracked page counts
stay unknown. A breakdown appears only when the ledger reconciles to the
reported total without an adjustment. A comparison requires two exports
of the same kind. The agent still checks workload equivalence and measures
latency, throughput and cycle costs independently.

Choose `--tab compute`, `executions`, `memory`, `functions` or `compare`
to open the relevant question. For [system recordings](../cdk-rsx/docs/profiling.md#whole-system-resources)
use `--system` with `overview`, `components` or `rounds`. A rounds query
can also be viewed alone. `--tab rounds --focus N` selects the Nth
displayed row, starting at one.

## Run an application proof workspace

Start in your app directory, even before you write Rust. Set `TLC_JAR`
to the [pinned TLA+ tools JAR](#check-a-takt-workflow-with-tlc).

```sh
cdk-rsx proof init
cdk-rsx proof doctor --design-only
cdk-rsx proof check --design-only
```

The default `--target ic` starter models a store and a pickup service.
`proof/Pickup.tla` imports the IC message rules. A callback can trap
after pickup commits. A timeout leaves the item on hold until the store
can confirm pickup. Four witnesses exercise sale, uncertainty, a trapped
callback and recovery. The fault in `Broken.cfg` releases the item on
timeout and must violate `SafeStock`. Edit the model, claim, assumptions,
witnesses and fault together for your own protocol.

Use `proof init --target portable` for a vault with no platform rules, or
`proof init --manifest-only` to add a plan skeleton beside existing models.
Each form preserves existing work. For a working two-canister example use
`cdk-rsx new desk --example settlement --agent codex` and follow its README.
For a complete comparison of native Rust, installed Wasm and an inductive
model, try `cdk-rsx new board --example rechain --agent codex`.

`proof doctor` reads the plan, checks SDK tool prerequisites and suggests
fixes. Add `--json` for a script or `--design-only` to skip implementation
tools. The starter needs Python 3.11+, Java and the correct JAR hash.
Depending on the plan, the full check also looks for the pinned Rust
toolchain and rust-src, Node.js 24+, a local PocketIC executable and
Z3 4.15.4. For `--takt-producer` it checks the presence of the isolated
Kani tools. The producer verifies their identity during the proof run.
Use `--tlc-jar` and `--pocket-ic` to override the environment. Doctor
installs nothing and runs no application commands. Review custom
commands and app dependencies separately.

Review the app's `proof/verification.toml` before running it. Its commands
execute with your permissions from the app root. Version 1 takes an
`inputs` list of relative files and directories, `[[claim]]` entries
with `id`, `property` and `assumptions`, and ordered `[[check]]` entries
with a unique `name`, a `kind`, `claims` and a `command` argument array.
Use `{cli}` for this executable, `{run}` for the fresh run directory,
`{out}` for a check's own path, `{tlc}` for the JAR and `{pocketic}` for
`POCKET_IC_BIN`. CLI options override the environment. No shell is implied.

| Kind | Command and required evidence |
| --- | --- |
| `model` | `model check` for one claim with a reached, noninitial witness. The claim ID names the operator unless `invariant` selects it. |
| `control` | A later `model check` with the same model sources and target must break the operator named by `violation`. Require a transition for a safety fault or a TLC loop for a temporal fault. Select a single temporal property in that control's config. |
| `build` | `build` with one manifest. The runner calls `verify` on its outputs. |
| `contracts` | `proof contracts --build-manifest … --require takt` reruns pinned native SDK tests offline. Repeat `--require` for more families. |
| `workflow` | `prove --workflow …` with a bounded, witnessed application claim. Select its operator with `invariant` when needed. If it differs from the design operator, explain the connection in `mapping` for qualification. |
| `induction` | `model induct` proves properties of an app's SMT relation. |
| `native`, `installed` | `model compare` needs a final native match, plus an installed match for `installed`. |
| `steps` | `model steps` checks observed inputs and outputs against the proved relation. Use comparison and induction reports produced earlier in this run for the same claim. See `verification/docs/workstreams/step-check.md` in a model export. |
| `installed` | Also accepts `prove --installed-scenario …` for a named claim, or `test` and `upgrade rehearse` with app assertions and `--output {out}.json`. |
| `custom` | Any trusted app command, such as a Rust test or an independent verifier. The runner records only whether the command passed. |

Use `--out-dir {out}` for SDK checks except `test` and `upgrade rehearse`.
Place a `build` before each `workflow`, `contracts` or `installed` check
that uses its output. List every claim that uses that build in its
`claims` array. A global SDK check can omit claims on both `build` and
`contracts`. For KEEP the final candidate must use the current build.
A historical baseline can come from an earlier run.
A full `cdk-rsx proof check` requires the design pair for each claim and
at least one workflow, native, installed, steps or custom check per claim.
Keep source files, fixtures and adapters in `inputs`. Keep outputs outside
those paths. Results default to a fresh directory under `target/rsx-proof`.
Pass `--out-dir` to choose another new directory. For an offline staged
registry use `--offline --compatibility-package-archives PATH`.

Use `cdk-rsx proof check --qualify` for stronger implementation evidence.
Each claim needs a matched installed workflow trace with ordered checkpoints
or a `steps` check connecting native and installed observations to an
inductive relation. Keep the build and corresponding checks in the same
plan. If the workflow operator differs or the step guarantees omit the
design operator, add a `mapping` explaining the connection on that check.
Custom checks alone cannot qualify a claim. Use ordinary `proof check`
for plans with temporal properties. The report distinguishes design
progress from finite observations. Qualification requires a
full run and conflicts with `--design-only`. Inspect `qualified` and
`qualifiedEvidence` on each claim in the report. Qualification covers
the recorded paths and model bounds.

Read `report.json`, the individual reports and the adjacent logs. The
runner rechecks input and report hashes. App authors must review whether
the checks cover each claim and whether adapters observe the right state.
A successful run leaves general implementation correctness unresolved.

## Design an app before building

The model commands run without an app manifest, a canister installation or
a network connection. Use Python 3.11 or newer, Java and the pinned TLC JAR
below. Set `jar` to an absolute path and use a fresh output directory per run.

Run `cdk-rsx model targets` to list [proof targets](../cdk-rsx/docs/consumer.md#choose-a-proof-target).
Use `--json` to read the default, starters and supported standards in a script.
Select a target on each `model init`, `model check`, `model compare` or
`model export`. The default `ic` includes canister execution and delivery.
The build chooses the Wasm architecture independently.

```sh
cdk-rsx model init --target ic proof
cdk-rsx model check --target ic --model proof/Market.tla --tlc-jar "$jar" \
  --witness NeverSettled --witness NeverRolledBack --out-dir market-run
```

Edit the stock and sale rules in `MarketReducers.tla`. The top-level model
adds the caller, a payment peer, interleavings, refusal, rollback and
reconciliation. Try releasing a sale on the transport ACK and inspect the
counterexample. Keep a witness that requires success to be reachable.

To start with business rules alone, run the bundled `Notices` design.
The `portable` target includes shared owner, replay and recovery rules.
It leaves host execution to your model. If your rule assumes atomic
rollback on a trap, check that behavior on the intended host separately.

```sh
cdk-rsx model check --target portable --tlc-jar "$jar" --out-dir notices-run
```

Use `cdk-rsx model init --target portable notices` to edit the design,
then repeat the check with `--model notices/Notices.tla`,
`--witness NeverPublished` and a fresh output directory.

To [model a peer](../cdk-rsx/docs/consumer.md#model-a-peer-you-depend-on),
add `--module providers/Tickets.tla` for each application module outside
the design directory. Both model commands discover siblings and accept
an explicit reference to the same file once. Compare `stagedModules`
and `loadedModules` in the report. Import the rules with `INSTANCE` or
`EXTENDS` and exercise the peer with a witness.

To [export transitions](../cdk-rsx/docs/consumer.md#export-model-transitions)
for your replay driver, add `--edges Projection` to `model check --model …`
with JDK 21. Define `Projection` in your model to return the inputs
and outcomes you need for each transition. Check the digest in
`summary.json` before using `edges.ndjson`.

For [IC services](../cdk-rsx/docs/consumer.md#model-ic-services), try
`StopDuringHttp.tla` in the exported kit. It combines an HTTPS request,
management stop and restart, and a callback that can trap.
For [IC execution and recovery](../cdk-rsx/docs/consumer.md#model-ic-execution-and-recovery),
start with `SnapshotDesk.tla` and `--witness NeverReplay`. It restores
one participant while a peer retains a completed payment.

For [token models](../cdk-rsx/docs/consumer.md#choose-a-token-standard),
pass `--target ic --standard icrc` to `model check` or `model compare`.
Run `cdk-rsx model export --target ic kit --standard icrc` to inspect
the modules and examples under `kit/verification/standards/icrc/`. The
family covers ICRC-1 and ICRC-2 ledger operations and ICRC-3 history.

Use the [application kit](../../../verification/docs/workstreams/app-kit.md)
to compose your own protocol. The shared modules are available on the
checker's library path. For a different configuration, proof strategy, or
an optimization experiment, run `cdk-rsx model export --target ic kit`.
Under `kit/verification/`, use the modules in `proofs/` and `targets/ic/`,
the designs in `targets/ic/examples/` and the scripts in `tools/`.
You can instantiate a smaller model, add actions and assumptions
explicitly, or run TLC directly.
Keep app-specific checks in the app. Preserve the inputs and identify which
results came from a custom tool.

## Compare a reducer with its model

Use the [graph comparison](../../../verification/docs/workstreams/reducer-graph.md)
to check every observed outcome, reply and destination for a supplied
finite action set. Start with a bank model, a native Rust program and
four deliberately faulty variants. This example needs Rust on PATH.

```sh
cdk-rsx model compare --target portable --example --tlc-jar "$jar" --out-dir bank-run
```

The `--example rechain` starter includes a second comparison. Its native
test runs the application's recorded dispatch against a fresh Store.
It compares the last notice number, history length and returned index or
refusal. Check block contents separately with the installed client.
From that project, run the following after resolving its dependencies.

```sh
cargo test --locked --lib challenge_alternate_prefixes -- --ignored --nocapture
cdk-rsx model compare --target portable --model proof/NoticeRules.tla --tlc-jar "$jar" \
  --input src/notices/mod.rs --input src/root/mod.rs --input src/history.rs \
  --input proof/notices.rs --input proof/reducer_graph.rs --input Cargo.lock \
  --min-states 7 --require-outcome refusal --out-dir ../notice-graph -- \
  cargo test --locked --lib notice_correspondence -- --ignored
```

The first test [tries several histories](../../../verification/docs/workstreams/reducer-graph.md#try-alternate-prefixes)
that reach the same projection. It also checks that hiding the count
produces a conflict. The graph comparison uses one prefix per state.
The command after `--` is trusted app code. Supply any native test driver
that writes the graph protocol. Use `--module` for additional TLA+ modules
and `--input` for other files to hash before and after the check. Both
options are repeatable. Require specific outcomes when your design depends on
them. The default comparison requires a reachable state change. Set
`--min-states` for the expected coverage, for example `--min-states 1
--require-outcome refusal` for an account frozen against all updates. Inspect
`report.json` for the normalized graph digest or first divergent operation.

To check the same design through an installed endpoint, follow
[Compare an installed path](../cdk-rsx/docs/consumer.md#compare-an-installed-path).
Use `--target ic` for any build comparison. Add `--build-manifest`
and `--installed-scenario test/graph.mjs` to the comparison and set
`POCKET_IC_BIN`. Build with the model, `--module` and
`--input` files and scenario in its source inventory. The CLI starts a
fresh install, then checks replies and state changes against the graph.
Each required outcome must occur on the installed path too. The state
minimum applies to the model. Only the visited path is checked on Wasm.
Installed discovery is limited to modules in the build inventory.
Require exit zero and the top-level `report.json` with `final = true`,
`status = bounded`, `phase = installed` and `matched` for both
`native.status` and `installed.status`. The raw observation can succeed
even when the comparison fails.

Keep the decision module independent of the TLA+ state variables so it can
be reused by the design and graph checks. Include custom writes, secondary
indexes and unrelated keys in independent readbacks when checking an
entire owner. For [nested private reducers](../../../tests/canisters/nested-owner/README.md),
include a refusal by the last child. Verify that every earlier owner, the
log and the next sequence number stay unchanged. For recorded actions,
decode the original record under the chain's hook and replay the action
against fresh owners. Keep unlogged settings independent. Results cover
the finite projection and chosen native command.
For compiled workflow bindings and installed evidence continue with
`cdk-rsx prove`.

## Check a Takt workflow with TLC

When a [local handler calls a thunk](../cdk-rsx-takt/docs/authoring.md#call-a-thunk-from-a-local-step),
check the workflow path and the business effect separately. For example,
require a reachable review, then submit a duplicate through the installed
app and inspect the saved outcome, private state and block count. A graph
edge alone says nothing about a particular handler's writes.

Use `cdk-rsx prove --target ic` on a completed build to check retry policy, compare
an application invariant with a reachable execution and list the remaining
Rust and peer obligations. The command needs Java on PATH and the
[TLA+ tools 1.7.4 JAR](https://github.com/tlaplus/tlaplus/releases/tag/v1.7.4).
It checks the JAR's SHA-256 against the packaged pin. The pinned digest is
`936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`.

Register the workflow in the canister build script using
[`build_workflows`](../cdk-rsx-takt/docs/authoring.md). Write the two files
below under `proof/` before building. This example checks a remote operation
named `DeliverRemote` after an unknown outcome.

`proof/Delivery.tla`

```tla
----------------------- MODULE Delivery -----------------------
EXTENDS WorkflowData
Selected == task.pointer = "/States/DeliverRemote"
NoSecondAttempt == (Selected /\ safety = "Reconcile") => issuedAt = 0
NeverRefused == ~(Selected /\ ~pending /\ safety = "Reconcile" /\ phase = "Denied")
===============================================================
```

`proof/Delivery.cfg`

```text
SPECIFICATION Spec
CONSTANT Mode = "Safety"
INVARIANTS NoSecondAttempt
```

Set `jar` to the local JAR path. Use the same CLI and compiler for the build
and proof. Keep proof output under the build's generated directory or
outside the source tree. Every run creates a fresh directory.

```sh
cdk-rsx build --name app --locked --out-dir artifacts
cdk-rsx prove --target ic --build-manifest artifacts/app.manifest.json \
  --workflow src/workflows/send/send.takt.json --tlc-jar "$jar" \
  --invariants proof/Delivery.tla --witness NeverRefused \
  --out-dir artifacts/check --bounded --explain
```

The witness is a deliberately false predicate. TLC must reach a state that
violates it. A misspelled pointer that prevents the refusal from ever being
observed cannot pass this check. Repeat `--witness` for independent paths
such as clean completion, refusal and recovery. Each must fail its own
negated predicate after the initial state. With multiple claims, assign
each path to the invariants or temporal properties it exercises, for example
`--witness Paid=NeverPaid --witness Refund=NeverRefund`. Share a path
explicitly with `--witness Paid,Charged=NeverPaid`. Every claim needs at
least one witness. Each operator runs once. Inspect `claims[].witnesses`
and `witnessReached` to see which paths support each result. A witness
records a path through the model. The author still needs to check that its
predicate tests the intended trigger. Omit both property flags to inspect the
generated obligations before writing an invariant. For a lockfile resolved
from a directory source, supply the original SDK crate archives to
`build --compatibility-package-archives DIRECTORY`. The generator and Rust
source map must match the registration from this exact Wasm build.

To check the prior result, repeat the proof command with
`--check artifacts/check/report.json` and a new `--out-dir`. The CLI
recomputes the inputs and reruns the checks. Retain the report together
with its `model/` and `verification/` siblings. Rebuild after changing source,
bindings, features, compiler, SDK or target.

### Compose executions and prove owner invariants

[Compose workflows and shared owners](../cdk-rsx/docs/consumer.md#compose-workflows-and-shared-owners)
with `--compose N`, `--operations` and optional `--interleave`. Repeat
`--module` for app helpers and `--progress` for temporal properties.
The report records limits on visits and attempts. Optionally prune
unsettled siblings with `--compose-window W` or exceptional outcomes
per execution with `--compose-fault-limit F`. Only the latter can exclude
the two faults in a storage block followed by a resolved refusal on a
single lane. Recheck recovery without a fault limit. Check trace
witnesses and fairness separately.

[Use collection laws and induction](../cdk-rsx/docs/consumer.md#use-collection-laws-and-induction)
with `model export` and `model induct`. The latter runs Z3 4.15.4 and Python
without Java. The application supplies the transition relation and
strengthening invariant. Use `--component` for joint owner invariants,
`--case` for a checked split of that relation, `--guarantee` for properties
of each transition and `--path` for a contiguous witness from initialization.
Use `--enabled Legal` to check that `Next` covers every input selected by
an independent `Legal(State, Action)` predicate, including refusals. Add
`--successor Expected` to require a specific reference outcome for each.
The theorem covers arbitrary finite histories of that model. A separate
comparison is needed for compiled behavior.

### Choose the model

The first line of the property file declares the module. The next line
extends one SDK model. Keep the corresponding safety configuration and end
it with `INVARIANTS` and your predicate names. Each name must contain a
lowercase letter. Constraints and alternate specifications are rejected.
For an independent protocol with new actions, start from the exported
`verification/proofs/async-delivery/Order.tla` and run TLC separately.

| Extension | Safety configuration after `SPECIFICATION Spec` | Scope |
| --- | --- | --- |
| `EXTENDS WorkflowData` or `EXTENDS BoundWorkflow` | `CONSTANT Mode = "Safety"` | Unknown outcome or outstanding address at a remote task with the compiled safety mode |
| `EXTENDS WorkflowComposed` | No constants | `--compose N` on a mixed graph with nested forks, child scheduling, events and concurrent executions |
| `EXTENDS WorkflowLifecycle` | No constants | One execution from StartAt through choices, waits, tasks, callbacks and recovery |
| `EXTENDS WorkflowParallel` | No constants | One initial fork with disjoint linear branches, a join in declaration order and a linear continuation |
| `EXTENDS WorkflowOperations` | Use `SPECIFICATION OperationSpec` instead, no constants | Any generated workflow graph with an app-supplied `--operations` module |
| `EXTENDS CallTurns` | `CONSTANT Bug = "None"` | IC commit, trap, cleanup, timer and upgrade turns |
| `EXTENDS AsyncDelivery` | `CONSTANTS Bug = "None" CleanupCanTrap = TRUE` | One frame and business operation |
| `EXTENDS DeliveryCluster` | `CONSTANTS Capacity = 4 Bug = "None"` | Three operations across three canisters |

The first five rows use the selected workflow. The other models check shared
protocols independently. The [consumer guide](../cdk-rsx/docs/consumer.md#check-a-workflow-or-installed-business-rule)
shows a local workflow and a fresh-install check. The lifecycle follows at most
N visits for N states and two attempts per task. Rust predicates and request
transport chosen in an operation can admit more paths than the application
takes. `Committed("State")` marks acceptance of a successful workflow result.
A successful preparation can skip dispatch. Check `effects` for possible
writes from saved requests and verify the actual writes on installed peers.
Async handlers hold one Takt slot across their internal awaits. Their calls
are outside this effect count. Model them with
[application transitions](../cdk-rsx/docs/consumer.md#track-application-state-across-takt-steps).
The fork model assumes accepted dispatch and open retry deadlines. It tracks
each literal retry budget separately. Nested forks, handler branches and
Catch edges are outside its scope. In the sequential model, a timed-out
handler can win while its retry is suspended. Inspect the winning payload
and the remaining physical ticket independently.

Use [`--trace-scenario test/rehearse.mjs`](../cdk-rsx/docs/consumer.md#match-an-installed-execution-to-a-workflow)
with one of the three workflow graphs to check whether a single modeled
path explains an ordered series of observations on fresh PocketIC canisters.
The app supplies `TraceSteps` and `Matches(sample)`. A missing path refutes
that correspondence. The scenario and observation mapping remain trusted.
Use `--replay-scenario` separately to drive an installed manual retry from
a generated counterexample.

The generic policy controls vary modes. The CLI substitutes the constants
emitted by rustc for application checks and witnesses. Review `inputs.participants`
for node, safety, evidence and contract identity. A declaration gives no
guarantee about the peer. Where a deadline is possible, inspect the delivery
and refusal witnesses on either side of expiry and at equality. The value
returned by Rust for a particular request remains an application obligation.

### Read the result

With `--explain`, follow the state pointer and phase. Changes to `effects`,
the live ticket, retained tickets, pending address, join and application
state appear alongside the step. The named TLC log contains the full trace.

- **Bounded** means the finite safety search completed or the exact expected
  mutant or witness trace was found. The logs show the full states.
- **Conditional** means the finite checks passed and external obligations
  remain. The peer must honor its safety mode. For idempotency, show that
  receipt retention covers even the last possible delivery of a retry.
- **Unresolved** covers missing evidence, unsupported expressions, timeouts
  and unreachable witnesses. **Refuted** identifies a failed positive invariant.
- Reserve **proved** for a theorem with all its premises discharged in its
  stated domain. This command makes no unconditional claim about Wasm.

The default exit status is nonzero while any implementation obligation remains.
`--bounded` accepts a complete finite run in CI. It still rejects unexpected
counterexamples, missing cases, unsupported models and stale inputs.
`report.json` identifies the build, workflow, checked cases, assumption owners
and dependent claims. `model/workflow.json` maps JSON pointers to Rust bindings.
`verification/contracts/sdk.json` names the producer and caller checks and their
bounds. A source match alone imports no native guarantee into the application.

Each named invariant has its own TLC run, status and assumption IDs in
`claims`. `modelStatus` records what TLC established. A counterexample to a
required premise leaves a previously bounded claim unresolved and names
the premise in `refutedAssumptions`. A counterexample to the property itself
refutes the claim. The combined command fails in both cases.

### Link the manual retry check to Takt

For the optional `--takt-producer /path/to/checkout` check, use a matching,
clean repository with the pinned Kani installation. The CLI reruns the
source harness and the broken-guard control. It matches the caller's Takt
dependency for the built target and checks the same manual admission table
in TLC for every compiled participant. The bounded native result is under
`sdkContracts`. The unique verifier paths and seals are in
`producer/runs.json`. Check the recorded limits on the key, request,
attempt, deadlines and available slots. `appliedToImplementation` remains
false because the Wasm and actual caller state require separate refinement.

When a replay supplies saved arguments, inspect `replay.nativeRequest`.
The native harness uses exactly eight argument bytes. A shorter or longer
request is outside this fixture. Combining `--takt-producer` and
`--replay-scenario` then leaves the contract unimported and exits nonzero,
even with `--bounded`. A length match alone cannot establish the remaining
caller preconditions. A replay without the producer still reports the
comparison and checks the installed behavior independently.

### Compare an installed execution

Use `--installed-scenario test/owner.json` in place of `--workflow` and
`--tlc-jar` to check a private owner's projected state, exported writers,
conserved totals and optional Rechain history. The `deadline` and
`append-once` profiles provide fixed schedules for timers and ledgers.
These finite samples use the prepared image, generated clients and a fresh
installation on every run. See the [consumer guide](../cdk-rsx/docs/consumer.md#check-a-workflow-or-installed-business-rule).

For an independent invariant, add a self-contained `OwnerLaw.tla` before
building. Pass `--owner-law OwnerLaw.tla --tlc-jar "$jar"` alongside
`--installed-scenario` on both runs. Follow the [counter example](../cdk-rsx/docs/consumer.md#check-an-independent-rule-on-the-installed-counter)
for the module, commands and missing-write control. The driver supplies
string-keyed records, one-based sequences and `Null` for JSON null.
BigInts keep their `$int:` encoding. The kind is `"reply"`, `"trap"` or
`"reject"`. The answer is the actual reply or message.

For a successful duplicate, use `"outcome":"replay"` with the original
actor, method, arguments and reply. The earlier commit must be observed.
A replay cannot change the projection or append another record.

For a manual retry counterexample, keep the workflow options and add
`--replay-scenario test/replay.mjs`. Select a supported refuted application
check with `--replay-case Application` or `--replay-case Application2`. With
one eligible compiled mutant, omitting the selector runs that control.
The scenario is executable application code. Review it and include it,
its package lock and the workflow properties before building. Run
`npm ci --ignore-scripts --prefix test` and set `POCKET_IC_BIN` first.

The adapter receives the normal fresh-test context. Read `schedule.json`
beside `process.env.CDK_RSX_OBSERVATIONS` and write the observed operation
and ordered checkpoints to that environment path. The current projection
covers a mutating, blocked manual decision, with no pending address or
policy deadline, and an optional second delivery. `observed` records the
actual decision, including refusal of a modeled faulty retry. Inspect
`comparison` for correspondence with the counterexample. A blind retry
or second peer effect fails the run. Unmapped traces remain unresolved.
