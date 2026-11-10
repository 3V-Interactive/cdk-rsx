# Testing

Use the repository runner to select a crate, a suite or individual checks. It
uses the pinned SDK compiler, keeps concurrent Cargo workers in private caches
and targets, and writes a JSON report plus logs for every task.

```sh
# Inspect the default gate or the complete registry without building anything.
python3 tools/test.py list
python3 tools/test.py list --all --json

# Test one crate, including its registered authoring and host checks.
python3 tools/test.py run --crate cdk-rsx-ashroot --jobs 4

# Select suites or task IDs/globs. Repeat selectors to combine them.
python3 tools/test.py run --suite static --suite tooling --suite host --jobs 4
python3 tools/test.py run --task 'host:*ashroot-scale*' --jobs 2

# Test affected crates and their transitive reverse dependents.
python3 tools/test.py run --changed origin/main --jobs 4

# Run every registered suite, after preparing its explicit prerequisites.
python3 tools/test.py run --all --jobs 4
```

The default gate is `static`, `tooling`, `host`, `native` and `authoring`, also available as
`--suite pr`. `--crate` selects that package's native tests and registered checks
whose source belongs to the crate. Suite, crate and task selectors combine by
union. `--changed REF` narrows package changes to their owners and transitive
reverse dependencies while retaining selected checks that span crates, plus static/tooling/host checks.
Changes outside a package, including shared manifests, lockfiles, CI and docs,
conservatively retain the complete selection. Untracked source changes count.
Deleted and renamed paths are interpreted through the current workspace; an
unrecognized path retains the complete gate.

| Suite | What it runs |
| --- | --- |
| `static` | Layout, documentation links, research indexes and SDK/runtime boundaries |
| `tooling` | Python tests for builders, reports, environments and test orchestration |
| `host` | Node host clients, codec checks and benchmark oracles; no IC server |
| `native` | Each declared SDK package and standalone fixture package |
| `benchmark-native` | Registered RRT, Ashroot, crypto and compression benchmark workspaces |
| `authoring` | Independent positive/negative client compilation, source-policy and content-freshness checks |
| `verification` | Verification runner unit tests; no claim that product proofs were rerun |
| `integration` | Fresh Quickstart/Shop/Async Probe lifecycle and separately selected RRT correctness artifacts on local PocketIC |
| `fuzz` | Deterministic native smoke over the registered fuzz targets |

[`tools/tests.toml`](../tools/tests.toml) defines the registry. `--all` means all
registered tests, including the opt-in suites above. It does not launch formal
proof campaigns, external deployments or benchmark performance measurements.
Those retain their explicit qualification commands. Tests embedded in Rust
crates and their integration-test directories run through that crate's native
task; benchmark and host test discovery excludes vendor snapshots and controls.

Nine verification admission tests exercise the real clean-source receipt boundary.
They require a committed, clean checkout and report `blocked` before execution
when source is dirty. Other verification unit tests can run during editing.

## Prepare the environment

Install the SDK's pinned compiler once per checkout, following
[building](building.md). The runner sources `tools/env.sh` for each run and
rejects a missing pinned compiler instead of using a system compiler.

```sh
bash cdk-rsx/tools/wasm-retain/setup.sh
source tools/env.sh
```

Cargo execution is locked and offline. Prepare a dependency cache before the
run; fetching is an explicit online setup step. The runner copies the registry
and Git cache into each worker's own Cargo home using filesystem reflinks where
available. It does not write the seed cache.

```sh
# This shell owns this seed while fetching. Do not fetch into another run's cache.
export CARGO_HOME="$PWD/tmp/dependencies"
export CARGO_TARGET_DIR="$PWD/tmp/dependency-setup-target"
source tools/env.sh
cargo fetch --locked --manifest-path cdk-rsx/Cargo.toml
cargo fetch --locked --manifest-path tests/Cargo.toml
python3 tools/test.py run --suite native --cargo-home "$CARGO_HOME" --jobs 4
```

Fetch the corresponding benchmark workspace lockfiles before selecting
`benchmark-native`. Authoring clients resolve against the same offline cache;
their intended negative diagnostic must match, rather than treating an unrelated
compiler failure as success.

Host tests need Node.js 24+. Each task declares the npm sets it uses; Wire-only
codec checks and runtime preparation need no unrelated package installation.
Preparing the complete host suite uses these three committed dependency sets:

```sh
npm ci --ignore-scripts --prefix tests/pocketic
npm ci --ignore-scripts --prefix tests/rrt-chat
npm ci --ignore-scripts --prefix benches/rrt
python3 tools/test.py run --suite host --cargo-home "$CARGO_HOME"
```

The host prerequisite builds the current `cdk-rsx-wasm` tool and materializes its
exact Wire runtime under the fresh run output. Dependent tasks receive that
module through `CDK_RSX_WIRE_RUNTIME`; they do not depend on a previously generated
shared client. Runtime generation is recorded as its own prerequisite task.
A failed or unavailable prerequisite blocks its dependents with a reason.
Individual test-framework skips, such as scale codecs requiring a selected
scale artifact, remain visible in that task's log.

For `integration`, set `POCKET_IC_BIN` to an explicitly qualified executable.
The examples task builds fresh canonical wasm64 artifacts and tests public
operations, awaited calls, rollback and populated KEEP. RRT correctness also
requires `TAKT_BUILD_DIR` pointing to a current canonical build directory with
`manifest.json`; its manifest and block verifier are validated by the existing
RRT harness. See the [RRT benchmark](../benches/rrt/README.md) and
[standalone fixtures](../tests/README.md) for variant-specific qualification.
These tasks run local servers only and shut down the instances they own.

The unified fuzz task builds and runs the smoke binary directly in its private
worker target. Fetch `tests/fuzz/Cargo.toml` into the dependency seed before selecting
`--suite fuzz`. Failing inputs use the run-owned `fuzz-artifacts/` directory.
The standalone [fuzz runner](../tests/fuzz/README.md) retains its separate caches and
lease for replay and coverage-guided campaigns.

## Concurrency and results

`--jobs` bounds concurrent tasks. Each Cargo worker owns a distinct home, target
and temporary directory. `--build-jobs` controls compiler parallelism per worker;
`--test-threads` controls Rust test threads within each process. For example,
`--jobs 4 --build-jobs 2 --test-threads 2` permits four tasks, each with up to two
compiler jobs or two Rust test threads. Dependencies run first. One failing task
does not stop independent work.

Outputs default to a fresh ignored directory under `tmp/tests/`. Use
`--output tmp/tests/my-run` to choose a fresh directory; existing output is
refused. Do not share a run directory or worker cache between active processes.

For repeated selective work, reuse an explicitly leased cache while keeping
reports fresh:

```sh
python3 tools/test.py run --crate cdk-rsx-wire --cache-root tmp/test-cache \
  --cargo-home tmp/dependencies --output tmp/tests/wire-first
python3 tools/test.py run --crate cdk-rsx-wire --cache-root tmp/test-cache \
  --cargo-home tmp/dependencies --output tmp/tests/wire-second
```

`--cache-root` must be below the repository-root ignored `tmp/` directory and
must not overlap the dependency seed or report output. A new cache receives a
persistent identity. An unknown nonempty directory is refused. An exclusive,
nonblocking process lease covers the entire run; another active owner is
reported as blocked. The lease releases on normal completion and interruption.
Worker homes and targets stay warm, with checksum/content freshness mandatory.
The seed is merged once into each worker's private home per run. Run-specific
temporary directories remain separate and are removed after the workers finish;
a directory still used by a live process is retained. The report records cache
identity, seed, actual worker paths and lease release.

| File | Contents |
| --- | --- |
| `report.json` | Stable `newstack-tests-v1` schema, commit/dirty source identity, selection/settings and per-task results |
| `logs/<task-hash>.log` | Exact argument arrays and combined stdout/stderr; referenced by each result |
| `summary.md` | Readable task totals and failures, also used by GitHub's job summary |
| `workers/` | Private build caches/targets, located under the report output or optional leased cache root |

The top-level `source` and `sourceAfter` identify the tree before and after the
run. `sourceUnchanged` compares those snapshots; `false` is explicit when source
changes during a run, and `null` means the snapshot could not be obtained. Task
results retain their observed outcomes, while the report warns that a changed
tree has not been qualified as a whole. A passing task does not certify edits
made after it ran.

Pending and running records already contain planned commands and deterministic
log paths. Submission records its start time and creates the live log, so an AI
can inspect active work before it finishes.

Each result records its task ID, suite/owner, rendered commands, exit code,
duration and log path. Failed tasks include the final diagnostic bytes.
Prerequisite failures and missing tools are `blocked`; time limits are
`timeout`; interruption is `cancelled`. These outcomes make the run fail and
never count as passes. Reports are replaced atomically after each completion
and on interruption. `--timeout SECONDS` overrides a task's registered limit.
The runner terminates only process groups it launched. Test-specific generated
fixtures live under a unique `tests/tmp/test-runner/` directory.

For machines and AI, read the top-level status and counts first, then inspect
tasks whose status is not `passed`. Each record contains its own failure reason,
log path and tail. An empty selection is reported as `no-tests` and exits nonzero, except an explicitly
empty stable shard may exit successfully while retaining that status. A successful
native gate establishes native behavior;
installation, cross-image migration and performance remain separate scopes.

## Pull requests

The [test workflow](../.github/workflows/tests.yml) runs on pull requests, pushes
to `main` and manual dispatch. It installs the pinned local SDK toolchain,
prepares committed dependencies, and runs static/tooling/host checks plus four
stable native/authoring shards. `--shard INDEX/TOTAL` partitions task IDs deterministically
and restores prerequisite closure. All native packages, including grouped
crypto/compression crates, participate without editing a separate CI package
list. Each job uploads JSON, summaries and failure logs, and a newer push cancels
superseded runs.

The separate [PR benchmark workflow](ci-benchmarks.md) runs matched base/head
Heavy16 plus bounded crypto, compression and Minima graph screens. It publishes
instruction, memory, latency and Wasm comparisons in the job summary and an
updated PR comment. The benchmark guide owns the exact workloads, thresholds,
server pin and reproduction commands. Other IC lifecycle, fuzz, proof-tool and
full performance qualification remain separate selections according to the change.

Keep crate-specific testing obligations beside the crate. The
[SDK test inventory](sdk-testing.md), [crate map](crates.md) and
[verification guide](../verification/README.md) describe the remaining scopes.
Experiment state belongs in ignored `playground/` or `tmp/`; preserve concise
findings under [research](../research/README.md) before removing task-owned output.
