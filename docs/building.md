# Build an application

For an app using published SDK crates, follow the
[Cargo CLI guide](../cdk-rsx/crates/cdk-rsx/docs/consumer.md). This guide
covers SDK checkout builds and release checks.

## Build Quickstart from a fresh clone

Quickstart is a complete scores canister. From the repository root, use Python
3.11 or newer, Rustup, a native build toolchain, and Node.js 24 or newer. The
setup and prepare commands download the pinned compiler and locked
dependencies. The build uses that cache offline.

```sh
bash cdk-rsx/tools/wasm-retain/setup.sh
mkdir -p tmp
quickstart_run="$(mktemp -d "$PWD/tmp/quickstart.XXXXXX")"
export CARGO_HOME="$quickstart_run/cargo-home"
export CARGO_TARGET_DIR="$quickstart_run/target"
export TMPDIR="$quickstart_run/temp"
source tools/env.sh
python3 tools/test.py prepare --cargo-home "$CARGO_HOME"
python3 cdk-rsx/tools/build-app.py \
  --manifest-path tests/canisters/quickstart/Cargo.toml \
  --out-dir "$quickstart_run/artifacts" --name quickstart --offline --locked
```

The prepared module is `$quickstart_run/artifacts/quickstart.wasm`, alongside
its Wire schema and client files. The dependency preparation command also
fetches the other registered test and benchmark workspaces. [Quickstart source](../tests/canisters/quickstart/README.md) ·
[Dependency preparation](testing.md#prepare-the-environment)

## Build your application

Install the pinned compiler once. For a new application without a lockfile,
run `cargo generate-lockfile --manifest-path /path/to/app/Cargo.toml` after
sourcing the environment below. Fetch both the app and SDK workspace locks
into the Cargo home used by the canonical builder.

```sh
bash /path/to/cdk-rsx/tools/wasm-retain/setup.sh
source /path/to/cdk-rsx/tools/env.sh
cargo fetch --manifest-path /path/to/app/Cargo.toml --locked
cargo fetch --manifest-path /path/to/cdk-rsx/Cargo.toml --locked
cargo fetch --manifest-path /path/to/app/Cargo.toml --locked \
  --target wasm64-unknown-unknown -Zbuild-std=std,panic_abort
python3 /path/to/cdk-rsx/tools/build-app.py \
  --manifest-path /path/to/app/Cargo.toml \
  --out-dir /path/to/app/artifacts --offline --locked
```

The builder uses full locked metadata for the app and SDK workspace. It needs
Node 24 or newer for generated host runtime modules. Cargo resolves the
published IC Wire runtime and derive crates at the matching version recorded
in the SDK and maintained workspace lockfiles.

The canister library has `crate-type = ["cdylib", "rlib"]`. Its SDK root declaration
exports one native descriptor symbol for the builder and a callable
`wire_interface()` in the enclosing application module. That module may have any
name or visibility. SDK crates are local path dependencies, for example:

```toml
[lib]
crate-type = ["cdylib", "rlib"]

[dependencies]
cdk-rsx = { path = "/path/to/cdk-rsx/crates/cdk-rsx" }
cdk-rsx-store = { path = "/path/to/cdk-rsx/crates/cdk-rsx-store" }
cdk-rsx-collections = { path = "/path/to/cdk-rsx/crates/cdk-rsx-collections" }
```

Follow the inline [owner, service and root examples](../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) for
memory/catalog/lifecycle wiring. For a workspace manifest, select `--package`.
Features select the application metadata graph and are passed equally to native
descriptors and Wasm; transport DTOs must remain target-independent. Repeated
`--features`, `--all-features` and `--no-default-features` apply to all three.
Metadata retains dependencies for every platform so native and Wasm sources are
covered together. Nyxus and Hylix memories share the same root and
lifecycle; select each complete record's engine in its Memory declaration.
Canisters default to wasm64. Select memory32 explicitly with
`--wasm-target wasm32-unknown-unknown`; native descriptors and the Wasm tool
still build for the host. The prepared module's profile must match the requested
target. Use the same target when fetching the standard library dependencies.
See [target memory profiles](runtime-memory.md#target-memory-profiles)
for limits and retained-image separation.

The builder resolves full locked offline metadata, uses checksum/content freshness,
source-builds the pinned standard library and captures exact local package,
configuration and generator inputs before/after compilation. This includes
optional local dependencies enabled by the selected features, with their
manifests, build scripts and package assets in the hashed source snapshot. It creates a fresh
native typed Wire descriptor, builds raw Wasm for the selected target, then runs `cdk-rsx-wasm prepare`,
`inspect`, `check-wire` and client generation. Prepare always installs the checked
native-root startup; there is no ordinary/exact-artifact fallback. Deploy the
prepared `.wasm`, never the raw Cargo output.

The canonical builders honor the workspace's release `overflow-checks`
setting. They ignore shell overrides for this setting, Rust compiler
wrappers and Wasm linkers. The artifact name suffixes `.raw` and
`.stripped` belong to intermediate Wasm files.

Use ordinary files and directories under `src` and in Cargo target source
directories. The snapshot records canonical filenames, so it cannot tell
which module a retargeted symlink selected. Both builders reject links in
these source trees. For shared code, use a Cargo path dependency.
Rebuild older artifacts that used source links. `verify` checks the paths
recorded in a receipt and cannot recover a missing input.

When a package contains earlier artifacts, benchmark results or other target
caches, exclude those output trees with repeated `--generated-dir PATH` options,
for example `--generated-dir /path/to/app/artifacts`,
`--generated-dir /path/to/app/playground` and `--generated-dir /path/to/app/target`.
These canonical paths are recorded in the
build receipt and excluded from both source snapshots and their archives,
including debug bundles. A generated root cannot overlap package/workspace
manifests, Cargo configuration, Rust target source directories, build scripts or
canonical builder helpers. Declare any needed input inside an excluded tree
with `--source-file PATH`; it is still captured and checked. Debug bundles also
retain Cargo-reported generated Rust used by the build.

Before qualifying an endpoint, test its largest valid request with its actual
[Wire decode limits](../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values). Encoded-byte admission
alone does not establish sufficient native visitor allowance.

Outputs include the prepared and raw Wasm, Wire JSON/client codecs, memory/inspect
metadata, raw/prepared compiler-emitted policy inventories, compiler facts,
source hashes, build receipt and `SHA256SUMS`. Pass `--archive-sources` for a
private exact-source archive. It includes ignored package files and effective
Cargo configuration. Review its contents before sharing it. The builder writes
source archives with owner-only permissions and removes stale source archives
for the same build name after a successful rebuild without them.

The builder removes the previous
`SHA256SUMS` for that build name after acquiring the destination lock, then
writes the new marker last. A failure during preflight can leave the previous
marker in place. Check the builder's exit status before using the output from
the attempted build. Use a fresh output directory for each revision you want to
retain. Keep live locks in place.

The installed Wasm omits the diagnostic `name` section by default. Full names
remain in `<app>.raw.wasm`; `<app>.origin.json` maps its exact function indices
and bodies to the installed artifact. Canister backtraces require those matching
host artifacts to recover full names. Pass `--keep-names` to retain names in the
installed module at the cost of its uncompressed size. This changes no function
body, data, export, compatibility or Wire contract. The receipt records the
selected names policy. `--debug-artifacts` retains optimized DWARF and verifies
that stripping it changes only debug sections. Combine it with
`--archive-sources` to include source text, dependencies and generated Rust in
the private debug source archive.

Wasm builds remap source, Cargo, target and Rust-source paths in both ordinary
and debug mode. Panic locations use these logical paths instead of embedding
the build machine's checkout path. Existing SDK, Cargo, target and Rust-source
prefixes retain their logical paths. Other application workspace sources use
`/workspace`; local path dependencies outside those roots use
`/packages/<name>-<version>`. Distinct package directories claiming the same
logical path reject the build. Build receipts retain the actual prefix mappings;
debug source sidecars use the same mappings.

For an application named `app`, client outputs include `app.wire.ts`,
`app.wire.runtime.mts` (the SDK semantic adapter), `app.wire.codec.mts` (IC
Wire's TypeScript codec with the [SDK float extension](../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#client-numbers-and-byte-buffers)),
and both runtime modules as `.mjs`. The builder
uses Node's `node:module.stripTypeScriptTypes` with `mode: 'transform'`; it does
not maintain a separate handwritten JavaScript codec. Keep the generated
runtime and codec beside the bindings, since their imports use those filenames.
Host tools that need the generic runtime can run
`cdk-rsx tool wire-runtime-js OUTPUT_DIRECTORY` to export both the TypeScript
sources and the runnable `.mjs` modules. This command uses Node.js 24 or newer
and reports the exact executable used. A matching build's `app.wasm-tool`
accepts `wire-runtime-js OUTPUT_DIRECTORY` directly. Use `wire-runtime` to
export only the TypeScript sources.

Checksum freshness alone does not qualify generated source-policy constants.
Qualification compares the outputs actually used with their declared sources
and configuration; retain that audit with the artifact. See
[testing](sdk-testing.md#native-and-tooling-checks) for crate-local checks and the
boundaries they exercise.

The root catalog admits the current or exact supported source representation
before retained pointers are opened. Upgrades use management
`wasm_memory_persistence = keep`, registered old-code transient teardown and
explicit owner-local conversion. Retire physical handlers before upgrading.
The generated switch pauses new dispatch while callbacks retire and the
canister stays Running. Check what pending work the installed owners can retain.
[Dispatch control](../cdk-rsx/crates/cdk-rsx/docs/dispatch.md) ·
[Lifecycle and pending work](../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#lifecycle-and-pending-work)

KEEP admission includes the compiler/ABI class, including exact compiler flags
and path remappings. Unqualified changes to that class reject KEEP. Build
upgrade and diagnostic images with the same profile and debug options unless
their exact implementation fingerprints have been explicitly
[qualified under the same persistence contract](compatibility.md).
[Build paths and KEEP diagnosis](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#build-a-supported-keep-candidate) ·
[Installed build-root control](../research/experiments/2026-11-28-ai-agent-app-trials/round-3/build-roots.md)

`--debug-artifacts` changes the raw class even though deployed debug sections
are stripped; debug and normal images are not implicitly compatible.
Changing the target never converts an existing retained native heap. Start a
fresh canister for the other architecture; do not KEEP-open its saved pointers.

Ordinary builds consume the SDK's embedded approvals and can read a reviewed
detached index with `--compatibility-registry`. The
qualification tool uses `--compatibility-candidate FILE` to test a proposed
scoped alias payload. Such outputs are labelled candidates; passing a build is
not release approval. The detached qualification must bind the exact tested
artifact. Approval never aliases a physical layout or application declaration.

Preserve source receipts and actual IC evidence. Compare prepared
artifact hashes when reproducing a build: matching source hashes alone do not
establish binary identity. A changed binary needs its own
qualification, since layout can affect charged pages even when Rust algorithms
are unchanged.

## Build from an extracted tools bundle

Use the tools bundle matching the selected SDK packages. This path
reproduces tools-bundle releases and runs the harness fixtures exported
with them. Use Bash, Rustup, a native toolchain, Python 3.11 or newer,
and Node.js 24 or newer.

```sh
sdk=/absolute/path/to/extracted-sdk
example=quickstart
run=$(mktemp -d)
cp -R "$sdk/examples/$example" "$run/app"
cd "$run/app"
bash "$sdk/tools/wasm-retain/setup.sh"
export CARGO_HOME="$run/cargo-home" CARGO_TARGET_DIR="$run/target" TMPDIR="$run/tmp"
source "$sdk/tools/env.sh"
cargo generate-lockfile
cargo fetch --locked
cargo fetch --manifest-path "$sdk/Cargo.toml" --locked
cargo fetch --locked --target wasm64-unknown-unknown -Zbuild-std=std,panic_abort
python3 "$sdk/tools/build-app.py" \
  --manifest-path "$PWD/Cargo.toml" --out-dir "$run/artifacts" \
  --name "$example" --offline --locked >"$run/build.log" 2>&1
```

### Prepare a tools-bundle host runner

Choose a compatible PocketIC executable for the selected release and host.
Use the release's instructions when the runner requires a pinned binary.
[v0.1.0 release guide](https://github.com/3V-Interactive/cdk-rsx/blob/v0.1.0/cdk-rsx/crates/cdk-rsx/docs/consumer.md#try-the-generated-client-locally)

```sh
export POCKET_IC_BIN=/absolute/path/to/pocket-ic
host="$run/pocketic-quickstart"
cp -R "$sdk/tools/pocketic-quickstart" "$host"
npm ci --ignore-scripts --prefix "$host"
```

Run the installed checks from the example's README.

## Rehearse the Cargo-installed examples

The package check installs `cdk-rsx-cli` from staged Cargo archives using
stable Rust and runs Quickstart, Ashroot, Takt and Rechain on the supplied PocketIC
executable. The CLI uses the pinned nightly to build the canisters and runs
with Python absent from its `PATH`. The rehearsal checks skill selection when
creating an app with `new --agent`, lockfile refresh, and populated KEEP,
including Ashroot Reindex, Recode, and rejected-migration rollback.

```sh
rsx_rehearsal="$(mktemp -d /tmp/rsx-cli.XXXXXX)"
python3 tests/tools/rehearse-packaged-sdk.py --cli \
  --output "$rsx_rehearsal/run" --pocket-ic "$POCKET_IC_BIN"
```

The example reports are under `examples` in `result.json`. Exact crate
checksums are in `release-inputs.json`.
[Packaged SDK workflow](../.github/workflows/tools-quickstart.yml)

## Qualify the packaged proof inputs

For each release, run the proof rehearsal from the committed candidate with
Node.js 24, Python 3.11 or newer, Java 21, 64-bit Z3 4.15.4 and the
[verified TLC JAR](../verification/docs/workstreams/async-delivery.md#run-the-checks).
The release tool embeds the [listed inputs](../verification/contracts/inputs.txt)
in the staged CLI archive. The rehearsal installs that CLI, checks a
design before any Rust exists, creates Settlement and Rechain with
the packaged agent skills and builds an independent Chat app
against the staged registry. It runs locally and publishes no crates.

```sh
bash cdk-rsx/tools/wasm-retain/setup.sh
export RUSTUP_AUTO_INSTALL=0
source tools/env.sh
stage=$(mktemp -d /tmp/rsx-proofs.XXXXXXXX)
python3 tests/tools/rehearse-packaged-sdk.py \
  --downstream-proofs cdk-rsx/tmp/rrt-tlc-cache/tla2tools-1.7.4.jar \
  --proof-pocket-ic "$POCKET_IC_BIN" \
  --output "$stage/run"
```

Match the archive hashes in `release-inputs.json` to the release candidate.
A passing `result.json` covers the packaged checks and rejection of stale
inputs. Chat's bounded result in `proof/report.json` remains conditional.
The `contracts/summary.json` report identifies matching installed SDK sources.

The check builds the same Chat graph under Reconcile and Idempotent.
It requires the original refusal witness to become unreachable after the
policy change, then checks the Idempotent receipt assumptions and a separate
counterexample to single delivery. The rehearsal also checks a second Wasm
target, stale inputs and the default strict exit status.

Check `idea-design/report.json` for the IC pickup model and its deliberate
fault. The full run checks the [Settlement workspace](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#read-the-settlement-plan)
from design through a populated, same-image KEEP on two canisters.
Inspect `design/report.json` for the reachable witnesses and both deliberate
faults, and `workspace/report.json` for the build, native SDK scenarios,
workflow and installed checks. The rehearsal requires qualified claims
for Settlement and Rechain (`notice-workspace/report.json`) and checks the
native and installed step counts. A separate copy of the Rust owner
credits one extra unit. `credit-control/report.json` must expose that
specific discrepancy. Omitting `--proof-pocket-ic` skips the installed
workspaces and installed Chat counterexamples. The
[Chat scenario](../tests/pocketic/verification/replay-chat.mjs)
installs two local shards, keeps the same task blocked through receipt
eviction and attempts a manual retry. Expect refusal under Reconcile and
a second effect under Idempotent. A third check reproduces the application's
false requirement that a retry must be admitted. Inspect the individual
reports alongside `result.json`. A passing rehearsal requires the expected
refutations.

## Publish the Cargo release

Before tagging or uploading, obtain a passing
[SDK release KEEP chain](release-keep.md) for the exact proposed archives.
Starting a fresh example and upgrading it to itself does not meet that gate.
The packaged workflow can also verify the Cargo installation and examples
on Linux and macOS for x86-64 and ARM64.

```sh
gh workflow run tools-quickstart.yml --ref "$release_tag"
```

From a checkout at the public tag, stage every Cargo package and check the
versioned documentation links with `--release-tag`. The tag must match the
checkout commit recorded in `release-inputs.json`.

```sh
rsx_rehearsal="$(mktemp -d /tmp/rsx-release.XXXXXX)"
python3 tests/tools/rehearse-packaged-sdk.py --cli --all-packages \
  --previous-public-packages /archive/previous-crates-io-packages.json \
  --output "$rsx_rehearsal/run" --release-tag "$release_tag" \
  --pocket-ic "$POCKET_IC_BIN"
```

Publish only the new archives whose hashes match the passing KEEP chain
receipt, in dependency order with `cdk-rsx-cli` last. Do not repackage
unchanged releases or substitute a new archive for a tested one. Verify the
setup from an empty Cargo cache against crates.io. Link the
[Agent quickstart](../cdk-rsx/crates/cdk-rsx/docs/consumer.md#agent-quickstart)
at that tag from the release notes and the SDK site.

## Rehearse the Quickstart release

To reproduce the v0.1.0 tools bundle, this rehearsal packages the registry
dependencies Quickstart uses and exports a matching bundle. It creates an app outside the checkout,
checks that its lockfile selects the exact staged archives, and uses the
bundle to build, install and call the app with the generated client. This uses
a local Cargo source replacement and the supplied PocketIC executable. The
same flow installs the bundled creation skill into the external app and
locates the Store guide through resolved Cargo metadata.

```sh
rsx_rehearsal="$(mktemp -d /tmp/rsx-release.XXXXXX)"
python3 tests/tools/rehearse-packaged-sdk.py \
  --output "$rsx_rehearsal/run" --pocket-ic "$POCKET_IC_BIN"
```

The rehearsal installs the bundled host tools from their npm lock. Its output
includes the versioned tools archive, crate checksums, external app lockfile,
canonical artifacts and installed test result. The tools bundle supplies the
pinned nightly, rust-src setup, build helpers and compatibility inputs used for
those libraries. Moving across checkout and packaged baselines calls for
separate [compatibility qualification](compatibility.md).

Use `--bundle-only` to export the tools, runnable examples, and skill files
without packaging or installing a canister. Start at the bundle's `README.md`
for local links to Quickstart, Hylix Quickstart, the orchestration example,
shared guides and the crate map. Crate docs keep same-package links relative
and link to the release commit for cross-package guides and harness fixtures.
The rehearsal checks the local links in the extracted tools bundle and each
extracted `.crate`.

The exporter reads one committed Git tree for the SDK, guides, examples, and
host files. It projects the docs links, records the resulting file hashes in
`SDK-SOURCE.json`, and packages from that tree. The tools bundle keeps upstream
implementation, licenses, and provenance. The source checkout retains
vendored CI workflows and captured comparator runs.

Use `--orchestration` to package the Reactor, Rechain and Takt closure and
build the external Chat fixture from it. Registry resolution retains the
SDK's namespaced BLAKE3 implementation and its pinned version.
[Release consumer guide](../cdk-rsx/crates/cdk-rsx/docs/consumer.md)

For an app trial, give `--stage-consumers` the directory of a canister
fixture. The stager copies `src/` and an optional `build.rs`, then renders a
standalone manifest with the fixture's normal and build dependencies,
features, and release profile. Repeat the flag to stage one archive set for
several fixtures.

```sh
rsx_rehearsal="$(mktemp -d /tmp/rsx-consumers.XXXXXX)"
python3 tests/tools/rehearse-packaged-sdk.py \
  --output "$rsx_rehearsal/run" \
  --stage-consumers /path/to/canister-fixture
```

Start each build from its prepared `consumers/<package>/` and give it a
private copy of the `consumer-home/config.toml` source replacement, its own
Cargo target, and a fresh artifact directory. `release-inputs.json` records
the bundle and crate hashes, each consumer lock, and its selected SDK
packages. Run the app's installed tests with the prepared artifacts.

Add `--all-packages` to verify Cargo archives for every SDK workspace member,
including crypto libraries, their optimized dependency packages, and host
tools. The crypto release probe uses the same optimized curves and hashing
archives that downstream apps resolve.

```sh
rsx_rehearsal="$(mktemp -d /tmp/rsx-sdk-packages.XXXXXX)"
python3 tests/tools/rehearse-packaged-sdk.py \
  --output "$rsx_rehearsal/run" --all-packages \
  --stage-consumers tests/canisters/crypto-release-probe \
  --stage-consumers tests/canisters/candid-probe
```

[Installed crypto probe](../tests/canisters/crypto-release-probe/README.md)

### Rehearse the post-quantum packages

The [downstream fixture](../tests/tools/pq-consumer/Cargo.toml) uses registry
dependencies only. Stage it outside the checkout, then execute the offline
consumer on native Rust and import-free wasm32 and wasm64 under Node 24.
The [check](../tests/tools/pq-consumer/check.sh) exercises default and explicit
SIMD features, valid and modified ML-DSA signatures, scratch reuse, X-Wing
encapsulation and rejection of malformed hash-based signatures.

```bash
source tools/env.sh
stage=$(mktemp -d /tmp/rsx-pq.XXXXXXXX)/stage
python3 tests/tools/rehearse-packaged-sdk.py --output "$stage" \
  --stage-consumers tests/tools/pq-consumer
bash tests/tools/pq-consumer/check.sh "$stage"
```

Inspect `release-inputs.json` for the selected versions and archive hashes.
The signature crates use hash 0.1.2. The consumer pins platform 0.1.6
for scratch. Rehearse the [release qualification](release-keep.md)
with the exact staged archives. A local stage cannot replace a
published archive with different bytes. The standalone leanVM experiment
stays outside the SDK package graph.
