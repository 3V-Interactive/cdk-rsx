# Testing

Use the repository runner for a crate, a suite or the checks affected by a
change. It uses Cargo's dependency graph, existing runner input inventories and
one registry. The same frozen plan runs locally and in GitHub Actions.

```sh
# Prepare the pinned compiler and the locked dependency seed once.
bash cdk-rsx/tools/wasm-retain/setup.sh
python3 tools/test.py prepare --cargo-home tmp/dependencies

# Explain the selection, then run checks and benchmark comparisons.
python3 tools/test.py plan --changed origin/main --json --cargo-home tmp/dependencies
python3 tools/test.py run --changed origin/main --jobs 4 --cargo-home tmp/dependencies

# Select a crate, suites or task IDs. Repeat selectors to combine them.
python3 tools/test.py run --task downstream:workflow-ops --cargo-home tmp/dependencies
python3 tools/test.py run --task tla:nested-owner --task downstream:nested-owner --cargo-home tmp/dependencies
python3 tools/test.py run --crate cdk-rsx-ashroot --cargo-home tmp/dependencies
python3 tools/test.py run --suite static --suite tooling --cargo-home tmp/dependencies
python3 tools/test.py run --task 'host:*ashroot-scale*' --cargo-home tmp/dependencies

# Inspect or select every registered action, including optional actions.
python3 tools/test.py list --all --cargo-home tmp/dependencies
python3 tools/test.py run --all --cargo-home tmp/dependencies
```

## Selection and scope

[`tools/tests.toml`](../tools/tests.toml) owns default suites, standalone Cargo
roots, supported feature settings and explicit tasks. Cargo discovers member
packages and normal, development, build and proc-macro dependency edges. Adding
a member to a registered workspace needs no separate CI package list.

`--crate` selects the package's native and registered owner checks. Suite, crate
and task selectors combine by union. Without a selector, the runner uses the
registry's default set, also available as `--suite pr`.

| Suite | What it runs |
| --- | --- |
| `static` | Layout, documentation, research indexes and SDK/runtime boundaries |
| `tooling` | Python checks for builders, reports, environments and orchestration |
| `host` | Node clients, codecs and benchmark oracles; no IC server |
| `native` | SDK members, cross-crate fixture packages and the generated startup admission witness |
| `doctest` | Crate documentation tests when native tests were not already selected |
| `benchmark-native` | Native tests in the registered benchmark workspaces |
| `authoring` | Positive/negative client compilation, source-policy and freshness checks |
| `verification` | Verification-tool unit tests, including clean-source admission controls |
| `proof-audit` | Premise admission for every authored proof area and component source checks where available |
| `integration` | Example lifecycles, original-client Wire reply budgets and RRT correctness on local PocketIC |
| `fuzz` | Campaign runner tests and all registered smoke targets, with named regressions and 64 generated cases each at seed 42 |
| `benchmark` | Affected Heavy16, crypto, compression and collection cost comparisons |
| `proof` | Optional [Kani checks](../verification/README.md#checks-and-history) with positive harnesses and designated negative controls |
| `tla` | Optional [TLA+ checks](../verification/docs/workstreams/async-delivery.md) for Reactor, IC execution, delivery and order induction, the [design kit](../verification/docs/workstreams/app-kit.md), [native reducer comparisons](../verification/docs/workstreams/reducer-graph.md) and generated Rechain starter using pinned TLC |
| `downstream` | Optional [SDK contract checks and installed delivery replay](../verification/docs/downstream-app-proofs.md) using the native compiler, pinned TLC, [Z3 4.15.4](../verification/docs/workstreams/owner-collections.md) and PocketIC |
| `benchmark-full` | 13 optional suites awaiting a common comparison adapter; selecting one reports blocked |
| `qualification` | The [Ashroot migration at scale](../tests/canisters/ashroot-probe/README.md#fresh-generation-v3-evolution-and-sustained-operations) compares a late trap with a successful multi-slice upgrade |

All suites above except `proof`, `tla`, `downstream`, `qualification` and `benchmark-full` belong to the local default set.
`--suite ci` adds `tla` and `downstream` before applying change selection.
The [hosted checks](../.github/workflows/tests.yml) use this selection on
pull requests and run the complete CI selection weekly. They install
[pinned TLC, Z3 and WABT](../tools/ci-proof-tools.sh) for plans that
include solver tasks. Use `python3 tools/test.py plan --suite ci --changed origin/main`
to inspect the selection locally.

The Kani producers require the [separately provisioned compiler and backend](../verification/docs/workstreams/kani-provenance.md).
On a clean provisioned checkout, use `--suite proof --changed origin/main`
for affected producers and their controls, or `--suite ci --suite proof`
for the complete supported selection. A passing hosted workflow leaves
these Kani results open.

`--all` selects the registry, including its explicitly unsupported actions; it
cannot currently produce a green result while `benchmark-full` adapters are
missing. Other formal proof and long fuzz/performance campaigns retain their
component commands. Verification unit tests and source admission never count as
solver proofs. See [verification](../verification/README.md),
[fuzzing](../tests/fuzz/README.md) and [benchmark comparison](ci-benchmarks.md).

`--changed REF` compares the merge base with HEAD, staged/unstaged edits and
untracked files. It uses both revisions' Cargo graphs, task inputs and
prerequisites, retaining deleted and renamed input paths. Package changes select
reverse consumers; changed preparation tasks select their dependents. Whole
package and whole-fuzz selection are deliberately conservative.

Known root/shared prose edits select cheap documentation checks without Cargo
preparation. Other text is not ignored by suffix: declared proof premises,
compiled Markdown, vectors and seeds retain their consumers. Unknown functional
owners or unavailable old inventories select the complete eligible set with a
reason. Invalid current registrations fail planning. Shared compiler/build tools
also broaden selection so their Rust and IC consumers cannot be skipped.

`plan --json` records the full list of changed paths and fallback reasons
once. Each task shows up to 16 matching reasons and counts any others.
This keeps large plans within the runner's file limit. Selection uses
all matches. The plan includes task definitions, source identity and
required tools without compiling or executing checks. It reads Cargo metadata
and pure runner inventories. Execute that exact source-bound plan with
`run --plan tmp/plan.json`; edits after planning require a new plan.

## Prepare the environment

Follow [building](building.md) for the pinned SDK compiler. Rust tasks source
`tools/env.sh` and reject a missing pinned compiler. Verifier installations stay
separate; the harness does not install proof tools implicitly.

`prepare` is the explicit online step. It fetches each registered locked Cargo
closure and the standard-library dependencies required by canonical
`-Zbuild-std` builds. Ordinary Cargo execution is offline. The benchmark adapter
can prepare an exact base's distinct lock closure in its own cache before its
offline build. Do not fetch into a seed or cache owned by another active run.

Host and IC tasks need Node.js 24+ and their declared locked packages. The
complete selection uses:

```sh
npm ci --ignore-scripts --prefix tests/pocketic
npm ci --ignore-scripts --prefix tests/rrt-chat
npm ci --ignore-scripts --prefix benches/rrt
```

Set `POCKET_IC_BIN` to an explicitly qualified executable for local IC tasks.
CI's fixed server and setup are documented in [PR benchmarks](ci-benchmarks.md).
Use that reference for the full integration suite. The timer recovery
fixture uses profiler trace endpoints, and the dispatch regression verifies
the benchmark binary's checksum. The packaged app examples accept a
compatible stock PocketIC.
The runner builds the current Wire client runtime and RRT artifact through
prerequisite tasks in the fresh run directory. RRT correctness receives its
`TAKT_BUILD_DIR` from that prerequisite. It does not depend on an old shared
artifact. These tasks shut down only the local servers they own.

Nine verification-tool admission tests require a committed, clean source tree;
they report blocked while editing. Other verification unit tests remain usable
with local changes. Missing required tools, unsupported actions and failed
prerequisites are blocked, not skipped passes.

## Parallel work and reports

`--jobs` bounds concurrent tasks. Each worker owns a Cargo home, target and
temporary directory. `--build-jobs` bounds compiler jobs per worker and
`--test-threads` bounds Rust test threads. Dependencies run first; independent
work continues after a failure. `--shard INDEX/TOTAL` partitions task ownership
stably, adding each shard's local prerequisites without duplicating owned results.

Outputs use a fresh ignored `tmp/tests/` directory. `--output tmp/tests/my-run`
chooses another fresh directory. For repeated work, `--cache-root tmp/test-cache`
reuses privately leased worker caches while reports remain fresh. The cache must
not overlap the immutable dependency seed or output. Existing leases and content
freshness checks remain in force; do not share targets between active runs.

| File | Contents |
| --- | --- |
| `results.json` | Common `newstack-results-v1` envelope: identities, selected task outcomes, reasons and optional benchmark comparisons |
| `summary.md` | Developer summary rendered from the common result |
| `report.json` | Executor details, commands, scheduler state and settings |
| `logs/` | Per-task stdout/stderr and failure tails, referenced by task results |
| `benchmarks/` | Specialized benchmark reports and temporary measurement output |
| `workers/` | Private build caches, unless an external leased cache was selected |

For AI inspection, start with `status`, `counts` and tasks that did not pass,
then follow each task's log and detail references. `failed`, `blocked`, `timeout`
and `cancelled` fail the command. Advisory benchmark warnings remain visible
without failing correctness. A deliberate empty selection is a successful
no-work result. Aggregation rejects missing, duplicated or mismatched shard tasks.

The source identity includes the actual commit and local edits before and after
execution. Dirty local results can help development, but cannot qualify a clean
commit or enter trusted benchmark history. Source changes during a run invalidate
qualification. A passing task does not certify edits made after it ran.

## Pull requests

[Checks](../.github/workflows/tests.yml) creates one plan, executes four stable
shards and publishes an always-running **Required checks** aggregate. It runs on
PRs, main pushes, merge groups, manual dispatch and a weekly full default run.
A main push refreshes open PR merge checks against their new base. PR runs bind
the target base, PR head and actual tested merge commit separately.
Refresh waits briefly for GitHub's merge ref to reach the pushed main revision
and fails if it stays old. Updating the PR branch allows a fresh native PR run.

Rust, Node and PocketIC setup follow the plan's requirements. Compact result
artifacts are retained 90 days and task logs 7 days. Native setup first checks
the runner's compilers, build tools and OpenSSL metadata; package installation
is needed only when that tool set is incomplete.
The default-branch
[reporter](../.github/workflows/benchmark-comment.yml) validates the current PR
revisions and renders one comment from bounded JSON. It never executes PR code
with its comment-write token. Refreshed runs publish from a separate trusted job
after aggregation; ordinary PR runs use the `workflow_run` reporter.
[PR benchmarks](ci-benchmarks.md) owns the workload,
comparison and history rules; manual **Benchmarks** dispatch uses the same Checks
workflow and result format.

Keep crate-specific obligations beside the crate. The
[SDK test inventory](sdk-testing.md), [crate map](crates.md) and
[verification guide](../verification/README.md) describe further scopes.
Experiment output belongs in ignored `tmp/` or `playground/`; preserve concise
findings under [research](../research/README.md).
