# Use CDK RSX from Cargo

Cargo resolves the app's SDK libraries from its manifest. The `cdk-rsx` CLI
ships the Rust starters and uses the guides and skills in the app's resolved
packages. For an existing app, use the CLI version that matches its SDK release.
See [migrating an existing app to 0.1.5](migrating-0.1.5.md) for the
Rechain reducer changes and the upgrade checklist.

## Agent quickstart

Use Rustup, a native build toolchain, and Node.js 24 or newer. For design
checks use Python 3.11 or newer, Java 21 and the
[pinned TLC JAR](#design-before-building). Set `TLC_JAR` to its absolute
path. Settlement and Rechain also use 64-bit Z3 4.15.4 on `PATH` and
[local PocketIC](#try-the-generated-client-locally) for implementation checks.
The install command below targets the published release. During review,
use the staged CLI and matching crate archives. On macOS, install
the [Xcode Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/).
Then give your coding agent this prompt.

```text
Help me build an Internet Computer app with CDK RSX 0.1.5.
Use any app description I've already shared. If I haven't shared one, ask
what I want to build. Help me work out the design. Show me options for
decisions that matter and reuse details I've already given you.

Install the SDK toolchain and use it to build the CLI.

rustup toolchain install nightly-2026-10-15 --profile minimal --component rust-src
cargo +nightly-2026-10-15 install --locked cdk-rsx-cli --version 0.1.5

Choose a name for my app and create it with cdk-rsx new. Pass --agent codex
in Codex or --agent claude in Claude Code. Read the installed skills and the
guide printed by cdk-rsx docs cdk-rsx docs/consumer.md from the app directory.
Use cdk-rsx new --help to find starter examples. Run cdk-rsx docs with a
resolved SDK crate's package name to locate its README. Read that crate's
guides and Rust source in the same downloaded package.

Follow cdk-rsx-app-create. Run cdk-rsx proof doctor --design-only on
the plan. Model the journeys in TLA+, show me examples
and resolve conflicts with me. Ask me to approve the design before writing
feature code. Then implement it, verify the agreed rules with
cdk-rsx-app-test and exercise the generated client in local PocketIC.
Profile the working app with cdk-rsx-profile, optimize measured bottlenecks
and recheck the results. Show me workflow and performance views in chat
where possible. Explain the limits and how to rerun the checks.
```

Once the skills are installed, describe the feature as usual. For example,
“Let a buyer reserve an item and pay a seller on a second canister. Let
the buyer check what happened if the reply gets lost.”

## Turn an idea into an app

Start with the problem people want to solve. A business rule often
becomes clear when two reasonable expectations collide. If a buyer holds
an item for ten minutes, should the next buyer get it when time runs
out? What if payment was submitted before the deadline and its reply is
still missing? Releasing inventory now could leave two buyers with a
claim. Holding it protects the first buyer but can stall the sale.
The agent should explain the options, ask who can resolve uncertainty
and test the chosen policy with you.

With a rough idea, work through one story at a time. With a detailed
specification, the agent should use your answers and ask only about
decisions the spec leaves open. You can describe the product in ordinary
language throughout.

1. **Explore the design.** Use a short design note and editable TLA+
   model in the app. A standalone proof directory can start with
   `cdk-rsx proof init` even before creating a Rust project. Agree on
   roles, visible information, actions, state changes, deadlines,
   refusals, recovery and a realistic growth case. Walk through a
   normal journey, contention and a delayed response.
2. **Check the idea.** Run the [design checks](#check-a-user-safety-property).
   Show examples where people accomplish their goals. Check conflicting
   updates and find states with no way forward. Challenge a rule by
   deliberately breaking it. A possible recovery path leaves open whether
   it will always complete. State who or what must eventually act.
3. **Review and approve.** Ask the agent to explain the first working
   slice, exclusions, tradeoffs, unresolved assumptions, checked bounds
   and test plan. Resolve contradictions or agree to reduce scope. The
   agent asks for your approval before implementing the agreed design.
   A change to the design goes through the affected checks again.
   An explicitly approved design can proceed directly.
4. **Build and verify.** Implement the approved behavior. Relate the
   actual operations to the model, check native behavior and exercise
   generated clients against local installed Wasm. Replay failures and
   recovery. Keep the tests with the app and explain remaining gaps.
5. **Optimize what works.** Use [RSX Profiler](profiling.md) on the
   working slice. Compare a launch load, a burst and a larger population.
   Choose changes from measured bottlenecks. Preserve the same completed
   work and rerun affected proofs and tests after each pass. Report
   latency, throughput, instruction cost and memory separately.

Only the design needs a new implementation decision. Verification,
testing and measured improvements within that decision can continue.
Deploying or upgrading live canisters needs its own authorization.

## Show workflows and profiles in chat

Use the app's files to explain a particular question. For example, from
the Settlement starter, inspect the remote call where a reply can be lost.

```sh
views=$(mktemp -d)
flow=src/workflows/payout/payout.takt.json
cdk-rsx takt view "$flow" --guide workflow-guide.json \
  --focus Credit --output "$views/credit.html"
```

Select **Pay the seller**. The first thing to explain is that the vault
may already have paid even if the reply goes missing. The desk keeps
the money on hold while it checks the receipt. Follow the links to see
what can happen next. The underlying bindings are under **Technical details**.

The Takt and Settlement starters include a guide. For a new graph, have
the AI developing the app create the guide from the actual workflow.

```sh
cdk-rsx takt view "$flow" --write-guide "$views/draft.json"
```

The agent fills every step before presenting it. Read the fields, routes,
retry policy and product rules. Check actual handlers and peer contracts
when they exist. Give each step a short `title` and explain `what` changes
for a person using the app. Use `next` for decisions and `risk` for anything
that can still go wrong. For example, “If delivery times out, the buyer
may already own the NFT. We check ownership before paying or refunding.”
Explain the intended behavior separately from the result of a specific run.
Keep the reviewed guide in the app and pass its path with `--guide`.
After a workflow edit, regenerate the template and review the differences.
Review handler-only changes by hand. The offline CLI checks the displayed
graph and step coverage. It cannot verify the prose or call an AI service.
Without a guide it supplies a generic description of each kind of step.

The graph can be a draft before Rust exists. Label it as proposed.
Run `cdk-rsx takt check "$flow"` with the app's locked generator to
validate it. After running the full settlement proof plan, set `run` to
its fresh output directory to see the matched checkpoints.

```sh
cdk-rsx takt view "$flow" --guide workflow-guide.json \
  --report "$run/workflow/report.json" --tab timeline --output "$views/observed.html"
```

Only the named checkpoints correspond to installed observations. The
intermediate path is one model explanation. The agent should tell you what
was observed, the assumptions behind the mapping and what is still unknown.
For an actual run with visits and attempts, use a saved Takt Inspector
[recording](../../cdk-rsx-cli/README.md#walk-through-takt) and a guide for its graph.
For multiple workflows, pass their files together. Use explicit
[handoffs](../../cdk-rsx-cli/README.md#inspect-local-workflows-and-profiles)
when application bindings connect them. For measured costs see
[Show a capture in chat](profiling.md#show-a-capture-in-chat).

For agents in T3 Code, pass the absolute HTML path to `html_preview`,
inspect it and use `html_render` with that path, a descriptive title and
the preview's `contentHeight`. Show the relevant step or cost alongside
the explanation. These snapshots require no server. When interactive
rendering is unavailable, link the local file and explain the key path or
measurement in text. If T3's preview browser lacks local libraries but
inline rendering is available, check the same file in a local browser at
the chat width and pass the measured height to `html_render`. Never start
a public server to share a view. Review workflow labels, symbols and outcomes before
sharing. Keep private captures, principal IDs and payloads out of chat.

## Check a user safety property

Start with what a user must never lose. In the payment example, can the
buyer spend the same funds again after the seller has been paid? The
seller can commit a credit before the buyer's canister learns the outcome.
Releasing the hold on a missing reply would expose the users to a second
spend. Keep the hold until an exact receipt settles the order. The
`cdk-rsx new payments --example settlement --agent codex` starter shows
how to check this rule (`ExactSettlement`). Follow its README to rerun it.

For your own app, work from its root. Use Python 3.11 or newer and Java
21. Set `TLC_JAR` to the absolute path of the
[pinned tools JAR](#design-before-building). Review the commands
in any existing `proof/verification.toml` before running them. They execute
locally with your permissions.

1. **Write the claim before the feature.** For a new proof run
   `cdk-rsx proof init`. The default IC starter models a shop that
   loses the reply to a pickup request. Try releasing the stock on
   timeout and see who could receive the same item. You can run it
   before creating a Rust project. Use `--target portable` for a small
   vault with no IC dependency. Replace the example property, assumptions,
   TLA+ rules and checks with yours. If you already have model files,
   use `cdk-rsx proof init --manifest-only` and fill in the incomplete
   plan. Reuse an existing manifest when present. Record the participants,
   authority, durable facts, replies and permitted interleavings. The
   example vault uses the [portable target](#choose-a-proof-target).
   Switch to `--target ic` for [IC turns and recovery](#model-ic-execution-and-recovery).
   Keep business rules, peer contracts and adapters in the app.
2. **Challenge the design.** Run `cdk-rsx proof doctor --design-only`
   to check the selected tools without executing application commands.
   Then run `cdk-rsx proof check --design-only`.
   Give each claim its own model check and a reachable witness. Name the
   claim after the TLA+ property or map it with `invariant` on the check.
   Exercise success, refusal and the troublesome schedule, such as a late
   reply after another request.
   Follow each check with a control whose `violation` names the same invariant.
   For example, release the hold after a missed reply. Inspect the trace
   and confirm the intended sequence caused the failure. A syntax error or
   a different invariant failing gives no evidence for that control.
3. **Connect it to code.** Implement the feature. For each claim register
   a check that exercises the implementation. For example, compare the
   [real reducer](#compare-the-reducer-with-the-model) with the model,
   [check Takt operations](#check-a-workflow-or-installed-business-rule),
   or [compare an installed path](#compare-an-installed-path) through
   generated clients. Include the same refusal and recovery in PocketIC.
   Check recipient, amount, operation identity, caller and retained state
   as well as totals. List the sources, model files, scenarios and helpers
   the checks depend on in `inputs`. Keep the manifest and proof sources
   under version control.
4. **Rerun after changes.** Set [`POCKET_IC_BIN`](#try-the-generated-client-locally)
   for installed checks and run `cdk-rsx proof check`. Review the results
   under `target/rsx-proof/`. Rerun after changing code, assumptions, SDK,
   build features, model or adapters. Include proof inputs in the canonical
   build when comparing an artifact. Keep generated reports out of the
   source snapshot.

For a release claim tied to installed behavior, run `cdk-rsx proof doctor`
and `cdk-rsx proof check --qualify`. Each claim needs at least one of
these paths in the same run.

| Report field in `qualifiedEvidence` | What to review |
| --- | --- |
| `workflow-trace` | Ordered installed observations match a path in the checked workflow. If its operator differs from the design, explain the connection in the workflow check's `mapping`. |
| `installed-steps` | The native and installed comparisons project onto the transition relation used by induction. If the design operator is absent from the step guarantees, explain the connection in the `steps` check's `mapping`. Inspect the selected rows, exclusions and projection assumptions. |

A mapping is an app author's explanation. Review the formulas even when
names match. For example, conservation of funds alone permits a payment
to stay pending forever. Use ordinary `proof check` for plans that include
temporal properties. They report `progress = "design-only"`. Record the
fairness assumptions and test recovery separately. Finite installed
observations cannot qualify eventual progress.

Review `model.target`, `loadedModules`, `operator`, `distinctStates`
and `witnesses` on every claim. Choosing `ic` alone cannot make your model
use IC rules. Check which modules it loaded and how each rule is used.
Each linked observation names its build and Wasm digest. One claim can
span different builds. Verify that every digest belongs to the intended
canister and feature set. A `qualified` claim still
depends on the app's model, mappings, adapters and peer assumptions.
Keep custom checks for app-specific behavior. They can succeed in an
ordinary run without qualifying an installed claim.

If a witness stops at the initial state, inspect the TLC log and each
changed variable. Initialize all flags, use comparable value shapes
for empty and populated records, and check that the witness actually
requires a state change. A broken model is never a successful fault test.

Read [the settlement plan](#read-the-settlement-plan) and the top-level
`report.json`. A `design-checked` result covers the model and its deliberate
faults. With `checks-passed`, the full set of registered commands succeeded.
The general implementation claim stays `unresolved`. Explain each result
separately. How many buyers and orders did TLC explore?
Which reply failed in PocketIC? Who authenticates the receipt? Identify
trusted projections, bounds, skipped checks and reasons. A passing plan
alone cannot establish that the whole deployed app implements its model.
`cdk-rsx verify` checks the build artifact separately.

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

The runner's `sender` controls the canister. Give each test role a distinct
principal and check that setup before testing permissions. For example,
the seed `Uint8Array.of(1)` currently reproduces the controller. In a
scenario that imports `Principal` and Node's strict `assert`, use a named
seed and compare the principal texts.

```js
const guest = Principal.selfAuthenticating(new TextEncoder().encode('roads/guest'))
assert.notEqual(guest.toText(), sender.toText())
await callAs(guest, baseline, 'last_notice')
```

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

When callers compete for the last seat or the same balance,
[submit both Wire updates before advancing PocketIC](peer-testing.md#submit-competing-wire-updates).
Check who won using the resulting state and both replies. This also applies
when the entire app fits in one canister.

For two canisters, [install a peer and test a cross-canister call](peer-testing.md).
The example uses a separate Wire client for each image, explicit callers,
an unavailable peer, a successful update and a replay.
For a replay test using the same Wasm twice, [install a clean copy](peer-testing.md#install-a-clean-copy-of-the-same-app)
from the scenario's `baseline` image. Both `call` and `callAs` still
target the original canister.

When changing a unit constructor, change the root's `arguments` type and
the install function's parameter together. For example, Quickstart uses
`#[cdk_rsx::root(state = App, init = install, restore = reopen, arguments = (u64, u32))]`
and `fn install(seed: (u64, u32)) -> Result<()>`. Keep any other root
options your app uses. A tuple occupies one Wire slot. Export
`function args() { return [[1n, 23]] }` in the scenario or call
`constructor.encode([[1n, 23]])` when installing a peer directly. For a
unit constructor the runner supplies `[null]` by default.
[Wire client value shapes](../../cdk-rsx-wire/docs/guide.md#calls-clients-and-artifacts)

For an install or upgrade on ICP, use the [ICP CLI deployment guide](deployment.md).

## Design before building

Start with one invariant and a way to violate it. For example, a payment
peer can charge while the seller is waiting for a reply. What would let the
seller safely release the goods? Try the two-canister design without a
Cargo project. Use Python 3.11 or newer, Java 21 and the
[TLA+ tools 1.7.4 JAR](https://github.com/tlaplus/tlaplus/releases/tag/v1.7.4).
Set `jar` to its absolute path. Choose a new directory for the design and
fresh outputs for each check.

```sh
run=$(mktemp -d)
cdk-rsx model init --target ic design
cdk-rsx model check --target ic --model design/Market.tla --tlc-jar "$jar" \
  --witness NeverSettled --witness NeverRolledBack --out-dir "$run/market"
```

TLC must find a counterexample to each `Never…` predicate. That shows
the intended outcomes are reachable. Change the policy in `Market.tla`
and the private decisions in `MarketReducers.tla`. Try treating a transport
acknowledgement as payment and check which invariant fails. Restore the
rule and retest. Keep domain rules and extensions with the app.

Read `summary.json` for the state counts and witness results. A confirmed
safety violation in an app model exits unsuccessfully and records
`status = "refuted"` with the invariant, initial-state flag, actions and log
under `counterexample`. It skips edge export. If the
search fails before counting states, check the module and line in the
diagnostic and open `Safety.log` in the output directory. A parse error
cannot establish a counterexample. For a failed witness inspect its
own log in that directory.

For your own protocol, write the actors, inputs, state transitions and
invariants in app modules. No SDK registration is required. Start with a
[peer and a missed reply](#model-a-peer-you-depend-on). Reuse its pure
decision rules to [check the provider in Rust](#check-the-ticket-provider).
Test [installed calls](#compare-an-installed-path) separately. A custom
design check supplies no automatic guarantees for a Takt workflow.

### Read the settlement plan

To try a completed plan, set `TLC_JAR` and `POCKET_IC_BIN` to absolute paths.
Use a new directory. Select `--agent claude` in Claude Code.

```sh
cdk-rsx new payments --example settlement --agent codex
cd payments
cdk-rsx proof doctor --design-only
cdk-rsx proof check --design-only
npm ci --ignore-scripts --prefix test
cdk-rsx proof doctor
cdk-rsx proof check --qualify
```

Open `proof/verification.toml`. The `ExactSettlement` claim assumes
100 funded units, one live order at a time and a trusted vault that keeps
the latest receipt. The workflow trace follows a 37-unit order. The
owner checks include a competing withdrawal and a later order. Review
which intermediate steps the projection infers. Here are four checks
from the plan. Keep the claim, inputs
and other checks in the generated file.

```toml
[[check]]
name = "design"
kind = "model"
claims = ["ExactSettlement"]
command = ["{cli}", "model", "check", "--model", "proof/Escrow.tla",
           "--tlc-jar", "{tlc}", "--out-dir", "{out}",
           "--witness", "NeverHeldAfterCredit", "--witness", "NeverPaid",
           "--witness", "NeverRecovered", "--witness", "NeverStale"]

[[check]]
name = "refund"
kind = "control"
claims = ["ExactSettlement"]
violation = "ExactSettlement"
command = ["{cli}", "model", "check", "--model", "proof/Escrow.tla",
           "--config", "proof/Refund.cfg", "--tlc-jar", "{tlc}", "--out-dir", "{out}"]

[[check]]
name = "build"
kind = "build"
claims = ["ExactSettlement"]
command = ["{cli}", "build", "--name", "settlement", "--out-dir", "{out}", "--locked"]

[[check]]
name = "installed"
kind = "installed"
claims = ["ExactSettlement"]
command = ["{cli}", "upgrade", "rehearse",
           "--baseline", "{run}/build/settlement.manifest.json",
           "--candidate", "{run}/build/settlement.manifest.json",
           "--scenario", "test/rehearse.mjs", "--pocket-ic", "{pocketic}",
           "--output", "{out}.json"]
```

Checks run in order. Each `command` is an argument array executed from
the app root. The CLI supplies itself, the TLC JAR and local PocketIC
binary. Each check gets its own fresh `{out}` path. The shared `{run}`
directory lets the installed check use the build from this run. The tested
artifact or final KEEP candidate must match a build in the plan. Here a
same-image KEEP exercises retained state. For a fresh install use
`{cli} test --artifact {run}/build/settlement.manifest.json` with a
suitable scenario, PocketIC and `--output {out}.json`.

The full plan also runs `cdk-rsx proof contracts` with
`--build-manifest`, `--require takt` and `--out-dir` to exercise selected
SDK scenarios against the locked dependency. A `scenarios-checked` result
covers those probes. Review their scope before relying on them. The
separate workflow check addresses one part of the business rule, and the
installed assertions check specific outcomes. Inspect `graph/report.json`,
`induction/result.json` and `steps/result.json` together to see how
selected calls and refusals relate to the mathematical book. For apps
using Store and Collections, `--require owner-index` exercises a nested
Map and Set owner against the same rules used by its Z3 induction.
Supply your own keys, invariants and adapters for your app.
Add your own commands with
`kind = "custom"`. An `app-command-passed` result records that the command
succeeded. Review the assertions and the claim mapping yourself.

## Choose a proof target

Run `cdk-rsx model targets` to see which rules your CLI ships. Use
`cdk-rsx model targets --json` in scripts. A proof target selects
the execution assumptions and model libraries. The build chooses
the Wasm architecture separately. Pass `--target` on each
`model init`, `model check`, `model compare` and `model export` command.
Omitting it selects `ic`, even if you started the design with `portable`.

| Target | When to use it | Starter |
| --- | --- | --- |
| `ic` | Canister calls, callbacks, traps, upgrades or IC services | `Market.tla` |
| `portable` | Business rules, private owner invariants, native reducer comparisons or an app-defined protocol | `Notices.tla` |

Both targets include `Rechain`, `OwnerLaws`, `Recovery`, `ReactorFrame` and
`TaktRemote`. For example, check that notice numbers increase using
the [same JAR](#design-before-building).

```sh
cdk-rsx model init --target portable notices
cdk-rsx model check --target portable --model notices/Notices.tla \
  --tlc-jar "$jar" --witness NeverPublished --out-dir notices-run
```

In `notices-run/NeverPublished.log`, find the state where `last = 3`.
Skipping numbers is legal. The check makes no assumptions about
IC delivery. If you use Rechain's trap rule, show separately that the
host rolls back the participating writes and history together. Supply
your own host or peer rules with `--module`. Use `--target ic` for
`--standard icrc`, comparisons against a build and `cdk-rsx prove`.
Check `target` in model summaries and graph reports. Proof reports
record the selection as `inputs.proofTarget` alongside the build information.

For a custom driver, run `cdk-rsx model export --target portable kit`.
Under `kit/verification/`, check `contracts/selected-target.txt` and look
in `proofs/app-kit/` for owner and recovery rules. An IC export adds
platform libraries in `targets/ic/` and designs in `targets/ic/examples/`.
See `proofs/ic-protocol/` for IC turn boundaries and
`proofs/async-delivery/` for delivery and callback rules.

## Model a peer you depend on

Use the [same tools and variables](#design-before-building).
Write the provider's rules in your app. Keep the provider's private state
separate from what the caller can observe. For example, a ticket service
allows one entry per ticket. The scanner can miss the first reply. A
second scan must keep the original ticket ID.

Create `providers/Tickets.tla` with the following rule.

```tla
---- MODULE Tickets ----
EXTENDS Naturals
Scan(s, id) ==
    IF id \in s.used THEN s
    ELSE [used |-> s.used \cup {id}, entries |-> s.entries + 1]
====
```

Create `scanner/Gate.tla`. A peer can commit before the scanner learns
the result. This example allows a single retry after a missed reply.

```tla
---- MODULE Gate ----
EXTENDS Naturals
T == INSTANCE Tickets
IC == INSTANCE ICRules
VARIABLES peer, attempt, phase, event
vars == <<peer, attempt, phase, event>>
Ticket == 42
Init == /\ peer = [used |-> {}, entries |-> 0]
        /\ attempt = 1 /\ phase = "sent" /\ event = "start"
Handle(ok) ==
    /\ phase = "sent"
    /\ peer' = IC!Commit(peer, T!Scan(peer, Ticket), ok, TRUE)
    /\ event' = IF ok THEN "commit" ELSE "trap"
    /\ phase' = "reply" /\ UNCHANGED attempt
Observe(missed) ==
    /\ phase = "reply"
    /\ event' = IF missed THEN "missed" ELSE "observed"
    /\ IF missed /\ attempt = 1
       THEN /\ attempt' = 2 /\ phase' = "sent"
       ELSE /\ phase' = "stop" /\ UNCHANGED attempt
    /\ UNCHANGED peer
Next == \/ \E ok \in BOOLEAN : Handle(ok)
        \/ \E missed \in BOOLEAN : Observe(missed)
        \/ /\ phase = "stop" /\ UNCHANGED vars
Once == peer.entries <= 1
NeverRetriedAfterEntry == ~(phase = "sent" /\ attempt = 2 /\ peer.entries = 1)
Projection == [ticket |-> Ticket, attempt |-> attempt,
               event |-> IF phase = "stop" THEN "idle" ELSE event',
               entries |-> peer'.entries]
====
```

From the parent of both directories, run the following.

```sh
printf 'INIT Init\nNEXT Next\nINVARIANT Once\n' > scanner/Gate.cfg
cdk-rsx model check --target ic --model scanner/Gate.tla --module providers/Tickets.tla \
  --tlc-jar "$jar" --witness NeverRetriedAfterEntry --out-dir "$run/tickets"
```

Check that `loadedModules` in `summary.json` includes `Tickets` and
`ICRules`. Read `NeverRetriedAfterEntry.log`. Change `Ticket == 42` to
`Ticket == attempt` and rerun in a fresh directory. Require a violation
of `Once` after two entries, then restore the stable ID and rerun.

For `model check` and `model compare`, put shared rules beside the main
module or pass `--module` for each external file. Both commands find
sibling `.tla` modules. You can list the same sibling explicitly once.
Conflicting definitions fail. Import the rules with `INSTANCE` or
`EXTENDS`. Compare `stagedModules` with `loadedModules` in each report.
Check the model summary's `sourceSha256` for the staged bytes.
Require a witness for each important
branch. Keep the model and provider assumptions under version control.

This design assumes the ticket stays recorded and the peer finishes
before a retry. For a real provider, check the exact version, authenticated
caller, request identity, fees, time bounds, refusal order and retention.
Model an earlier call still in flight, a callback that traps or never runs,
and a retry rejected after expiry. Expiry alone cannot settle the earlier
attempt. Use `IC!HandleResponse` for callback and cleanup and `INSTANCE ICCycles`
for attached cycles. In the exported kit, see `targets/ic/examples/CycleCall.tla`
under `verification/`. Compare predicted outcomes with installed canisters.
A bounded design check leaves those implementation obligations open.

### Export model transitions

To drive your own replay tool, repeat the successful check with JDK 21.
Pass `--edges` the name of a TLA+ state or action operator with no arguments.

```sh
cdk-rsx model check --target ic --model scanner/Gate.tla --module providers/Tickets.tla \
  --tlc-jar "$jar" --witness NeverRetriedAfterEntry --edges Projection \
  --out-dir "$run/ticket-edges"
```

`Projection` reads the current ticket and attempt and the next event and
entry count. Store choices such as `missed` in the model if needed for
replay. A projection cannot read a parameter local to an action. Return
booleans, integers, strings, tuples or records of these values. Project
sets and functions into a stable order yourself.

After a successful check, verify `edges.ndjson` against `edges.sha256`
and the counts in `summary.json`. Each line has `from`, `to`, `action`
and `observation`. Expect one initial row with null `from` and
`observation`, then 22 transitions among 14 states. Follow the file's
state IDs to pick paths. Keep parallel edges and self-loops. Replay a
commit, a missed reply and a second commit. The ticket should stay 42
and the entry count should stay 1.

For a Node.js replay, export the kit and save this example as `replay.mjs`
beside `kit/`. Run `node replay.mjs "$run/ticket-edges"`.

```js
import { readEdgeGraph } from './kit/verification/tools/edge-path.mjs';
const graph = await readEdgeGraph(process.argv[2], {
  target: 'ic', module: 'Gate', operator: 'Projection',
});
const seen = (attempt, event) => ({ observation: o }) =>
  o.ticket === 42 && o.attempt === attempt && o.event === event && o.entries === 1;
console.log(graph.match([seen(1, 'commit'), seen(1, 'missed'), seen(2, 'commit')]));
```

Each predicate tests one edge and must return a Boolean synchronously.
The helper checks the export digest and counts. Starting from all initial
states, it keeps every possible next state ID and reports the number
remaining at each step. An empty set fails at that step. Two equal
balance snapshots can have different pending withdrawals. Checking both
snapshots independently could join histories that cannot occur together.

For an installed comparison, build predicates from actual observations.
When several messages run between readings, include each modeled step
and check the visible result on the final edge. Declare which intermediate
choices were unobserved. Verify `graph.summary` against your expected
source, configuration, tools and witnesses. The helper checks whether a
path exists under the supplied predicates. It cannot authenticate the
readings or decide what each application step means.

The export uses a second traversal of the finite relation. Use repeatable
rules and keep the ordinary safety and witness checks. A graph can merge
histories or cycle indefinitely. Choose replay lengths, caller principals,
clocks, codecs and scheduling in the app. Check actual provider state
after replay to establish what happened on that path.

## Model IC services

The `ic` target includes the IC service models. With the
[pinned JAR](#design-before-building) in `jar`, try stopping a canister
that has an HTTPS outcall in flight. Use fresh output directories.

```sh
cdk-rsx model export --target ic kit
examples=kit/verification/targets/ic/examples
cdk-rsx model check --target ic --model "$examples/StopDuringHttp.tla" \
  --tlc-jar "$jar" --witness NeverTrapStop --witness NeverCancelled \
  --out-dir stopping
```

In `stopping/NeverTrapStop.log`, the callback traps. The marker from the
original send survives. With no more callbacks or open call contexts,
the canister stops. In `NeverCancelled.log`, a start request cancels
the pending stop. Copy a design and its matching `.cfg` to your app,
replace its example actions and require your own witnesses.

| Import | Example | What to check in your app |
| --- | --- | --- |
| `C == INSTANCE ICContext` | `ContextDesk.tla` | A reply can reach the parent before another callback writes. A callback trap can leave a sibling able to answer. |
| `M == INSTANCE ICManagement` | `ManagementDesk.tla` | Target routing, authorization, deposits and stop waiters. A timed-out stop may still leave the target stopping. |
| `G == INSTANCE ICHttpGateway` | `GatewayDesk.tla` | Recheck authority in the update. Bind the business key and deadline across fresh ingress IDs. Check certification over the complete response. |
| `H == INSTANCE ICHttpOutcall` | `OutcallDesk.tla` | Replicas may submit the same POST independently. Require a provider receipt for the exact operation, and keep it unresolved on ambiguous failure. |

An inbound gateway calls your canister's `http_request` query. An outbound
HTTPS call targets the management canister's `http_request` at `aaaaa-aa`.
The models separate these directions. The app supplies signature and
certificate checks, provider policy, active subnet settings and fee quotes.
The examples cover selected management methods. They do not prove that a
specific network or provider follows these rules.

Accept attached cycles **before** replying or rejecting. The specification
and tested implementation differ on immediate availability within that
execution. `CycleCall.tla` explores both. A `SYS_UNKNOWN` callback with
zero refund does not rule out a separate, unattributed balance credit.
Reconcile using business evidence for that operation.

## Model IC execution and recovery

A backup on A can still say “pending” after B has paid. Run the
following checks with the export and JAR from [Model IC services](#model-ic-services).

```sh
cdk-rsx model check --target ic --model "$examples/SnapshotDesk.tla" --tlc-jar "$jar" \
  --witness NeverReplay --witness NeverExpired --out-dir restore
cdk-rsx model check --target ic --model "$examples/ClockDesk.tla" --tlc-jar "$jar" \
  --witness NeverLate --out-dir deadline
```

Open `restore/NeverReplay.log`. Restoring A rewinds its payment record.
B sees the same operation twice and applies it once. Keep the original
key, terms and expiry across retries. B checks expiry on every delivery
and keeps receipts until it stops accepting the operation. In
`deadline/NeverLate.log`, A times out before B applies the effect.
A cannot infer nonpayment from its own clock. If B can also be restored,
model how it recovers its receipts or blocks replay.

Choose the modules that can affect your invariants. Each example has
a matching `.cfg` in the same directory. To import a library in your
model, write e.g. `Q == INSTANCE ICQuery` and call `Q!Enter`. Inspect
the exported module for its inputs and assumptions.

| Library | Example | Check |
| --- | --- | --- |
| `ICSystemAPI` | `ApiDesk` | Is this import available at this Wasm width and in this execution context? A listed call can still trap. |
| `ICEnvelope` | `EnvelopeDesk` | Bind delegation, identity and issuer to the intended request. |
| `ICIngress` | `IngressDesk` | Recheck permissions in the update, including when a peer bypasses inspection. |
| `ICCallBuilder` | `BuilderDesk` | A failed second send can leave the first one intact. A trap can discard both. |
| `ICQuery` | `QueryDesk` | Apply `ICCycles` admission at the receiver. A replicated query can accept cycles and discard memory writes. |
| `ICCertification` | `CertifiedDesk` | Bind evidence to a canister, request, path and business period. |
| `ICClock` | `ClockDesk` | Keep transport timeouts and receiver expiry separate. |
| `ICSystemTasks` | `WakeDesk` | Check timer loss, repeated heartbeat and the low-memory threshold. Keep jobs durable. |
| `ICStable` | `StableDesk` | Distinguish a failed grow from a trapping access. |
| `ICInstall` | `UpgradeDesk` | Check busy upgrades, hook traps and callbacks entering replacement code. |
| `ICChunks` | `ChunkDesk` | Recheck availability, ordering and content after listing chunks. |
| `ICSnapshot` | `SnapshotDesk` | A restore can leave the peer and callback registrations ahead of the restored image. |
| `ICImageTransfer` | `ImageDesk` | Check imported memory and metadata. A valid module can load with missing receipt bytes. |
| `ICObservations` | `FleetDesk` | Recheck capacity and permissions on the worker. A fleet report can be stale. |
| `ICProvision` | `ProvisionDesk` | A creation callback can trap after the child exists. |
| `ICResources` | `ResourceDesk` | Funding can reach an empty canister. A callback can grow past the heap limit for the next update. |
| `ICVisibility` | `VisibilityDesk` | Logs can survive traps and become readable under a new policy. |
| `ICFlexibleHttp` | `FlexibleDesk` | An empty success or two identical samples need independent settlement evidence. |
| `ICRandom` | `DrawDesk` | Bind each reply to the draw and its frozen roster. |
| `ICChainKey` | `KeyDesk` | Bind the key, request and current grant before releasing a result. |

Run `python3 -B kit/verification/tools/ic_services.py --jar "$jar" --design ApiDesk --output inventory`
for the System API table check and the management method inventory.
Inspect `managementInventory` in `inventory/summary.json` for partial
projections and exclusions. Five deprecated Bitcoin shortcuts and two
local funding calls are outside the portable profile. Use app modules
for a specific external peer. The examples take verified cryptographic
facts and resource inputs from the app. Where a public rule and a
tested implementation differ, exercise both profiles. Require witnesses
and test the chosen behavior on your target.

## Choose a token standard

The host CLI includes optional TLA+ libraries. Select a family on each
`model check`, `model compare` or `model export` command with
`--standard`. Run `cdk-rsx model targets` to see which families a target
supports. ICRC requires `ic`. Each family has its own directory under
`verification/standards/`. These files stay out of the default kit and
add no canister dependency.

Try a payment retry with the [same tools](#design-before-building).
Use fresh directories for the export and result.

```sh
cdk-rsx model export --target ic kit --standard icrc
cdk-rsx model check --target ic --standard icrc \
  --model kit/verification/standards/icrc/examples/Checkout.tla \
  --tlc-jar "$jar" --witness NeverRecovered --witness NeverExpiredRetry \
  --witness NeverLate --out-dir checkout
```

Open `checkout/NeverLate.log` to see the original transfer succeed after
the caller has already sent a retry. The ledger recognizes the duplicate.
In `checkout/NeverExpiredRetry.log`, the retry is too old. The caller
keeps the hold because the original transfer may have succeeded.

| Import in your design | Scope | Example to edit |
| --- | --- | --- |
| `L == INSTANCE ICRCLedger` | ICRC-1 transfers, ICRC-2 approval and delegated spending | `LedgerDesk.tla` for revocation races or `Checkout.tla` for retries across IC callbacks |
| `H == INSTANCE ICRCHistory` | ICRC-3 archive routing, verified tips and chain continuity | `HistoryReader.tla` |

Copy the chosen example and its matching `.cfg` into your app. You can
also start with your own design and use the imports directly, without
exporting anything. Check `standards` and `loadedModules` in both results.
Inspect `sourceSha256` in the `model check` summary and `files` in the
`model compare` report. Selecting a family makes its modules available. Only
the imports and reachable actions in your model exercise them.

List every participating account in the initial balances, including
zero-balance recipients and spenders. The examples assume ordinary
accounts, burned fees and a specific deduplication policy. History
verification relies on external certificate checks and a supplied hash.
Check these assumptions against your ledger. For a different policy,
copy the relevant libraries into the app, omit `--standard icrc` and
use [your own modules](#model-a-peer-you-depend-on). Retain separate
invariants and at least one failing control for each business rule.

## Route an action through private owners

An application function called a **thunk** can read selectors from several
modules, make policy decisions, dispatch actions and construct a reply.
An endpoint authenticates the caller. A resumed workflow uses the identity
bound at admission. Pass trusted inputs such as the chosen price or
observed version in the action and have the relevant owner validate them.

Each private **reducer** reads only its own data and the action. Its
`decide` function can perform a native range search and return a few
changed rows or a typed refusal. Its `apply` function installs the change.
Keep globals, clocks, calls to sibling services and side effects on drop
out of both functions. Rust can reject a capturing closure but cannot
enforce all these conventions.

In the Rechain starter, open `src/notices/mod.rs`. Inside `publish`, the
service binds these functions to the same memory and action.

```rust,ignore
let reducer = recorded::<RoadClosures, _>(pure(self.memory, decide, apply));
history.dispatch::<RoadClosures, _>(notice, &reducer, 0, |_, _| Ok(()))
```

`cdk_rsx_store::reducer::pure` binds a private owner.
`cdk_rsx_rechain::reducer::recorded` binds it to a chain. Dispatch
checks admission before applying the prepared change. The plan lasts for
this synchronous call. With recording enabled, history carries the
accepted action's representation and block metadata. The default record
hook encodes the action. This starter's `src/history.rs` wraps its encoded
notice in a `ClosureEnvelope` of kind 1.

For several owners, build a tree such as `(serial, (totals, directory))`
inside the service. Each owner appears once, with the same action and
refusal type. Store prepares left to right before any owner writes.

- **Local change.** A service can use `self.memory.transition(&action, decide, apply)`
  for one owner or `cdk_rsx_store::reducer::dispatch(&action, &tree)` for a
  group. A local preference may persist across upgrades without entering
  history. Keep it independent of replay decisions.
- **Recorded change.** Wrap the whole tree once with `recorded` and keep
  the raw tree private. Expose a service method such as `publish`. Two
  dispatches can have different admission outcomes. Use one dispatch
  when the serial, count and index must change together.
- **Specialized child.** An Ashroot service can own its database behind
  a private Store key and child slot. Its `Prepare` can use `check_inserts`
  to detect a duplicate road or unknown zone. The check reserves nothing.
  Use the checked insert during `Commit` and propagate write errors so the
  dispatcher traps. Swallowing an error can leave earlier writes in place.

When a recorded action locks funds, budget for the recorded release too.
For example, a small order book with 16 local records and no archive can
reserve one cancellation per open ask. Before accepting a placement, check
that the records already used, the new placement and every open ask after
placement fit together. Enforce that reserve on other writers too. Budget
bytes separately for the largest releases. Test that the last placement
is refused when necessary and all existing orders can still be cancelled.

### Call the thunk from Takt

For a permit workflow, a `Local` handler can call a thunk to issue the
approved permit through Rechain. Declare `"Capabilities": ["Read", "Dispatch"]`
for a step that selects and dispatches. Bind the handler to the services
in the current write scope.
Reuse that scope within the call. A second root entry can conflict with
the active frame. Return the admitted result via `Known::Ok` or map a
business refusal to `Known::Err`. Propagate infrastructure failures to a
trap. A workflow can retain a refusal while the business owners stay
unchanged.

Bound both result variants before dispatch. Takt checks a `Local` result
after the handler returns. A `StorageLimit` block can coexist with a
committed action. For example, if the permit was issued, recover its ID
and holder from the receipt for this operation. Reject a different ID
even if the supplied value fits. Drive the same execution and verify
that the next step used the original permit exactly once. Keep the task
blocked if the receipt cannot establish the outcome.

For a child scheduled before the block, check whether its notice arrived
early. See **Recover a Local result** in
`cdk-rsx docs cdk-rsx-takt docs/authoring.md`. On an older installation
check **Inspect an older storage limit block** in
`cdk-rsx docs cdk-rsx-takt docs/evolution.md` before resolving the task.

Put waits, remote requests and recovery in the graph. Retain owned progress,
operation identity and exact retry bytes. Release all views, guards and
prepared plans before suspension. On resumption, recheck mutable facts.
A trap in the later turn cannot undo a prior turn or a peer's effect.
See **Call a thunk from a local step** in
`cdk-rsx docs cdk-rsx-takt docs/authoring.md` for handler bindings.

## Compare the reducer with the model

Store services can use the native comparison without adding Rechain.
Run `cdk-rsx model export --target ic kit` in a fresh directory.
Open `kit/verification/proofs/reducer-graph/`. Start with `Bank.tla` and
`bank.rs` for a standalone comparison. These also ship with `portable`.
For a private test module in a canister, adapt `NoticeRules.tla` and
`notices.rs`. Include `reducer_graph.rs` in the native test.
Keep your domain rules in the app.

- Use `GraphInitial`, `GraphActions` and `GraphStep` for the starting
  state, finite inputs and independent transition rule. Express the
  property with `GraphInvariant`. Keep the graph deterministic.
- Match the action, observable state and result in `GraphLabel`,
  `GraphProject` and `GraphResult` to the integer vectors supplied to
  Rust's `explore`. Include every distinction that changes future
  behavior. For example, two loans can reserve the same amount but have
  different IDs. Include the active ID and challenge it with an old expiry.
- Give `explore` a fresh owner and call the actual business code for each
  step. Pass the adapter and the sources it exercises as `--input` files.
  Keep the model and expected outcomes fixed when testing a broken write.
  For cached native dependencies put Cargo's `--offline` after the
  separator, as in `-- cargo test --offline --locked …`. The CLI's own
  `--offline` applies to build verification in an installed comparison.

For nested services, combine typed observations with the `Owners` trait
in `reducer_graph.rs`. Use `scalar(value)` for a single integer or
`owner(snapshot, encode)` for a custom representation. Each subtree can
check its own data before an enclosing check relates the snapshots.

```rust
use graph::{Owners, scalar};

// free, held and total are i32 amounts in this small model.
let balances = (scalar(free), scalar(held))
    .check(|&(free, held)| assert!(free >= 0 && held >= 0));
let state = (balances, scalar(total))
    .check(|&((free, held), total)| assert_eq!(free.checked_add(held), Some(total)))
    .project();
```

Use a checked conversion or a custom encoding for values outside the
signed 32-bit coordinate range. The graph adapter reads each snapshot
once and preserves the order of its coordinates. It runs in the test
process. Production reducers still see only their own memory.

In the exported kit, `proofs/app-kit/OwnerLaws.tla` under `verification/`
checks each child and the joint predicate, unrelated memory and the
recorded or local action. Specify the required owners independently of
the implementation. See `proofs/nested-owner/Nested.tla` for an example.
For peer recovery, see `targets/ic/examples/RecoveryDesk.tla` in the IC
export. A stale lookup that found no receipt cannot justify a refund.
The example uses a durable peer decision to exclude a later issue.
Check its progress assumptions separately from safety.

### Check the ticket provider

Reuse [the ticket rule](#model-a-peer-you-depend-on) in
`providers/TicketRules.tla`. Here a completed scan returns 1 for a
first visit or 0 for a repeat. Track which tickets were used. A count
of one alone cannot predict whether scanning 42 will admit someone.

```tla
---- MODULE TicketRules ----
EXTENDS Naturals, FiniteSets
T == INSTANCE Tickets
GraphInitial == [used |-> {}, entries |-> 0]
GraphActions == {42, 43}
GraphStep(s, id) == [kind |-> "commit", state |-> T!Scan(s, id),
                     first |-> id \notin s.used]
GraphInvariant(s) == s.entries = Cardinality(s.used)
Bit(b) == IF b THEN 1 ELSE 0
GraphLabel(id) == <<id>>
GraphProject(s) == <<s.entries, Bit(42 \in s.used), Bit(43 \in s.used)>>
GraphResult(r) == <<Bit(r.first)>>
====
```

Put the exported `kit/` beside `providers/`. Save this standalone
implementation as `tickets.rs` in their parent directory. Replace the
set and its operations with your own provider and selectors when
testing the app.

```rust
use std::collections::BTreeSet;
#[allow(dead_code)]
mod graph { include!("kit/verification/proofs/reducer-graph/reducer_graph.rs"); }

fn main() {
    graph::explore(
        BTreeSet::<i32>::new, &[42, 43], |&id| vec![id],
        |s| vec![s.len().try_into().unwrap(),
                 s.contains(&42).into(), s.contains(&43).into()],
        |s, &id| (graph::Outcome::Commit, vec![i32::from(s.insert(id))]),
    );
}
```

```sh
run=$(mktemp -d)
rustc --edition=2024 tickets.rs -o "$run/scan"
cdk-rsx model compare --target portable --model providers/TicketRules.tla \
  --module providers/Tickets.tla --tlc-jar "$jar" --min-states 4 \
  --input kit/verification/proofs/reducer-graph/reducer_graph.rs \
  --input tickets.rs --input "$run/scan" --out-dir "$run/graph" -- "$run/scan"
```

Require a zero exit and check `$run/graph/report.json` for `final = true`,
`status = bounded`, `phase = native` and `native.status = matched`. Expect
eight transitions over four states. Invert the reply with
`i32::from(!s.insert(id))`, recompile and rerun in a fresh directory.
Require a reply mismatch even though the successor is correct. Restore
and repeat. This checks the provider's synchronous rule. The scanner's
missed reply remains a separate design check.

### Run the Rechain example

The generated `--example rechain` project includes the design and a
native comparison. From its directory with dependencies resolved and
`jar` set as above, run these against the unchanged starter.

```sh
run=$(mktemp -d)
cdk-rsx model check --target portable --model proof/Notices.tla --witness NeverPublished \
  --tlc-jar "$jar" --out-dir "$run/design"
cdk-rsx model compare --target portable --model proof/NoticeRules.tla --tlc-jar "$jar" \
  --input src/notices/mod.rs --input src/root/mod.rs --input src/history.rs \
  --input proof/notices.rs --input proof/reducer_graph.rs --input Cargo.lock \
  --min-states 7 --require-outcome refusal --out-dir "$run/comparison" -- \
  cargo test --locked --lib notice_correspondence -- --ignored
```

The native test in `proof/notices.rs` runs inside the root module. It
creates a fresh Store, binds the services and calls the same recorded
`publish` operation as the endpoint. It reads back both the last notice
number and the next history index.

Expect 7 states and 168 transitions. Replace `<=` with `<` in the serial
check. Repeating number 1 now appends a second record even though the last
number stays 1. Inspect the prefix, reply and both state coordinates in
`report.json`, restore the guard and rerun into a fresh directory.
For your app, extend the projection with affected rows, indexes and
unaffected neighbors. Check authorization and the recorded bytes separately.
The comparison covers only the supplied finite inputs, observations and
trusted native command. Check the installed endpoints separately.

### Try alternate histories

`explore` reconstructs one shortest history per observed state. If both
the model and the native test omit the same fact, the graphs can agree
even when another history would give a different reply. In the Rechain
starter, run the independent challenge in `proof/notices.rs`.

```sh
cargo test --locked --lib challenge_alternate_prefixes -- --ignored --nocapture
```

The full observation passes 39 probes, with 21 comparisons. Then the
test deliberately hides the history length. Publishing 2 first or
publishing 1 then 2 leaves the same last number. Publishing 3 next returns
index 1 in the first case and 2 in the second. The test requires this
conflict.

Adapt `graph::check_prefixes(fresh, &actions, label, project, step,
max_depth, max_probes)` to your own test. It replays every prefix through
the selected depth, including refusals, and tries every next action.
For three actions and depth two, allow 3 + 9 + 27 probes. Check that
there were repeated observations to compare. Try varying a caller,
receipt, pending attempt or index entry while keeping the total fixed.
If the outcome, reply or successor differs, retain both histories,
repair the projection and carry the distinguishing action into the
installed test. Passing covers only these histories and next actions.

### Compare an installed path

The Rechain starter includes `test/graph.mjs`. Use Node.js 24 or newer,
a local PocketIC binary, the pinned JAR and the same CLI for building and
comparing. Keep generated results outside the app source directory.

List the model and sibling modules, external providers, configurations,
native adapter and inputs, scenario, imported helpers and lockfiles.
Use repeated `--source-file` for files outside the normal build snapshot.
Check each path in the manifest's `sources`. Installed comparisons
discover siblings only in that inventory. An identical copy at a new
path needs a new build.

```sh
run=$(mktemp -d)
export POCKET_IC_BIN=/absolute/path/to/pocket-ic
npm ci --ignore-scripts --prefix test
cdk-rsx build --name roads --locked --out-dir "$run/image" \
  --source-file proof/Notices.tla --source-file proof/Notices.cfg \
  --source-file proof/NoticeRules.tla --source-file proof/notices.rs \
  --source-file proof/reducer_graph.rs --source-file test/graph.mjs \
  --source-file test/package-lock.json
cdk-rsx model compare --target ic --model proof/NoticeRules.tla --tlc-jar "$jar" \
  --input proof/notices.rs --input proof/reducer_graph.rs \
  --build-manifest "$run/image/roads.manifest.json" --installed-scenario test/graph.mjs \
  --min-states 7 --require-outcome commit --require-outcome refusal \
  --out-dir "$run/installed" -- cargo test --locked --lib notice_correspondence -- --ignored &&
python3 - "$run/installed/report.json" <<'PY'
import json, sys
with open(sys.argv[1]) as f:
    report = json.load(f)
if not (report["final"] is True and report["status"] == "bounded"
        and report["phase"] == "installed" and report["target"] == "ic"
        and report["native"]["status"] == report["installed"]["status"] == "matched"):
    sys.exit("Incomplete installed comparison")
PY
```

Require both a zero exit and the **top-level `report.json`** checks
above. `installed-test.json` can say `PASS` when the observations
disagree with the model. Ignore intermediate `pending.json` for the
verdict. On failure check `phase`. For `refuted`, replay the
`counterexample`. For `unresolved` or a missing report, investigate
the error before drawing conclusions.

Expect six steps from a fresh install, three commits and three typed
refusals. The final publish exercises the longer history above and
returns index 2. Compare `installed.steps` and
`installed.distinctTransitions` with the 168 native transitions.
`--min-states` applies to the model. Each required outcome must also
occur on the installed path.

### Reuse matched transitions

For your own checker, read `matchedEdges` in the top-level `report.json`
after a successful `model compare`. Require `final = true`, `status = bounded`,
the intended target, phase, modules and source hashes, and
`native.status = matched`. For installed observations also require
`phase = installed`, `installed.status = matched` and the expected Wasm
and receipt hashes.

Schema 1 gives the initial vector and a `native` file descriptor, plus
`installed` when requested. Resolve each `file` relative to the final
report. Verify `sha256` over the file bytes and `rows` against the record
count. Each line is a JSON object with `before`, `action`, `kind`, `reply`
and `after`. The native file has one row per state and action pair.
The installed file keeps actual path order, including repeated attempts.

For example, project the balances and outstanding holds in each row into
your own SMT model. Require the projected action and both endpoint states
to satisfy its transition rule. For one installed operation covering several
messages, join those steps in order. Check that the successor of each step
is the next step's input. Try a wrong beneficiary that leaves totals intact.
Report which fields and branches your adapter actually checked.

To check compatibility with a [proved transition relation](#use-collection-laws-and-induction),
pass the app's Python adapter as an `--input` to `model compare`, then use
`cdk-rsx model steps --comparison graph/report.json --induction proof-run/result.json --adapter project.py --out-dir step-run`.
Match the target and standards used in the comparison. The adapter supplies
`project(row)` and an `ABSTRACTIONS` list of what it omits. Inspect
`projection.ndjson`. Require relevant committed cases with `--require-case`
and check exclusions, unchanged actions and replies. A match covers the
selected observations and depends on this projection.

### Map a scenario to public operations

For a failing control in a disposable copy, change only `test/graph.mjs`
to report `Number(result.ok) + 1` for a commit. Rebuild and compare in
fresh directories. Require an installed refutation on the first commit
with a matching native graph. Check the expected and observed replies,
`graphSha256`, `files` and installation identity in the final report.
Restore the adapter, rebuild and rerun.

In your own scenario, have `seed` await `observeGraph({actions, project,
step})`. Pass a nonempty array of action vectors. In `project()`, use
generated queries to read the initial state and each subsequent state.
In `step(action)`, make one generated update through `call` or `callAs`
and return `{kind, reply}`. Use signed 32-bit integer vectors for actions,
states and replies. Only a reply may be empty. Map decoded outcomes to
`commit`, `refusal` or `busy`. For `trap`, check the expected trap in the
scenario and return its modeled response. The runner requires an explicit
canister trap from PocketIC. A timeout alone gives no such evidence.

The scenario's mapping, native driver and choice of observable state are
trusted. Model setup calls from fresh installation. If one public update
completes several internal steps, compare the public result and check
intermediate states separately. Use dedicated scenarios for concurrent
updates, peer effects, callbacks, replay and populated upgrades.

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

Set `jar` as in [Design before building](#design-before-building).
The CLI verifies the pinned SHA-256. Use fresh output directories and
the same CLI for both commands.

```sh
run=$(mktemp -d)
cdk-rsx build --name app --locked --out-dir "$run/image"
cdk-rsx prove --target ic --build-manifest "$run/image/app.manifest.json" \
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
a delayed retry arrives. For a finite deduplication window, bind an
immutable expiry to the request. Check that the peer rejects an expired
first effect even after eviction. A timeout or later refusal leaves any
earlier uncertain effect to be reconciled.

For an ordered stream per sender, one option is to keep the highest
accepted nonce as well as a bounded set of receipts. Reject expired
requests at `now >= expires`. Then check live receipts **before** the
nonce floor so a duplicate can recover its original result even after a
later transfer. Reject changed fields under a live key. Without a receipt,
reject any nonce at or below the floor, even with a later expiry. Advance
the floor with the successful effect. Refuse admission if every slot is
live. This policy also rejects previously unseen lower nonces. Use it
only where that ordering is acceptable.

### Compose workflows and shared owners

Use `prove --compose N` to explore N admitted instances of the same
registered graph. Start with one execution. Then add a second and let
both spend from the **same** balance or touch the same order. Keep the
business key separate from the workflow execution ID. A retry or a second
submission can refer to the same payment.

Use `EXTENDS WorkflowComposed` with `SPECIFICATION Spec` for control
properties. For stateful decisions use `EXTENDS WorkflowOperations`,
`SPECIFICATION OperationSpec` and an application-owned `--operations`
module. The IC and shared kit libraries are in scope. Import helpers with
`LOCAL T == INSTANCE OwnerTurns` and pass additional app files with
`--module proof/Rules.tla`. Include every file in the build using `--source-file`.
If Cargo resolves the SDK from a local directory source, pass
`--compatibility-package-archives DIRECTORY` to `build` with the original
SDK archives so the CLI can verify the exact generator. Inspect
`model/WorkflowComposed.tla` in the output for the exact generated actions,
observations and assumptions.

For example, export the IC kit and copy
`verification/proofs/owner-turns/VaultOps.tla` into `proof/`. It models a
local task named `Open` that reserves a credit, reads the tentative state
and dispatches a notice. A refusal on the second dispatch can leave the
hold committed. A trap rolls the whole message back. Model the app's own
dispatch and reply policy here.

```tla
---- MODULE Holds ----
EXTENDS WorkflowOperations
V == INSTANCE VaultOps
Conservation == V!Safe(owner)
NeverBoth == ~(owner.memory.held = {1, 2})
NeverPartial == ~(owner.memory.held = {1} /\ owner.memory.notices = {})
StartOne == execution = 0 /\ OperationNext
FairStep == WF_<<vars, owner>>(StartOne) => <>(execution # 0)
====
```

Write `SPECIFICATION OperationSpec` and `INVARIANT Conservation` on
separate lines of `proof/Holds.cfg`. Build the canister after adding the
files. For a workflow whose only writer is this `Open` task, run

```sh
cdk-rsx prove --build-manifest "$run/image/app.manifest.json" \
  --workflow src/workflows/local/local.takt.json --tlc-jar "$jar" \
  --compose 2 --operations proof/VaultOps.tla \
  --invariants proof/Holds.tla --witness Conservation,FairStep=NeverBoth \
  --witness Conservation=NeverPartial \
  --progress FairStep --out-dir "$run/holds" --bounded
```

When the configuration and `--progress` flags name more than one claim,
prefix each witness with the names of the claims it exercises. In this
example both claims use the path to two holds. The partial hold exercises
only `Conservation`. A single claim can use plain `--witness NeverBoth`.
Inspect each claim's `witnessReached` alongside its `modelStatus`.
An unreachable witness leaves its claims unresolved and fails the run.

`FairStep` says only that some initial step eventually runs under weak
fairness. Remove the premise to see a stuttering counterexample. Check real
progress separately, including what happens if no one reconciles or a
peer never responds. Give each temporal claim its own `--progress` and
require a reachable witness for its triggering state. Review the loop in
the TLC log and `cycleStart` in the report. Check fairness assumptions
against the deployment. For a lane that can fairly be expected to
advance while continuously enabled, use `FairLane(e,i)` as a premise.
It checks the scheduler projection without evaluating the entire owner
transition to decide whether the lane can advance. Deal with independent
actions, branch scheduling and outstanding tickets separately.

`Initial(view)` returns a nonempty set of possible initial owner states.
`Advance(owner, before, after)` returns a nonempty set for every reachable
workflow step. The two views describe successive scheduler steps, which
can belong to **different** executions. Use `after.execution`, `after.slot`,
`after.visit` and `after.attempt` to find the pending work. Use
`after.detail` for the winning attempt where applicable. A task result
can be accepted without a peer write. An operation can write before a
business refusal or a Takt storage limit. A Local `Resolve` consumes
the supplied value along the saved continuation. Do not count it as
a second invocation. A `ResolvedRefuse` can trigger a retry after the
first write committed. Require the final business write in a witness,
check its uniqueness, and verify any operator evidence independently.
Older engines may lack the saved continuation. Inspect the installed
version before resolving work.

For independent actions between workflow steps, add `--interleave` and
define `Interleave(owner, view)` in the operation module. Return the set
of possible next owners, or `{}` when none are enabled. This can represent
a second protocol, child publication, revocation, maintenance or another
canister. These steps leave the generated control state unchanged and
cannot satisfy a workflow trace checkpoint by themselves. Model message
boundaries explicitly. Never split one atomic IC turn just to add more
schedules.

The generated graph covers branches, nested joins, scheduling and event
delivery. A notification alone says nothing about the child’s business
effect. Supply the publisher rule, topic, payload and evidence. The graph
bounds visits per execution by the state count and attempts per visit by
two. Examine `AtLimit(e)` and `inputs.composition`. Optional
`--compose-window W` restricts runnable siblings at each fork. Separately,
`--compose-fault-limit F` caps exceptional outcomes per execution. A
limit of one excludes a storage failure followed by a resolved refusal.
Omit the fault limit when checking recovery. Both flags together
reproduce the old pruning behavior. Installed observations check a path.
Test the actual Rust reducers, handlers and remote peers independently.

If a safety check grows too large, keep the CLI report and try a separate
TLC run on a copy of the generated model. Define a `SafetyView` in your
app module and add `VIEW SafetyView` to the copied configuration. TLC
explores one representative per view. Show that states sharing a view
agree on the invariants and have equivalent future behavior for those
checks. For example, retain outstanding tickets if they affect admission.
Record the omitted fields and rationale, compare with the full graph on
smaller bounds and test a deliberate fault. Keep the full graph for
trace matching, witnesses and progress. Report the reduced run separately.

### Use collection laws and induction

`cdk-rsx model export --target portable kit` exposes editable examples under
`kit/verification/proofs/`. Use the same libraries from your own design or
workflow operation module. Keep custom key types and business rules in
the app.

| Question | Library and example |
| --- | --- |
| Can a page skip a matching order at a tie? | `OwnerOrdered`, `owner-ordered/BookPages.tla` |
| Do a row edit and a deletion preserve indexes and references? | `OwnerIndexes`, `owner-indexes/Directory.tla` |
| Can capacity eviction or expiry admit a duplicate effect? | `OwnerSequences`, `owner-sequences/ReceiptQueue.tla` |
| Does the thunk read only its declared selectors and roll back all writes on a trap? | `OwnerTurns`, IC export `owner-turns/Settlement.tla` with `VaultOps.tla` |

For safety over arbitrary finite histories, define `State`, `Action`,
`Initial(s)`, `Next(s,a,t)`, `Invariant(s)` and `Safety(s)` in SMT-LIB.
See `kit/verification/docs/workstreams/induction.md` for the required signatures
and solver controls. Use Python 3.11 or newer and Z3 4.15.4 on PATH. This example starts from
an arbitrary positive deposit, then permits repeated commands.

```sh
p=kit/verification/proofs
cdk-rsx model induct --target portable --module "$p/induction/Escrow.smt2" \
  --model "$p/induction/Settlement.smt2" --cover Reserve --cover Refuse \
  --cover invariant:Complete --cover invariant:Uncertain --out-dir "$run/escrow"
cdk-rsx model induct --target portable --module "$p/owner-collections/OwnerCollections.smt2" \
  --model "$p/induction/IndexedOwner.smt2" --cover StoredZero \
  --cover invariant:Clear --out-dir "$run/index"
cdk-rsx model induct --target portable --module "$p/owner-collections/OwnerCollections.smt2" \
  --module "$p/owner-collections/Ledger.smt2" --model "$p/owner-collections/HistoryLedger.smt2" \
  --enabled Enabled --successor Expected --guarantee MatchesTransfer --out-dir "$run/transfers"
cdk-rsx model induct --target portable --model "$p/induction/Custody.smt2" \
  --component Books --component Backing \
  --case LocalStep --case PeerStep --case ReplyStep \
  --guarantee AuthorizedPay --guarantee ExactReceipt \
  --path Reserve,Commit,Lost,Interleave,LateReceipt,Reserve,StaleReceipt \
  --out-dir "$run/custody"
```

The runner checks that initial states and an initial step exist, every
initial state satisfies the invariant, every modeled step preserves it
and the invariant implies safety. A plain cover needs an initial step.
An `invariant:` cover may start from an unreachable state. A failed
induction step can reveal a weak invariant. Inspect the pre-state, action
and post-state before declaring an app bug. These results concern the
declared transition relation. Tie it to Rust using native comparisons and
installed scenarios, including overflow, caller authorization and traps.
For other proof strategies, keep the exported definitions and run your
own tools against them.

An invariant can still hold when `Next` omits a valid amount or a refusal.
Write `Enabled(state, action)` independently from `Next` to describe the
input domain. Use `--enabled Enabled` to require a successor for every
such input in an invariant state. For a deterministic reference, also
give `--successor Expected` to require that particular result. Keep
`--guarantee` checks on **every** permitted outcome, especially if
several outcomes are legal.

For several owners, use one joint state and include both local and
external turns in `Next`. Each `--component` adds a state predicate to
prove at initialization and after every transition. Split a large proof
with `--case`. The runner checks that the cases cover every modeled step
from the joint invariant. It checks every component against every case.
Use `--guarantee` to check a transition property such as who actually
received the money. Totals can balance even when a payment goes to the
wrong user.

The custody example uses `--path` to require one continuous execution
through a lost reply, another user's transfer, recovery and an old receipt
arriving during a new withdrawal. The example assumes a private peer
with a fixed fee and a retained receipt. Replace that contract with the
actual peer's rules. Check fees, expiry, identity and recovery in installed
tests. See **Compose owners and peer effects** in the exported induction
guide for the exact obligations.

For a successful path, use the JSON file at `witness.values` in the
result directory. Check `valuesSha256` and the input identities first.
Action `i` connects states `i` and `i+1`. The app chooses how to map
solver terms to real requests. Atoms are strings so large quantities
stay exact. See **Replay a solver witness** in the exported guide.

After changing a Rust branch, check whether its transition still fits
`Next`. For example, a whole-lot sale can collect more than the debt
and credit the excess to the borrower. A sale model capped at the debt
would miss that branch even if all its cases passed. Include a witness
for the new branch and compare the affected balances with real code.

### Track application state across Takt steps

For a sequential workflow you can carry a finite application record
through the generated lifecycle. Suppose `Poll` is an
[async handler](../../cdk-rsx-takt/docs/authoring.md#run-an-async-remote-handler)
and a subsequent `Settle` checks whether authorization changed.
Keep this small policy in `proof/Authority.tla`.

```tla
-------------------------- MODULE Authority --------------------------
Initial(first) == {[changed |-> FALSE, paid |-> FALSE, refused |-> FALSE]}
Advance(a, b, c) ==
    CASE b.name = "Poll" /\ ~b.interleaved /\ c.interleaved ->
             {a, [a EXCEPT !.changed = TRUE]}
      [] b.name = "Settle" /\ b.phase = "Ready"
         /\ c.phase = "Received" /\ c.result = "Ok" ->
             {[a EXCEPT !.paid = ~a.changed, !.refused = a.changed]}
      [] OTHER -> {a}
=====================================================================
```

This example treats an intervening update as either harmless or a
revocation, including revoke followed by regrant. A successful `Settle`
may carry a business refusal. Write `proof/Approval.tla` as follows.

```tla
-------------------------- MODULE Approval --------------------------
EXTENDS WorkflowOperations
Fresh == owner.paid => ~owner.changed /\ Committed("Poll")
NeverPaid == ~(owner.paid /\ Committed("Settle"))
NeverRefused == ~(owner.changed /\ owner.refused /\ Committed("Settle"))
====================================================================
```

In `proof/Approval.cfg` select the composed specification.

```text
SPECIFICATION OperationSpec
INVARIANT Fresh
```

```sh
run=$(mktemp -d)
cdk-rsx build --name app --locked --out-dir "$run/image" \
  --source-file proof/Authority.tla --source-file proof/Approval.tla \
  --source-file proof/Approval.cfg
cdk-rsx prove --build-manifest "$run/image/app.manifest.json" \
  --workflow src/workflows/draw/draw.takt.json --tlc-jar "$jar" \
  --operations proof/Authority.tla --invariants proof/Approval.tla \
  --witness NeverPaid --witness NeverRefused \
  --out-dir "$run/proof" --explain --bounded
```

`Initial` and `Advance` return nonempty finite sets. Each nonstuttering
step supplies a before and after record. Use `{a}` for no change. An
empty set fails the check so it cannot hide a bad branch. Distinguish
logical steps from IC commits. Stage tentative changes until a poll
suspends or returns and discard them on a trap. The app supplies that
mapping. Keep amounts, version checks, receipts or in-flight votes in the
record when the property needs them.

Inspect `Operations.log` and each `Application*.log` for matching searches.
Both `Coverage.log` and `Coverage2.log` must show the expected paths.
Change `!.paid = ~a.changed` to `!.paid = TRUE`, rebuild and check that
`Fresh` fails. Compare the original decision against the installed owner
with a revocation during suspension. The model alone leaves that Rust
correspondence open.

For a workflow starting with a fork, use `EXTENDS WorkflowParallel` with
`SPECIFICATION Spec` to check control flow. Each disjoint branch runs a
sequence of Local or saved Remote tasks and a Succeed. The continuation
runs a straight sequence ending at Succeed. Each retry rule has a separate
literal budget. Check ordering with predicates such as
`Committed("Award") => Committed("ValidateA") /\ Committed("ValidateB")`.

To carry application state through this fork, use the same `--operations`
interface and `OperationSpec` as above. In the parallel observation, `c.node`
identifies the step just taken. Test `c.node \in c.committed /\ c.node \notin b.committed`
for a newly accepted task. Use `c.names[i]` and `c.progress[i]` for the
current task and status of slot `i` in `c.branches` or `c.continuation`.
A slot in `"Retrying"` combines scheduling and reissue. Model both a
missing effect and a lost confirmation when both are possible. Check
actual prices, winner selection and peer effects separately.

### Match an installed execution to a workflow

Separate witnesses can describe mutually exclusive paths. Use
`--trace-scenario` to require one path through the generated graph that
visits the installed checkpoints in order. The CLI runs all safety checks
and required witnesses first. It then runs the named local scenario on a
fresh PocketIC installation using the same build. Use the
[local client setup](#try-the-generated-client-locally) and verify each peer's module hash.

Suppose a ReadOnly `Poll` handler at node 1 times out and automatically
retries once. Each attempt obtains different votes. While the second
attempt is suspended the first can still succeed. Use an attempt tag in
the accepted votes to identify the winner. The current attempt stays at
2 during this race whichever reply wins.

In `test/rehearse.mjs`, collect values from actual queries. Include the
queried execution ID on every row. Here `overlap` and `paid` are snapshots
from the scenario, and `paid.winner` comes from the accepted votes.
Use a fresh file after the scenario's own assertions pass.

```js
import {writeFile} from "node:fs/promises"

// Inside the scenario
const checkpoints = [overlap, paid].map(s => ({
  step: s.step, execution: String(s.id), physical: s.physical,
  ...(s.step === "Paid" ? {winner: s.winner} : {attempt: s.attempt})
}))
await writeFile(process.env.CDK_RSX_OBSERVATIONS, JSON.stringify({
  workflow: "treasury.credit.v1", version: 1, execution: String(id), checkpoints
}), {flag: "wx"})
```

Include at least two checkpoints with distinct names and at least one
observation each. Use booleans, integers from 0 to 2147483647 or printable
ASCII strings. Use decimal strings for execution IDs and large balances.
Write the mapping in `proof/Race.tla`. Match the generated graph's
zero-based node IDs and your own terminal states.

```tla
---------------------------- MODULE Race ----------------------------
EXTENDS WorkflowLifecycle
AfterPoll == Committed("Settle") => Committed("Poll")
Posted == phase = "Succeeded" /\ Committed("Settle")
NeverPaid == ~(Posted /\ HandlerWon(1,1) /\ HandlerLoserHeld(1))
TraceSteps == <<"Overlap","Paid">>
Matches(o) ==
    /\ o.physical = PhysicalSlots
    /\ IF o.step = "Overlap"
       THEN task.name = "Poll" /\ phase = "Suspended" /\ attempt = o.attempt /\ attempt = 2
       ELSE Posted /\ HandlerWon(1,o.winner) /\ HandlerLoserHeld(1)
=====================================================================
```

Select `SPECIFICATION Spec` and `INVARIANT AfterPoll` in `proof/Race.cfg`.
For a parallel or composed graph, use the corresponding extension and
configuration. A composed property can compare observations directly to
`owner`.

```sh
run=$(mktemp -d)
cdk-rsx build --name app --locked --out-dir "$run/image" \
  --source-file proof/Race.tla --source-file proof/Race.cfg \
  --source-file test/rehearse.mjs --source-file test/package-lock.json
cdk-rsx prove --build-manifest "$run/image/app.manifest.json" \
  --workflow src/workflows/draw/draw.takt.json --tlc-jar "$jar" \
  --invariants proof/Race.tla --witness NeverPaid \
  --trace-scenario test/rehearse.mjs --bounded --explain --out-dir "$run/proof"
```

Read `workflowTrace.matches` in `report.json` for the matched model steps
and workflow pointers. Each checkpoint consumes a distinct state change
after admission. Unobserved steps can occur between checkpoints. One
PocketIC tick can contain several model steps. `matched` means such a
path exists. A completed search with no path gives `refuted`. Check the
model bounds and the observation mapping before diagnosing a runtime
problem. Missing data, mapping errors and timeouts leave the check
unresolved. Use `--check` with a fresh output directory to rerun the
scenario and compare evidence.

The app owns both the measurements and `Matches`. Require the actual
winning payload, physical counts and peer effects relevant to your
claim. Add a drained checkpoint and deliberately change its mapping to
require the opposite winner. Both winners can be reachable separately,
but that combined path must fail. A matching path leaves unobserved
effects, other executions and general Wasm correspondence open.

### Check an installed business rule

To check a fresh installation separately from any Takt graph, use `--installed-scenario`.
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

Include a commit, a business refusal and at least two actors. Name every
update exported by the prepared Wasm. Exercise at least one commit per
method or give an explicit exclusion reason. Use `--explain`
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

After adding `test/owner.json` to the quickstart and installing the test
dependencies, build with that file in the source snapshot.

```sh
run=$(mktemp -d)
cdk-rsx build --name app --locked --out-dir "$run/image"
cdk-rsx prove --build-manifest "$run/image/app.manifest.json" \
  --installed-scenario test/owner.json --bounded --explain --out-dir "$run/owner"
```

The CLI exports the reusable map and set model in
`verification/proofs/owner-collections/OwnerCollections.smt2` under the
proof output. Recheck its laws separately with Z3 4.15.4 and
`python3 -B verification/tools/owner_collections.py model --output /tmp/owner-laws`
from that output directory. Choose a fresh output path.
The same directory includes `Ordered.smt2`. It checks range selection,
first-key removal and price then arrival ordering for two unsigned 32-bit
fields packed in a 64-bit key. Supply a separate invariant for allocating
unique arrival numbers and check the actual encoding used by your book.
Your queries and expected transitions are still application obligations.
Only the supplied schedule and observed projection are checked. Hidden
writers, peers, callbacks and upgrades need separate evidence.

### Check an independent rule on the installed counter

A wrong expected patch can agree with a wrong write. For the quickstart
schedule above, check the installed observations against a second rule.
Save this self-contained module as `OwnerLaw.tla` next to `Cargo.toml`.
It assumes small increments and a total that fits. The generated client
test also exercises the counter's overflow refusal.

```tla
---------------------------- MODULE OwnerLaw ----------------------------
EXTENDS Naturals, Sequences
CONSTANT Null

Initial(rows) == rows = [total |-> 7]

Step(before, role, method, args, kind, answer, after) ==
    /\ method = "increment"
    /\ IF role # "controller"
       THEN kind = "reject" /\ answer = "controller required" /\ after = before
       ELSE /\ kind = "reply"
            /\ IF args[1] = 0
               THEN answer = FALSE /\ after = before
               ELSE answer = TRUE /\ after = [total |-> before.total + args[1]]
========================================================================
```

Keep `test/owner.json` and the law in the app before building. Set `jar`
as in [Design before building](#design-before-building). From the app
directory, run the schedule and law together on one prepared image.

```sh
run=$(mktemp -d)
cdk-rsx build --name app --locked --out-dir "$run/image"
cdk-rsx prove --build-manifest "$run/image/app.manifest.json" \
  --installed-scenario test/owner.json --owner-law OwnerLaw.tla \
  --tlc-jar "$jar" --bounded --explain --out-dir "$run/law"
```

TLC checks the initial query and three calls. `Step` receives the observed
values and the actor's role. It has no access to the expected patches.
A contradiction refutes the law. For every scheduled commit the runner
also substitutes the old state for the new state. A law that still accepts
that lost write is unresolved. Try replacing the final `ELSE` expression
with `answer = TRUE`, rebuild, and inspect `OwnerTrace.log` and `report.json`
for the failed control. Restore the rule and rerun with fresh outputs.
The check covers this schedule and the chosen queries. Other schedules
need their own tests or a [design model](#design-before-building).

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

The core set includes `cdk-rsx-profile`. The profiler executable is a
[separate installation](profiling.md#get-the-profiler).

Updating the CLI alone leaves the app's SDK dependencies unchanged.
Run `sync` again after changing the lockfile or enabled features. It selects
the app lifecycle skills and the matching Ashroot, Rechain, and Takt skills
when the selected canister uses those crates. Choose the canister with
`--package` in a workspace and pass the same features as its build. Sync tracks
the source version and file hashes of each managed skill. Review any
skills it keeps because they have local edits or are unmanaged. A skill
left on disk can belong to a dependency the app no longer uses.

| Skill | When to use it |
| --- | --- |
| `cdk-rsx-app-create` | Work through a brief, model the app, agree on the design, implement and check the first journey. |
| `cdk-rsx-app-build` | Build prepared Wasm and generate matching Wire clients. |
| `cdk-rsx-app-test` | Check an app's proof plan, compare TLA+ rules with native code and test the prepared Wasm in PocketIC. |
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
| Declare roots, private memory, nested reducers and scoped services | `cdk-rsx-store` | `docs/authoring.md` |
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
| `cdk-rsx new payments --example settlement` | A payment hold, a peer credit and an exact receipt checked against a user safety property |
| `cdk-rsx new ashroot-demo --example ashroot` | Mixed-engine tables, Reindex, Recode, and rollback on a rejected migration |
| `cdk-rsx new permit-demo --example takt` | Generated workflow, bounded admission, and retained workflow decisions |
| `cdk-rsx new notices-demo --example rechain` | Shared Reactor startup, retained public history, and generated-client reads |

For larger examples, see the [SDK's integration fixtures](../../../../tests/README.md).

| Fixture | What it exercises |
| --- | --- |
| [Quickstart](../../../../tests/canisters/quickstart/README.md) | A non-unit Wire constructor, scoped Nyxus access, and original-client Wire evolution |
| [Hylix Quickstart](../../../../tests/canisters/hylix-quickstart/README.md) | One stable-memory provider, a private Hylix owner, and KEEP |
| [Chat](../../../../tests/canisters/rrt-chat/README.md) | Takt operations dispatching through Rechain, a shared Reactor scheduler and queued-reply KEEP |
| [Nested owners](../../../../tests/canisters/nested-owner/README.md) | One Store tree with an Ashroot child, local and recorded actions, and replay checks |
| [Ashroot](../../../../tests/canisters/ashroot-probe/README.md) | Mixed-engine tables, KEEP, Reindex, and Recode |
| [Reactor peer](../../../../tests/canisters/rrt-callback-probe/README.md) | Standalone Reactor delivery and drained KEEP |
| [Pending Takt](../../../../tests/canisters/rrt-pending-local-probe/README.md) | KEEP with pending workflow work |
| [Rechain archive reader](../../../../tests/canisters/rechain-archive-reader-probe/README.md) | Certified history, a retained archive checkpoint, and mixed-history reads by an old client |
| [SDK KEEP qualification](../../../../tests/canisters/engine-composition-probe/README.md) | Package-scoped qualification with native, actual IC, and rollback controls |
