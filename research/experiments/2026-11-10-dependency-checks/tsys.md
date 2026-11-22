# Dependency-driven checks

Design researched against `4da7591f6e408cf8833b4184f120b53a28a97520` and implemented
in the existing harness. Use [testing](../../../docs/testing.md) for commands and current
scope, and [PR benchmarks](../../../docs/ci-benchmarks.md) for comparison/history rules.

The implementation includes Cargo-backed selection, old/current runner inputs,
frozen plans, common results, four IC comparison adapters, deterministic fuzz
smoke and 72 proof source-admission actions. Source admission is not solver proof.
The optional Kani smoke retains its existing qualification rules; other full
proof campaigns keep their component commands. Thirteen optional benchmark
comparison adapters remain explicitly unsupported/blocked while native checks
cover their registered workspaces. No solver campaign or hosted result is
claimed by this document.

A fresh Cargo seed prepared all 21 registered roots, and a fresh offline
canonical compression build succeeded after fetching both lockfile and rebuilt
standard-library dependencies. Hosted validation is recorded separately from
that local cold-cache control.

## Recommendation

Keep `tools/test.py` as the single executor and `tools/tests.toml` as the single
task registry. Generate Rust dependency edges with Cargo, add other input edges
from existing runners, and store every result in one JSON envelope. GitHub
Actions artifacts provide the shared history.

Normal crate additions should require no dependency-map maintenance. A new
non-Cargo runner still has to declare its inputs: Cargo cannot infer arbitrary
Python reads, procedural-macro inputs or which algorithm a benchmark exercises.
Use conservative crate/task boundaries and broaden selection when information
is missing. This provides useful selection without claiming an exact minimum
or maintenance-free discovery of arbitrary code.

| Keep | Change |
| --- | --- |
| [Executor and registry](../../../tools/test.py) | Replace handwritten Cargo dependency parsing; retain workers, prerequisites, cache leases, timeouts and selective commands. |
| [Benchmark adapters](../../../benches/ci/run.py) | Register them with the same planner and common result envelope. |
| [Verification input inventories](../../../verification/docs/architecture.md) | Expose their existing paths through pure input adapters; keep proof commands, controls, requirements and receipts in their current runners. |
| [Fuzz runner](../../../tests/fuzz/run.py) | Select its existing deterministic smoke action through the graph. |
| [Trusted PR reporter](../../../.github/workflows/benchmark-comment.yml) | Render the common JSON and validate the exact tested revisions. |

The former selector reconstructed dependencies from TOML and retained all
ownerless, host and tooling tasks. Its separate benchmark workflow always ran
four suites twice. The implementation replaces that selection and adds actual
compiler, target, feature and build-profile matching for history reuse.

The [hosted benchmark control](https://github.com/Neutrinomic/cdk-rsx-harness/actions/runs/42861155792)
failed before measurement: the offline seed omitted `rustc-demangle`, needed by
`-Zbuild-std`. Canonical dependency preparation now fetches the full locked
closure and the selected target/build-std closure; the fresh offline control
above verifies that preparation locally.
Cargo supports [fetching standard-library dependencies](https://github.com/rust-lang/rfcs/blob/main/text/3873-build-std-context.md);
a developer's warm cache must not be a hidden prerequisite.

## Command and execution

Behavior after the documented compiler/verifier prerequisites are ready:

```sh
python3 tools/test.py run --changed origin/main
python3 tools/test.py plan --changed origin/main --json
python3 tools/test.py run --all
```

The first command selects affected default checks, runs them, obtains or measures
benchmark baselines, compares results and writes `results.json` and `summary.md`.
`plan` explains selection without compiling or executing checks. Its Cargo and
input-description calls must not stage source, install tools or start services.
`--all` selects all registered bounded actions. Longer proof/fuzz/benchmark
campaigns remain ordinary optional tasks, selected by existing suite membership;
commands and timeouts define their budgets. There is no additional mode system.

The default required set includes native/host/authoring checks, local IC
correctness, deterministic fuzz smoke, designated bounded proof actions and
short benchmark screens. Required selection is independent of which tools
happen to be installed. A selected required action runs or is blocked; missing
prerequisites, incomplete coverage or an unavailable required comparison fail
the aggregate. Optional longer actions remain visibly outside the default claim.
Verification-tool unit tests never count as proof execution.

Record why each task runs, for example:

```text
cdk-rsx/crates/crypto/hash/src/sha256.rs -> reverse Cargo consumers -> benchmark:heavy16
verification/tools/rust_source.py -> proof:minima-bytes
```

Propagate impact through reverse task-prerequisite edges too: changed client or
artifact preparation selects its consumers. Then add prerequisites forward and
schedule each once. Reuse the executor's private workers and existing leases;
share prepared artifacts through prerequisites. Verifier installations remain
separate from the SDK compiler, with their existing serialization requirements.

## Dependency and change selection

Use `cargo metadata --format-version 1 --locked --offline` per registered build
configuration, with its supported feature settings. Read the resolved graph,
including normal, development, build and proc-macro edges and vendored/path
packages outside workspace membership. Keep all platform edges initially: a
conservative graph is simpler than recreating Cargo's host/target feature
resolver. Cargo still controls the actual build. `--no-deps` removes this graph.
The [metadata reference](https://doc.rust-lang.org/cargo/commands/cargo-metadata.html)
specifies the graph and feature options.

Treat package IDs as opaque within each resolution. Merge repository-local nodes
by normalized repository-relative manifest path, retaining task build contexts;
never join packages by name alone. Discover native tasks from the registered
workspaces' Cargo members. A standalone workload root is registered once.
Avoid probing vendor/archive or proof-specific toolchains indiscriminately.
Memoize metadata during the run; commit no generated graph. Use supported build
configurations rather than indiscriminate `--all-features`.

A functional file change selects its package, reverse consumers and attached
tasks. Start with whole-package ownership; native tasks inherit their Cargo
closure automatically. This deliberately overselects for some test-only edits.
Finer pruning can wait until its saved runtime justifies a trustworthy existing
file-role description.

Use both base and current Cargo graphs, task inputs and prerequisites, including
both paths of deletions/renames. Otherwise a removed fixture can disappear from
an inventory before its consumer is selected. Match existing tasks by stable ID;
report removed tasks, and still select their surviving consumers.

PR planning/build/reporting use one explicit pair: the target base and the tested
PR merge commit. Record the PR head separately. Local `--changed origin/main`
uses its merge base with HEAD plus staged, unstaged and untracked changes. Dirty
results stay local and cannot qualify a clean commit.

An unavailable old graph/input inventory or unknown functional owner selects the
complete default required set, with an explanation. An invalid current graph
fails planning. Lockfile/workspace-manifest edits select that workspace and its
consumers. Compiler/build-profile/shared SDK configuration changes select their
Rust/IC consumers; selector/registry changes select the complete default set.

## Inputs outside Cargo

Add only `packages` and `inputs` to the existing task model. `packages` identifies
consuming Cargo roots; metadata supplies their transitive dependencies. `inputs`
adds functional paths/globs: runner code, shared helpers, fixtures, generators
and tool configuration. Existing `dependencies` remains task prerequisites;
existing `paths` remains required filesystem paths.

Own the runner's directory conservatively and declare its few shared inputs.
Do not introduce a cross-language import analyzer. Files consumed beyond those
boundaries need a declared edge. Build scripts have their own
[change declarations](https://doc.rust-lang.org/cargo/reference/build-scripts.html);
Cargo metadata does not enumerate arbitrary file reads.

For proofs, a pure adapter returns paths from the existing component inventory.
For example, use `minima_bytes.inputs()` or `hylix_histories.inputs()`. Do not call
functions merely because they are named `sources()`: some generate Rust or audit
staged code. Commands, tool requirements, controls and exclusive resources stay
in the existing registry/runners. Keep broad inventories until safely narrowed;
add no second source or hash inventory.

For fuzzing, initially select the complete 31-target deterministic smoke action
when its Cargo closure changes. Unrelated crates select none. Preserve authored
seeds, 64 generated cases per target and the binary/Cargo registration check.
Per-target package declarations can wait until smoke execution is expensive;
if needed, add them once to the existing target registry, not another TOML map.

Benchmarks start at suite granularity, using Cargo and host inputs. The fixed
four-case crypto screen does not measure every algorithm: each screen must state
which cases it exercises. An affected required algorithm needs an existing
matching bounded case or an uncovered/blocked result. Adding a new case can
establish a baseline, without claiming a historical regression comparison.
Build a shared benchmark canister once even when several cases are selected.

A registration check rejects missing package/input references, duplicate task IDs,
and discovered executable source areas without a task or explicit exclusion.
It cannot prove every dynamic read was declared. Periodic complete runs remain
a backstop, not a proof of selector completeness.

### Prose changes

Known prose-only Markdown/text edits run only cheap documentation checks.
Unclassified text retains functional ownership or conservative fallback. Ignore
unconsumed historical research and ignored output for execution selection.
Explicit functional inputs override prose filtering: `.hex` seeds, `.txt`
vectors, Markdown proof premises and compiled doctests retain their checks.
Minima's proof inventory, for example, includes scope Markdown. A known doctest
input can select `cargo test --doc` without selecting benchmarks. Never infer
that all text is irrelevant just from its filename extension.

## Results, history and comparisons

Use one versioned `results.json` envelope: source/base identities, task IDs,
selection reasons, status/duration and relative log/detail references. Benchmarks
add case IDs, validated logical work, metrics with units and comparison context.
Proofs, fuzz and native checks keep their specialized receipts as detail; the
common envelope does not redefine their success conditions. Render the developer
summary and PR comment from this JSON.

Comparison context contains actual compiler, target, features, build profile/flags,
measurement runtime and workload options/seed/budget. Match case populations,
completed work and measurement context before cost deltas. Preserve canonical
artifact identities. Host wall time never substitutes for IC instructions or
simulated latency. Existing hashes/pins/receipts are generated evidence; selection
adds no hand-maintained hashes or lockfiles. Keep existing
[Cargo locks](https://doc.rust-lang.org/cargo/guide/cargo-toml-vs-cargo-lock.html).
Scope any generated workload/runner digest to the task, with checkout/target
absolute paths excluded from comparison identities. Benchmark workload/runner
digests must exclude the product dependency code being compared; changed product
source is expected and retains its own provenance.

Save local runs under ignored `tmp/`; publish one compact results artifact per
CI run. The [Actions artifact API](https://docs.github.com/en/rest/actions/artifacts)
is the initial shared history. Keep compact results longer than logs/traces,
within [repository retention limits](https://docs.github.com/en/actions/tutorials/store-and-share-data).

Reuse a successful exact-base result with matching context from a trusted
main-branch producer. Validate its producing run as well as its JSON; PR artifacts
cannot become trusted history. Otherwise measure the exact base and candidate
with one compatible runner/workload. Missing or expired baselines trigger base
execution. Failure to obtain a required baseline/comparison remains blocked.
Do not substitute arbitrary latest-main results and attribute unrelated changes
to the PR. Older-ancestor reuse can wait; exact-base lookup is simpler.

A pure benchmark-definition addition/change may validate a new baseline and
report **no comparable delta**. If existing product/runtime behavior and its
measured workload both change, require a common valid harness or block that
comparison. Never silently rewrite an old fixture or compare unequal work.

## Actions and implementation order

The planner emits tasks for bounded execution jobs; one aggregate publishes the
results and summary. Tests and benchmarks consume this same plan. The required
workflow runs even for prose-only changes and emits a successful no-work result;
[path-filtered required workflows can remain pending](https://docs.github.com/en/pull-requests/how-tos/merge-and-close-pull-requests/troubleshooting-required-status-checks).

Keep read-only PR execution and the default-branch `workflow_run` comment writer.
Update its existing head-only comparison binding to validate the target base,
PR head and tested merge commit separately. Reject stale tuples. The writer
reads bounded JSON as data and never executes PR artifacts with its write token;
see GitHub's [workflow privilege boundary](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_run).
Refresh checks when the base changes; support `merge_group` if a merge queue is
enabled. Main uses the same command and publishes reusable exact-source results.

1. Fix clean-cache dependency preparation and pass all four existing hosted
   benchmark screens. Local warm-cache success is insufficient.
2. Add Cargo-backed `plan` and input attachments; replace current `--changed`
   selection. Test reverse prerequisites, old/new inventories, rename/delete,
   macros, features, vendor/config changes, prose exceptions and fallback.
3. Integrate proof input adapters, default proof actions and aggregate fuzz.
   Test missing-tool blocking and preserve existing proof admission/receipts.
4. Unify results and integrate the four current benchmark adapters first. Test
   exact-base lookup, expiry, context/work mismatches, new baselines and failures.
   Move the remaining maintained benchmark suites to the envelope incrementally;
   record available commands/coverage in the existing registry. An affected
   required suite without an adapter blocks; historical renderers stay excluded.
5. Wire Actions to the plan/results and remove duplicate selection/report
   assembly. Validate real PRs, including prose-only, core changes, base advances
   and a newly added library. Retain periodic full checks.

Keep code concentrated in the existing executor/registry, small internal
impact/results helpers, tests and existing adapters. Add no per-crate test
manifest, dependency snapshot, custom resolver, service, result branch,
qualification ledger or locking layer.

## Research and review

[Cargo's external-tool interface](https://doc.rust-lang.org/cargo/reference/external-tools.html)
already provides the needed graph/build data. [Guppy](https://docs.rs/guppy/latest/guppy/)
adds graph queries on that data; a basic Python traversal fits the current runner
without another implementation language. [Nextest](https://www.nexte.st/)
may later help Rust execution/build reuse, but supplies neither cross-tool input
ownership nor benchmark/proof meaning. Neither is required for this proposal.

Completed three independent two-agent review rounds: correctness, simplification,
and final review. Revisions added old input/prerequisite edges and tested-merge
binding, removed extra mode/description systems, and deferred fine-grained
pruning. Final design reviewers found no blocking issues. Implementation reviews then
checked shared builder impact, cross-benchmark helper inputs, crypto coverage
admission, history identity and malformed-result handling. The executable
registry and the linked guides own the current supported scope.
