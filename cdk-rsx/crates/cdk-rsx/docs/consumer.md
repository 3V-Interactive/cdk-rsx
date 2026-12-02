# Use CDK RSX from Cargo

Cargo resolves the app's SDK libraries from its manifest. The `cdk-rsx` CLI
ships the Rust starters and uses the guides and skills in the app's resolved
packages. For an existing app, use the CLI version that matches its SDK release.

To reproduce a v0.1.0 build, use that release's exact tools and instructions.
[CDK RSX v0.1.0](https://github.com/3V-Interactive/cdk-rsx/releases/tag/v0.1.0)

## Agent quickstart

Share the SDK release link with your coding agent and give it this task.

> Set up CDK RSX from this release. Create `counter-app`, install the matching
> skills for this agent, and build the counter locally.

Use the install and build commands below. Read the installed creation and
build skills before changing the example. For a different starter, see
[Runnable examples](#runnable-examples).

## Install the CLI

Open the [matching GitHub release](https://github.com/3V-Interactive/cdk-rsx/releases)
and download `SHA256SUMS` and the executable for your host. Choose
`cdk-rsx-linux-x86_64`, `cdk-rsx-linux-arm64`, `cdk-rsx-macos-x86_64`, or
`cdk-rsx-macos-arm64`. On Apple Silicon, choose the macOS ARM64 executable.
Check the executable's SHA-256 against its entry in `SHA256SUMS`, then install
it on your `PATH` as `cdk-rsx`. On Apple Silicon, run these commands from the
download directory.

```sh
asset=cdk-rsx-macos-arm64
awk -v asset="$asset" '$2 == asset { print }' SHA256SUMS | shasum -a 256 -c - &&
  install -d "$HOME/.local/bin" &&
  install -m 755 "$asset" "$HOME/.local/bin/cdk-rsx"
```

Add `$HOME/.local/bin` to your `PATH` if needed. You can also build the CLI
from Cargo using the pinned nightly. For an existing app, select its release
with `--version '=X.Y.Z'`.

```sh
rustup toolchain install nightly-2026-10-15 --profile minimal --component rust-src
cargo +nightly-2026-10-15 install --locked cdk-rsx-cli
```

## Build Quickstart

Install Rustup, a native build toolchain, and Node.js 24 or newer. Use the
native toolchain for your Linux or macOS architecture. On macOS, install the
[Xcode Command Line Tools](https://developer.apple.com/documentation/xcode/installing-the-command-line-tools/).
The CLI selects the pinned nightly for your app and installs it through Rustup
when needed. It uses Node to emit the Wire JavaScript runtime and codec.

```sh
cdk-rsx new counter-app --agent codex
cd counter-app
cdk-rsx build
```

Use `--agent claude` for Claude Code. The `--agent` option resolves the starter's
Cargo dependencies and installs the core skills and any matching library skills
in the new project. Run `cdk-rsx docs cdk-rsx docs/consumer.md` to locate this
guide for that project's resolved version.

The builder uses the SDK's pinned Rust nightly and Rust standard-library
sources. The first build can fetch dependencies and create the app's lockfile.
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
From the generated app, follow its README to run the KEEP rehearsal.
The Quickstart scenario uses the generated constructor and client to populate
the counter on a local canister, check refusals, and verify retained state
and a fresh write.

When writing your own test, use the generated constructor codec even for a
unit constructor. A constructor taking a Rust `(u64, u32)` tuple has one
argument slot, so a client can encode it with `constructor.encode([[1n, 23]])`.
For a unit constructor, use `constructor.encode([null])`.
[Wire client value shapes](../../cdk-rsx-wire/docs/guide.md#calls-clients-and-artifacts)

For an install or upgrade on ICP, use the [ICP CLI deployment guide](deployment.md).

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

- `seed({ baseline, call })` to populate V1 and return expected app state.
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
README. To locate another file, supply its relative path within that crate.
Use `PACKAGE@VERSION` to select among resolved versions of the same name.
The crate directory also holds its shipped source files.

```sh
cdk-rsx docs cdk-rsx docs/consumer.md
cdk-rsx docs cdk-rsx-store docs/authoring.md
```

| Task | Package | File |
| --- | --- | --- |
| Start and build | `cdk-rsx` | `docs/consumer.md` |
| Declare roots, memory owners, and scoped services | `cdk-rsx-store` | `docs/authoring.md` |
| Open or convert an installed memory contract | `cdk-rsx-store` | `docs/upgrades.md` |
| Restore timed work | `cdk-rsx-timers` | `README.md` |
| Bound public and peer calls | `cdk-rsx-wire` | `docs/guide.md` |
| Add Wire fields or cases | `cdk-rsx-wire` | `docs/evolution.md` |
| Evolve tables and indexes | `cdk-rsx-ashroot` | `docs/authoring.md` |
| Select retained heap, encoded stable records, or fixed-width stable collections | `cdk-rsx-engine-nyxus`, `cdk-rsx-engine-hylix`, `cdk-rsx-engine-minima` | `README.md` |
| Author exact graph operations | `cdk-rsx-graph` | `docs/guide.md` |
| Start Reactor and send a typed request | `cdk-rsx-reactor` | `README.md` |
| Author or evolve a workflow | `cdk-rsx-takt` | `docs/authoring.md`, `docs/evolution.md` |
| Record and evolve history | `cdk-rsx-rechain` | `README.md`, `docs/history-evolution.md` |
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
