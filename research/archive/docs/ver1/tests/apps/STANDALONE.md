# Independent application qualification

From the repository root, run:

```sh
bash ver1/tools/run-standalone.sh
```

The helper builds two independent Cargo workspaces with the public
`ver1/tools/build-app.py` entry point, then runs the `standalone` binary in
`ver1/tests/apps` against PocketIC 16.0.0. These are application correctness and
upgrade checks; their results do not establish throughput or performance.

The builder produces `wasm64-unknown-unknown` canisters. The runner rejects
artifacts that do not match the controlled wasm64 profile.

| Fixture | Artifact stem | Cargo features |
| --- | --- | --- |
| `ver1/tests/fixtures/standalone-app` | `standalone-v1` | Defaults |
| `ver1/tests/fixtures/standalone-app` | `standalone-v2` | `--no-default-features --features revision-two,extra-api` |
| `ver1/tests/fixtures/recursive-folders` | `recursive-v1` | Defaults |
| `ver1/tests/fixtures/recursive-folders` | `recursive-v2` | `--features revision-two` |

The standalone package deliberately uses a different Cargo package name and
library target name. Its feature-dependent Wire interface comes from the same
application descriptors and features as each Wasm revision. V1 has
`default_feature`; V2 has `bonus` and `extra_feature` and omits `default_feature`.
The canister has a retained root and a stable counter child. Its declared V1-to-V2
conversion preserves the saved counter and initializes the new bonus to `200`.
The recursive fixture exercises a directory of opaque child handles with typed
recursive memory contracts and an explicit successor revision.

The runner checks the wasm64 profile, generated lifecycle
hooks, exact feature-dependent Wire and public exports, and installed module
hashes. It
then exercises these operations through the actual canisters:

- Standalone: controller guards before argument decoding, malformed authorized
  arguments preserving state, a nonzero stable counter surviving root/child
  conversion, initialized V2 bonus, post-upgrade writes, repeated V2 keep-memory
  replacement preserving the complete stable image, and a fresh V2 installation.
- Recursive folders: nested children, a shared document observed through both
  aliases, moving a subtree, cycle rejection with stable-memory rollback,
  recursive folder/document conversion preserving shared behavior, detaching one
  alias while the other survives, bounded reclamation calls, post-upgrade child
  creation, repeated V2 replacement, and a fresh V2 installation.

Recursive checks use public operations and physical stable snapshots. Exact
resource identities and reclamation counts belong to the fixture's native tests;
this helper does not run those tests. The runner does not claim exhaustive
coverage of all graphs, upgrade failures or IC configurations.

Prerequisites are Python 3.11 or later, Bash, `flock`, `sha256sum`, the compiler
pinned by `ver1/rust-toolchain.toml` installed under `ver1/.rustup`, and already
cached Cargo dependencies. `ver1/tools/wasm-retain/setup.sh` is the separate
toolchain provisioning command. The qualification helper does not download a
compiler, dependencies or a PocketIC server. It sources `ver1/tools/env.sh`, uses
the local pinned compiler for both native and Wasm compilation, and requires
unchanged lockfiles with Cargo's `--locked --offline` flags. Set
`CARGO_BUILD_JOBS` to `1`, `2`, `3` or `4`; the default is `4`.

PocketIC defaults to `ver1/tmp/pocketic16/pocket-ic`. Select another already
installed 16.0.0 executable with an absolute path:

```sh
POCKET_IC_BIN=/absolute/path/to/pocket-ic bash ver1/tools/run-standalone.sh
```

The default artifact directory is
`research/artifacts/2026-10-17-playground-remediation/standalone` at the repository
root. Supply a final positional path to change it. Build and run can be separate:

```sh
bash ver1/tools/run-standalone.sh --build-only
bash ver1/tools/run-standalone.sh --run-only
bash ver1/tools/run-standalone.sh --build-only /absolute/path/to/artifacts
bash ver1/tools/run-standalone.sh --run-only /absolute/path/to/artifacts
```

Each stem produces `.wasm`, `.wire.json`, `.memory.json`, `.inspect.json`,
`.toolchain.txt`, `.build.json` and `.SHA256SUMS`. The builder transforms and
validates the final wasm64 artifact, derives Wire from `root::wire_interface()` in the native application
library, and checks it against the final Wasm metadata and exports. Each `.SHA256SUMS` uses paths
relative to the artifact directory. Wasm and build binaries are ignored by Git;
source, lockfiles and textual evidence remain reviewable.

`source-before-build.sha256` and `source-after-build.sha256` contain identical
repository-root-relative source hashes for a successful build. They include all
SDK inputs selected by `source-manifest.py`, both fixtures' Rust sources and Cargo
manifests/lockfiles, the qualification runner's manifests and complete `src/`
tree, and the helper/documentation. The helper rejects any source change during
the four builds. It regenerates the complete source list and verifies artifact
checksums before running, including with `--run-only`; adding or removing an
input therefore also invalidates earlier artifacts. A failed rebuild removes the
previous after-build marker so an incomplete artifact set cannot qualify. Starting
any rebuild or rerun removes the previous `report.json`, including when a
prerequisite, compilation or freshness check subsequently fails.

The final command runs from the repository root:

```sh
source ver1/tools/env.sh
cargo run --manifest-path ver1/tests/apps/Cargo.toml --release --locked --offline \
  --bin standalone -- /absolute/path/to/artifacts
```

Use the helper for the full input-set freshness check. The runner additionally
checks the saved source and artifact hashes before using the binaries and again
before writing `report.json` in the artifact directory. The report records the
server/compiler versions, source and harness hashes, artifact profiles and
hashes, stable snapshot hashes and individual proof flags. It is written only
after all assertions pass. The runner also removes the previous report when
invoked directly, so a failed execution leaves no earlier success report.
PocketIC instances are local test state and are discarded when the runner exits.
