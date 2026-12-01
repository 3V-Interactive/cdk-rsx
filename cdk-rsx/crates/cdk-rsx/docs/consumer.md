# Use CDK RSX from a release

Use the `cdk-rsx-tools-<version>.tar.gz` bundle for the same version as the
application's `cdk-rsx` dependency. The extracted `cdk-rsx-<version>/`
directory contains the pinned toolchain, canonical builder, Quickstart,
the other runnable examples, and the SDK skills. The example manifests use
registry versions. Find the matching archive in the
[CDK RSX releases](https://github.com/3V-Interactive/cdk-rsx/releases).

## Build Quickstart

Install Rustup, a native build toolchain, Python 3.11 or newer, and Node.js
24 or newer. Set `sdk` to the absolute path of the extracted SDK directory.
Choose the example to build. Keep logs, artifacts, and build caches beside
the application directory so they can change while the builder checks the
source snapshot.

```sh
sdk=/absolute/path/to/cdk-rsx-VERSION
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

Install the prepared `$run/artifacts/$example.wasm`. Keep the generated
`.wire.ts`, runtime and codec files together when using its client. Keep the
application lock and the prepared artifact's build receipts for a release
you intend to upgrade. A snapshot failure names the first changed, added, or
removed input. Use `--generated-dir` for generated files that need to live in
the application directory.
For an app entering production, use the resolved packages and toolchain
that you intend to support for upgrades. Treat a checkout build and a
registry build as distinct baselines until the exact pair is qualified.

## Build a supported KEEP candidate

For the simplest rehearsal, build V1 and V2 at the same real paths for the
app, SDK, compiler sources, Cargo home, and Cargo target. Use a fresh artifact
directory for each version and preserve the original V1 receipts and client.
Build path changes can change the compiler class through path remapping even
when app source, crate versions, and Wire schema match.
Use the installed lockfile's SDK dependency versions and the matching tools
bundle for an app-only release. KEEP across different published SDK package
sets needs its own qualification, including for a version-only SDK bump.

Before editing V1, verify and load its original artifact while its source is
still at the build path. Copy that verified application tree to a frozen
directory and retain the verified manifest SHA-256 with the installed
baseline. On a later run, use the bundled loader with the original artifact
stem and the saved source copy.

```js
const v1 = await loadGeneratedArtifact(v1Stem, {requireCompletion: true});
// Save v1.manifestSha256 with the baseline before preparing V2.
const original = await loadGeneratedArtifact(v1Stem, {
  frozenApp: {sourceRoot: frozenV1Directory, manifestSha256: savedV1ManifestSha256},
});
```

The frozen source directory mirrors the directory that held V1's Cargo
manifest. The loader verifies its files using the original manifest and
completion marker. All other inputs and outputs still verify at their
recorded paths. Use the default live-source check on the current candidate.

Use the original build manifests to check the target and effective compiler
policies before KEEP.

```sh
python3 "$sdk/tools/qualify-compat.py" preflight \
  --baseline /build/v1/app.manifest.json --candidate /build/v2/app.manifest.json
```

A changed compiler class requires qualification of the exact pair. If the
classes match, check the declared predecessor and rehearse a populated
upgrade. Keep the referenced artifacts in their original build directories.

Use the generated controller switch to hold new dispatch during the KEEP
rehearsal and check that dispatch resumes after a successful restore.
[Pause outgoing dispatch for KEEP](dispatch.md)

The public PocketIC server exits after 60 idle seconds by default. A local
runner that holds the populated V1 while building V2 can pass
`createSession({binary, idleTtlSeconds: 600, subnets: 1})` to the bundled
session helper. Choose a duration that covers the candidate build. The
option sets the server idle lifetime in wall-clock seconds. Replica time
and request processing limits keep their own settings.

## Try the generated client locally

On Linux x86-64, download the pinned public PocketIC build and prepare the
host runner beside the application. Keep the extracted SDK available as a
shared read-only directory after compiler setup.

```sh
pin="$sdk/tools/pocketic-quickstart/consumer-pocketic.json"
url="$(node -p 'require(process.argv[1]).url' "$pin")"
curl -fsSL "$url" -o "$run/pocket-ic.gz"
gzip -dc "$run/pocket-ic.gz" > "$run/pocket-ic"
chmod +x "$run/pocket-ic"
export POCKET_IC_BIN="$run/pocket-ic"
host="$run/pocketic-quickstart"
cp -R "$sdk/tools/pocketic-quickstart" "$host"
npm ci --ignore-scripts --prefix "$host"
```

For Quickstart, run the installed demo from the application directory. The
runner checks the PocketIC executable hash, installs the prepared Wasm, and
uses the generated client to check retained scores and fresh writes after KEEP.

```sh
node "$host/packaged-quickstart.mjs" \
  --packaged="$run/artifacts/quickstart" \
  --pocket-ic="$POCKET_IC_BIN" --result="$run/quickstart-result.json"
```

The bundled generated-artifact loader returns a constructor codec. The
Hylix Quickstart's unit constructor takes `constructor.encode([null])`.
The Nyxus Quickstart takes one `(u64, u32)` value in the argument tuple,
so its runner encodes `constructor.encode([[1n, 23]])`.
[Wire client value shapes and decoded record assertions](../../cdk-rsx-wire/docs/guide.md#calls-clients-and-artifacts)

For an install or upgrade on ICP, use the [ICP CLI deployment guide](deployment.md).

## Runnable examples

Set `example` to the matching directory name in the build command. Each
example's README in the tools bundle shows its generated client and installed
checks.

| Directory in the tools bundle | What it exercises |
| --- | --- |
| `examples/quickstart` | Nyxus scoped access, a non-unit Wire constructor, and original-client KEEP. The Wire evolution variants exercise old clients against populated replies. |
| `examples/hylix-quickstart` | One stable-memory provider, a private Hylix owner, and reopening retained state during KEEP. |
| `examples/rrt-chat` | A shared Reactor scheduler, Rechain reducers, and a generated Takt workflow. Rehearse drained KEEP or keep an accepted reply with `addressed-keep` variants. |
| `examples/ashroot-mixed` | Hylix and Minima tables sharing one stable-memory provider. Rehearse same-image KEEP, Reindex, and Recode. Start with `--features mixed`. |
| `examples/reactor-peer` | Two canisters exchanging deliveries through standalone Reactor and rehearsing drained KEEP. |
| `examples/takt-pending` | A generated workflow retaining pending work through KEEP. Build V2 with `--features revision2`. |
| `examples/rechain-archive-reader` | Certified history, a durable archive reader checkpoint, and an old client reading mixed history. Build V2 with `--features evolution-v2`. |
| `examples/engine-composition-probe` | Run the package-scoped KEEP qualifier with two SDK releases, native invariants, installed checks, and rollback controls. |

## Install skills in the application

Open a terminal in the application directory and select the skill for the work
you do in that project. For Codex, install it from the bundle with GitHub CLI.
Replace the example skill name with one from the table.

```sh
gh skill install "$sdk/crates/cdk-rsx/skills" cdk-rsx-app-create \
  --from-local --agent codex --scope project
```

For a manual install, copy the selected directory from `crates/cdk-rsx/skills/`
in the bundle into `.agents/skills/`. Use `.claude/skills/` for Claude Code, or
your agent's documented project skill directory. Open an agent session in
the app so it can discover the files. The facade package also carries the
skill sources under `skills/`.

| Skill | When to use it |
| --- | --- |
| `cdk-rsx-app-create` | Start a new canister and prove a feature with its generated client. |
| [`cdk-rsx-app-build`](../skills/cdk-rsx-app-build/SKILL.md) | Build prepared Wasm and generate matching Wire clients. |
| [`cdk-rsx-app-test`](../skills/cdk-rsx-app-test/SKILL.md) | Run local PocketIC tests with the prepared Wasm and generated Wire client. |
| [`cdk-rsx-app-deploy`](../skills/cdk-rsx-app-deploy/SKILL.md) | Install or upgrade a canister using ICP CLI. |
| `cdk-rsx-app-evolution` | Change an existing app or plan its first production release. |
| `cdk-rsx-takt-evolution` | Change a workflow definition while preserving admitted executions. |
| `cdk-rsx-rechain-evolution` | Add history actions or payload fields for independently upgraded readers. |
| [`cdk-rsx-profile`](../skills/cdk-rsx-profile/SKILL.md) | Capture and compare local execution costs with the [RSX profiler](profiling.md). |

## Find the source and guides for the resolved version

After fetching dependencies, run `cargo metadata --locked --format-version 1`
in the app. Follow its `resolve` graph to the selected package and open the
directory containing that package's `manifest_path`. That directory holds
`src/`, the README, and the crate's included guides. This works with registry,
workspace, and vendored dependencies. Before resolving the app, use the same
relative files under `crates/` in the matching SDK bundle. Crypto and
compression packages are grouped under their library directories there.
Open `docs/README.md` at the bundle root for offline links to shared guides,
including the evolution guide. Links from a crate guide to files outside its
package point to the exact repository commit recorded in `SDK-SOURCE.json`.
Use the bundle's `examples/` for the runnable source and README for each example.

| Task | Package | File |
| --- | --- | --- |
| Start and build | `cdk-rsx` | `docs/consumer.md` |
| Declare roots, memory owners, and scoped services | `cdk-rsx-store` | `docs/authoring.md` |
| Open or convert an installed memory contract | `cdk-rsx-store` | `docs/upgrades.md` |
| Restore timed work | `cdk-rsx-timers` | `README.md` |
| Bound public and peer calls | `cdk-rsx-wire` | `docs/guide.md` |
| Add Wire fields or cases | `cdk-rsx-wire` | `docs/evolution.md` |
| Evolve tables and indexes | `cdk-rsx-ashroot` | `docs/authoring.md` |
| Select retained heap, encoded stable records, or fixed-width stable collections | `cdk-rsx-engine-nyxus`, `cdk-rsx-engine-hylix`, `cdk-rsx-engine-minima` | `README.md` in each engine |
| Author exact graph operations | `cdk-rsx-graph` | `docs/guide.md` |
| Start Reactor and send a typed request | `cdk-rsx-reactor` | `README.md` |
| Author or evolve a workflow | `cdk-rsx-takt` | `docs/authoring.md`, `docs/evolution.md` |
| Record and evolve history | `cdk-rsx-rechain` | `README.md`, `docs/history-evolution.md` |
| Serve certified HTTP and Rechain history | `cdk-rsx-rechain` | `docs/composed-http-certification.md` |
