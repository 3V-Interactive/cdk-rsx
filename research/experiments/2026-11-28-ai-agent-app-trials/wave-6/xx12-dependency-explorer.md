# Wave 6 · xx12 Component dependency explorer

The package-only consumer built a wasm64 canister and passed a populated local KEEP rehearsal. The original generated client resumed a saved traversal against the same 535-edge revision, then refused a saved traversal after a new edge advanced the revision.

## Prototype and installed checks

A controller publishes up to 128 ordered pairs per call. Each pair records a dependent and its dependency. The app follows incoming edges from the dependency to test reachability and get the shortest hop count. The root attaches two private owners. The graph owner stores a Minima `PagedGraph` and its retained provider Root. The traversal owner stores a `BfsCursor` and last progress per authenticated caller, with a cap of 16 sessions. One transient Arena holds the physical stable memory lease. Both graph and cursor storage contracts enter the declared Store catalog. [Graph authoring](../../../../cdk-rsx/crates/cdk-rsx-graph/docs/guide.md) · [Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md)

- V1 published 535 edges over a 512-vertex domain. It accepted full 128-edge batches and idempotent duplicates. Unauthorized publication and invalid publication and traversal bounds were refused. A second caller could neither read nor resume the user's cursor.
- The fixture included cycles, a high-degree dependency and a disconnected component. The 13-work slice returned `WorkBudget` after examining six edges and visiting seven vertices. The independent host BFS matched the canister's four-hop result and its unreachable, reversed and zero-hop cases.
- After the prototype passed, the app entered simulated local production at 20:30:50 UTC on 2026-11-29. V1 source, exact owner declarations, prepared artifact, receipt and generated client were frozen. V2 added optional status field tag 1, `max_work_per_resume`. Only the public DTO and projection changed. The compiler-policy preflight matched, and the Arena reopened the retained Root from the admitted catalog. [Wire evolution](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md) · [Store upgrades](../../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)
- The maintainer used the generated dispatch switch and verified zero call and timer callbacks before KEEP. The running V2 module hash matched the prepared candidate and the stable image was byte-identical. The V2 client read an absent field from V1 and the populated value 128 from V2. The old client read the saved status, matched the uninterrupted V1 control on the next seven-work step, and reached the same four-hop result. [Dispatch switch](../../../../cdk-rsx/crates/cdk-rsx/docs/dispatch.md)
- A new publication advanced revision 535 to 536. Two attempts to resume the invalidated cursor returned `StaleCursor`. The saved status and stable image matched their snapshots after both attempts. The caller forgot the stale cursor and started a new search, which returned the new one-hop path.

## Package-consumer friction

The consumer guide led to the Hylix Quickstart for typed root composition and the stable provider teardown pattern. The Minima and graph guides supplied the owner and cursor semantics. The first native compile treated the cursor types as direct `graph` exports and tried to persist `std::vec::Vec<Session, Nyxus>`. The app fixed the imports to `graph::algorithms`, imported `GraphRead` for the preflight edge lookup, and selected the admitted `cdk_rsx_collections::nyxus::Vec` wrapper. The first PocketIC host assertion also assumed an ordinary object prototype. Normalizing decoded records with `structuredClone` let the runner compare the generated data while retaining `BigInt`. [Consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md) · [Minima foundation](../../../../cdk-rsx/crates/cdk-rsx-engine-minima/README.md)

The packaged example list covers Nyxus, Hylix and Chat. A compact Minima example could reuse the Hylix Quickstart's root and PocketIC scaffolding and show the full `PagedGraph`/Nyxus cursor composition, exact imports, and Arena reopening in one place. This trial required app and runner corrections. Both prepared builds and installed checks used the staged SDK and toolchain as shipped.

## Reproduction and identities

Unified commit `a24fde63b53d13ac3ce2fa940504b330c0c2b5d6`, SDK tree `325fc94eacb63dd97b37b53434d4c4e546ba176f`. The app resolved 72 dependencies, including 26 of the 61 staged SDK packages at 0.1.0 and both IC Wire packages at 0.34.0. Cargo resolution, vendor file checksums, staged SDK archives, and the app lock agreed. Toolchain `nightly-2026-10-15`, rustc `7df81381d027710708209f36b98d11b1c88f8d2e`, Cargo `3960fa69b`, LLVM 23.1.3. Both builds used compiler identity `8c141d62a22f136af7d3d2033d511a8b2b466e9117138ec43daeab63bdb133d7` on `wasm64-unknown-unknown`.

The app used `cargo metadata --offline --locked --format-version 1` and the packaged `build-app.py --offline --locked`. The first prepared build finished at 20:29:11 UTC and the first generated Wire response arrived at 20:30:08 UTC on 2026-11-29. V2 prepared at 20:31:16 UTC. The packaged verifier checked 1,643 records per original build. The PocketIC runner used the bound generated `.wire.ts`, runtime and codec from each prepared artifact.

Source, lock, installed skills, runner, and detailed notes are under ignored `playground/xx12-wave6/`. The original workspace is `/tmp/rsx-xx12-wave6.VImatU`. It contains `app/`, `frozen-v1/`, prepared stems `v1/explorer` and `v2/explorer`, `first-check.log`, `prototype-pass.json`, `package-closure.json`, `preflight.json`, and `keep.json`. The command below verified the original artifacts and replayed the installed checks on a fresh PocketIC instance.

```sh
./playground/xx12-wave6/scripts/replay.sh
```

| Evidence | SHA-256 |
| --- | --- |
| Staged archive receipt | `73fb5e6569c352617eebdd27fddfaca52f5f3f3323f80de09bcc130c0431b5ef` |
| Exact SDK bundle source manifest | `5f78ca0c7e9d005749949af4aee31b74d72c39874e0782012717507ec1b27607` |
| App lock | `6f8a8907ef7f697d5a8ca1919f2e193b53a58ff04c29dff6449a656e001f9911` |
| Selected package closure | `037c386a42acf34c5d11ccd5b14ab8d5fe5d986a6d820b6939a58333694ef690` |
| V1 prepared Wasm | `f5a3091b68be15426c07709ea012949819e334c81e1d788a5e40223cc381d6c3` |
| V1 manifest | `9b92ac3c10e8c1dfeb772a122e6b872be467a8f311bee8037f9870bc68775227` |
| V1 generated client | `16e6b9ab18158c29a2b5da2b7078c23782a585a69f0083513e6ae9890b600fa8` |
| V2 prepared Wasm | `01c96a83322dd3680410f5f60ceb25ee37172d990785de943558740716f0864d` |
| V2 manifest | `cb581dd0e01c0b2a2b74e92950eecf143a46cbb5ae6cbc68b6382b46b7d4f0e3` |
| V2 generated client | `6a9ee6c9ea021a1f34f7eec21c4ba248a3ec3898251ac4e0485352d20c3c22b1` |
| PocketIC executable | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| Runner | `ae2cf3741c816bd8131d8e77d2ac8b236a065ef6e313e65c1c50db6ea8294920` |
| KEEP result | `7a8c43b6e0ea5963eaac1eb4480e49cc7ec42cf576dd8a3543d210dbcca54496` |
