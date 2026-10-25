# Real canister application proof

Run from `ver1/`:

```sh
bash tools/run-examples.sh
```

This builds ten prepared artifacts for the selected Wasm target: two revisions of four ordinary apps
and an async runtime fixture. PocketIC 16 installs each application with its own
controller and exercises public Wire methods, installed module hashes, actual
keep-memory replacement and physical stable-memory snapshots. All four apps use
typed SDK endpoints and scoped root access; the three larger apps bind domain
startup service graphs without reopening the root. Every update guard is checked before Wire
decoding, alongside explicit ingress and request-bound rejection cases.
One async decoder fixture declares a 128 KiB request limit, so its oversized
request reaches endpoint rejection below the IC ingress limit. Ordinary apps use
the SDK's default Wire limits and enforce their business bounds separately.

The suite builds wasm64 canisters. The runner validates each actual artifact's
memory width and controlled profile before installation.

Each canister has one hybrid Store and one actor root. Shop keeps inventory in
retained memory and settings/pricing in stable memory. Workflow has a stable
child module. Quickstart and world use retained resources. All still require
keep-memory upgrades because their shared metadata is retained.

The runner populates Shop V1 with seven listings, stock Cells and a 16-KiB
description Blob through its public endpoints.
The V2 generated hook converts its root, inventory and stock, adopts existing
settings/descriptions, creates stable pricing and finishes cleanup during atomic
installation. The first business call sees V2. Repeating the V2 replacement
preserves its graph and stable image. There is no public maintenance phase or
upgrade-during-conversion API. Native tests separately check exact handle identities.

Quickstart, workflow and world use changed binaries with unchanged memory contracts.
Their cases cover map mutations and admission bounds, controller authorization,
malformed/oversized Wire, 64-KiB workflow payloads, execution history, spatial
paging, saved cursors, movement/removal and invalid continuation rejection.
Quickstart also checks that an explicit replace-memory upgrade fails without
losing the old executable or data.

The async fixture installs caller and peer on different application subnets. It
checks actual callbacks, Store access while another call is suspended, rejected
calls, rejection of a call scheduled with Store held, 64 callback traps with
256-KiB live future allocations, recovery drops and rollback in both memory
arenas. It observes a stopping canister while its call is still pending, checks
in-flight upgrade rejection, drains and upgrades, and verifies a subsequent call
and reconstructed timer registration. Long peer work is instruction-sliced;
observations use explicit one-round polling rather than blocking helpers that
can run unrelated messages to completion. This does not exhaustively test all
cancellation combinations or every timer/management API.

To build without running PocketIC:

```sh
bash tools/wasm-retain/build-apps.sh
```

To rerun against already-built artifacts:

```sh
source tools/env.sh
cargo run --manifest-path tests/apps/Cargo.toml --release -- --source-root "$PWD/.."
```

The host binaries require an explicit `--source-root <repository>` at runtime,
so a reused native build never selects a checkout from an embedded build path.
Add `--codec-only` to run the existing focused codec allocation/await/rollback/KEEP fixture.

`POCKET_IC_BIN` may select a PocketIC 16 server. The full script downloads it into
`tmp/pocketic16/` when absent. Cargo caches, toolchains, server state and artifacts
stay under `ver1/`.

`report.json` is written only after every assertion passes. It records source,
artifact and harness hashes, compiler/server versions and individual proof flags.
Builds require unchanged implementation source manifests; the runner rejects stale
source/artifact combinations. Each revision-specific `.wire.json` is generated from the typed endpoints and embedded as generated public
Wire interface metadata, with no interface-discovery application method.
The instance is destroyed when the runner exits. These are local test results.

The async fixture also checks a one-element tuple reply against its declared direct tuple shape.
The shared JS client contract tests run with `node --test tools/test-wire-client.mjs`
from `ver1/`.
