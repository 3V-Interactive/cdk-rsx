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

## Check a Takt workflow with TLC

Use `cdk-rsx prove` on a completed build to check retry policy, compare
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
cdk-rsx prove --build-manifest artifacts/app.manifest.json \
  --workflow src/workflows/send/send.takt.json --tlc-jar "$jar" \
  --invariants proof/Delivery.tla --witness NeverRefused \
  --out-dir artifacts/check --bounded --explain
```

The witness is a deliberately false predicate. TLC must reach a state that
violates it. A misspelled pointer that prevents the refusal from ever being
observed cannot pass this check. Omit both property flags to inspect the
generated obligations before writing an invariant. For a lockfile resolved
from a directory source, supply the original SDK crate archives to
`build --compatibility-package-archives DIRECTORY`. The generator and Rust
source map must match the registration from this exact Wasm build.

To check the prior result, repeat the proof command with
`--check artifacts/check/report.json` and a new `--out-dir`. The CLI
recomputes the inputs and reruns the checks. Retain the report together
with its `model/` and `verification/` siblings. Rebuild after changing source,
bindings, features, compiler, SDK or target.

### Choose the model

The first line of the property file declares the module. The next line
extends one SDK model. Keep the corresponding safety configuration and end
it with `INVARIANTS` and your predicate names. Each name must contain a
lowercase letter. Constraints and alternate specifications are rejected.
For an independent protocol with new actions, start from the exported
`verification/proofs/async-delivery/Order.tla` and run TLC separately.

| Extension | Safety configuration after `SPECIFICATION Spec` | Scope |
| --- | --- | --- |
| `EXTENDS WorkflowData` | `CONSTANT Mode = "Safety"` | One unknown outcome at any selected remote state |
| `EXTENDS CallTurns` | `CONSTANT Bug = "None"` | IC commit, trap, cleanup, timer and upgrade turns |
| `EXTENDS AsyncDelivery` | `CONSTANTS Bug = "None" CleanupCanTrap = TRUE` | One frame and business operation |
| `EXTENDS DeliveryCluster` | `CONSTANTS Capacity = 4 Bug = "None"` | Three operations across three canisters |

Only the first model is generated from the workflow. The others let apps
state properties over shared protocol models. They do not infer a mapping
from an arbitrary Rust handler to an IC action.

### Read the result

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
