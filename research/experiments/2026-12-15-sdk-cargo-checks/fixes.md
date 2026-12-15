# SDK regression fixes and qualification

This is the follow-up to the [15 December reproductions](README.md).
The SDK keeps IC Wire 0.34.10 and the 2 MiB default frame allowances.
No retained record layout, request encoding, or public package version changed.
These are local tests on Linux x86-64. Publication still needs version selection
for changed crates, including the SDK's vendored BLAKE3 package, and the
[populated release chain](../../../docs/release-keep.md) on the proposed archives.

## Wire clients

- [Registry tests](../../../cdk-rsx/crates/cdk-rsx-wire/tests/evolving_schema.rs)
  exercise both registration orders and preserve equal-definition deduplication.
  Fixed fields inside evolving records can reference their named recursive types.
- [Derive tests](../../../cdk-rsx/crates/cdk-rsx-wire/tests/wire_type_derive.rs)
  check adapter placement on an enum variant and its field, the length prefix
  and skipped generic markers. Bare `#[wire(bytes)]` now fails at compile time.
  Use `#[serde(with = "cdk_rsx::wire::bytes")]`. Recognized byte adapters
  also reject a competing `#[wire(as = ...)]` override.
- [Generated clients](../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#client-numbers-and-byte-buffers)
  use the global JSON parser and require the exact byte-array length.
  The SDK generator extends the two scalar float checks of the pinned runtime
  for explicitly marked plain Rust floats. Earlier descriptors and finite-only
  types still reject non-finite numbers. Regenerate clients to use the fixes.
  Retain original bytes when NaN payload bits matter.

I added the previously failing queries to a local Quickstart, built with local
Cargo paths, and invoked the generated client against an installed wasm64
canister. Fixed request to evolving reply and the reverse returned count 7.
The `JSON` method returned 7. A byte-adapted enum and a fixed field both
preserved `[1, 8]`. The client rejected the one-byte field before dispatch.
A generic ID with a skipped marker returned 123. A nonempty recursive
`Fixed<Tree>` returned both signs of infinity. The f64 query round-tripped
1.25, both infinities, NaN and negative zero. A separate TypeScript and
Node check covered the same float domains for f32 and exact byte limits.

## Storage and hashing

- [Reader](../../../cdk-rsx/crates/cdk-rsx-rechain/src/reader/mod.rs)
  requests the uncovered prefix before saved archive redirects. The new
  tests failed before the change. They check partial and zero acceptance,
  reopening, parent-hash recovery, both archive orders and single-row
  pages with request budgets of one and sixteen. The request counts
  against the existing budget.
- [Hylix](../../../cdk-rsx/crates/cdk-rsx-collections/docs/guide.md#hylix)
  now rejects ranges that would consume non-Copy keys. Pass `&low..&high`
  or a pair of borrowed bounds. Generic forwarders can require
  `KeyRangeBounds<K>`. The original owners still need retirement or a scope.
  Counting-provider, read-only and arena tests covered 128 frames with eight
  reopens. Recursive concrete and generic records now derive and retire.
- The [Nyxus graph](../../../cdk-rsx/crates/cdk-rsx-graph-nyxus/src/adjacency.rs)
  keeps assertions for the actual pointer width. Release library checks
  passed on wasm32 (16 and 32 bytes) and wasm64 (32 and 48 bytes).
- Both [subtree regressions](../../../cdk-rsx/crates/crypto/hash/tests/subtree.rs)
  passed in debug and release. Reset clears the offset in plain, keyed
  and derive-key modes. Splitting the largest u64 length no longer overflows.

## Build and packaging

Both builders include effective inherited workspace manifests. Changing only
the external workspace description invalidated the old CLI receipt before
rebuilding. Both Wasm images contained their respective descriptions.
The rebuilt receipt changed only the external manifest among 241 inputs.
Optional Takt documentation and skill selection passed offline.

An offline consumer using a packaged `cdk-rsx-sys` resolved `tracing = "=0.1.44"`
only under `cfg(not(target_family = "wasm"))`. This checked lock generation
and compilation from an empty consumer home with the staged directory source.
The same leased worker passed `native:cdk-rsx-sys` twice with a mode 0400
Git commit graph in its seed. A separate test changed the graph between runs.

The filename `build#123` now fails before generation because Node and
TypeScript disagree on URL-escaped module paths. Apostrophes worked in
both tools. Quickstart retained 143, wrote 145, retained 145 on its
second KEEP and wrote 147. This checks successive upgrades of the same
image. It gives no approval for cross-release upgrades.

## Repository coverage

I matched the task IDs from the [ten suites](README.md#repository-suites)
across the following clean, unchanged runs. All 438 distinct tasks have a
passing result. Each row describes its own source revision.

| Commit | Selection | Result | Results JSON SHA-256 |
| --- | --- | --- | --- |
| `a9f1047094fc41ded5e1d86a4db662dc4b71e8c5` | All except integration | 421 passed, 7 stale source pins | `76dacd103c8c1902c92c2bcbf742f4cb622b7364e8bfb10578dfb23223cbf8f0` |
| Same | Integration and prerequisites | 11 passed, including all 14 RRT workload cases | `2a8cb1894cbacf736b70ccaed78f17ae854cdfcdf71296e74c62bf9f4f45db6e` |
| `315ea206569b3c06c57726001706db6862778401` | Wire, macros, host clients, authoring, static and release docs after the adapter check | 15 passed | `3011857dbe2e1248219639c0113f28a3c484512c2ca9ca19c677891156595a10` |
| `4c17410866b6ef4c6dbc60bef7461369ec8d39a1` | Verification, proof audit, static, tooling after updating the verification inputs | 236 passed, including all seven retries | `276989c832ceabf809898d9dc86b59c49a5325784ca585a62449dda85325779a` |

The first two runs share a Wire runtime prerequisite. The third followed
`npm ci --ignore-scripts --prefix tests/pocketic` in a fresh checkout after
an initial attempt lacked host dependencies. The fourth has the same SDK
tree as the third.

The new Hylix range trait and re-export changed two full-file hashes.
All 185 selections from the seven affected adapters still matched. The
verification tools now recognize the concrete derive output and include
the recursive-record migration test. I checked the 18 selected items in a
fresh compiler expansion, including reversible observer insertion, and
ran the six native owner and seven migration tests. These are native and
verification-tool checks. Historical formal results retain their original
scope and source identities. No new solver result is claimed.

Rustfmt passed for the changed Rust files. A separate Clippy check over
ten affected crates reported 53 existing errors in vendored BLAKE3 on
both main and the final SDK. With lints capped at warnings the comparison
of file, diagnostic code and message found no additional diagnostics.

## Matched Heavy16

All three [Heavy16](../../../benches/rrt/README.md) runs finished the
same work with identical replicated and query accounting, simulated
latency, cycles and memory capacity. Each processed 18,000 roots, 1,200
children, 594,000 steps, 202,800 task attempts, 180,000 endpoint messages,
27,600 dispatches, 360,000 Wire items and 2,418 physical calls. The auditor
checked 44,216 trace entries and 1,024 canonical blocks. No rejections,
traps, reoffered frames or execution errors occurred.

| Measurement | Main and both fixed images |
| --- | ---: |
| Replicated executions | 25,041 |
| Replicated instructions, including page charges | 94,810,626,822 |
| Included page instructions | 47,787,360,000 |
| Accessed / dirty 64 KiB regions | 317,201 / 280,141 |
| Query executions / instructions | 19,175 / 8,908,251,746 |
| Query page instructions / accessed / dirty | 7,921,280,000 / 99,016 / 0 |
| Complete cycles | 365,378,032,644 |
| Arrival and drain / maintenance rounds | 48 / 0 |
| Workflow admission through completion p50 / p95 / max (ms) | 4,800 / 11,400 / 18,600 |
| Root receipt through completion p50 / p95 / max (ms) | 4,800 / 12,000 / 19,200 |
| Heap / stable capacity after drain (MiB) | 481 / 0 |

All five lifecycle checks passed for each image. Both 60-root loads
drained in 13 rounds. Pending work blocked KEEP without state loss,
the wait finished over 101 rounds and the drained upgrade succeeded.
All 129 workflows succeeded. This uses same-image KEEP on each build.
The workload does not measure application-specific archive gaps,
committed 4 KiB heap delta or real mainnet throughput. The local process
took 536.2, 513.1 and 539.7 seconds respectively on a shared host.

### Source and replay

I used the [default Wire replay](../../benchmarks/heavy16/bench-2026-12-15-wire-03410.md#build-identities-and-replay)
with Nyxus, wasm64, seven Cargo jobs, separate clean checkouts and fresh
private outputs. Keep the lifecycle output below the checkout, for example
`--output="$PWD/benches/rrt/tmp/checks"`. The runner refused the initial
out-of-tree output directory, so I ran lifecycle with the same prepared
images and that in-tree location.

The compiler was nightly-2026-10-15
`7df81381d027710708209f36b98d11b1c88f8d2e`, Node 24.22.3 and
PocketIC 16.1.0 SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The SDK content digests use [the same sorted triples](README.md#reproduction-scope).
I checked the SDK files against Git and rehashed all local build inputs.
The Wire descriptor SHA-256 was
`c913f4566effbae415a2d6522287b0d336ddd844cb88f1ede231beda42704ba2`
on all three builds.

| Identity | Main | First fixes | Final SDK |
| --- | --- | --- | --- |
| Unified commit | `717b3f9886274b7b84df34e9be0c4e7540d1e83b` | `a9f1047094fc41ded5e1d86a4db662dc4b71e8c5` | `315ea206569b3c06c57726001706db6862778401` |
| SDK Git tree | `946325a40662aebe65c2321bdd7582cc46bd49f4` | `2cde1446998a098de7a977bc56528f5dda7b6052` | `f8eb4dbb96c2baed28a5835d9e8869e70d130b53` |
| Tracked SDK digest (1,772 / 1,776 / 1,776) | `61f90a7e43460fb115d7cf7ff8e7ce1dbdcf4a3a610fa800629818b0c8400871` | `d2d8c50c334b7908bec1a305d19b47230f18a8cd43ecb861949678234f84c7c6` | `1b387350a6abf593b1bef78bcd958c047b763e4cca8861309f5b33b09565de8d` |
| Built SDK digest (1,751 / 1,755 / 1,755) | `6e5fdf239eb49dc5f303dd75b3f80abcaa31ed35db7ce8e8453351a94cca2cb1` | `bb3636d408b8877832e017aac23e675ab61446168c6bed65f90c1fa338122c3d` | `e64a71476ecfdfd32857847b265a738122b2b367a3def311fb0e41bd98280c0d` |
| Audit source closure (1,837 / 1,841 / 1,841) | `3d55a7c72364b02d9913372669ec1b8440f35fb0914916c2c373cce4090808a3` | `d4e3e71b85afb3cbb9646e170c9f0848912ed635395df6e6b92d613f33f47daa` | `6c007dea750f8fdaf7592d6a93a31cd5bd6479982e7677037b176510c19ebd47` |
| Prepared Wasm | `0eac8b2b63391fd0dbb9034363b4c83d16ab234743b0d9d1c9b860f201509386` | `9eff3cc755d5aa430c002b7af00fce416cbc4afe0ca5f1e57da92a2efa1b88bd` | `5a8125ad7bbbdf28054153ba7d5485eec30efc9a157491af68b7b1fec5c8948d` |
| Heavy16 result | `3c9d8427bf0730d6e910532fdef8aa4b11fbbef45efaebbaed62fb43bf7530ba` | `c0b2f0170ac0f8355f23422b15025c90e0800459584285e97a840314dbc8d9cf` | `26c3ef7b5c40188da037ab4af217d9a647e7d4dea3f835e8f7848f709d3a35ba` |
| Lifecycle result | `39e5231aa8795ad840ebef3d81cfa8060553e53b039b8fd0bc3fe55ed5ee652e` | `b038c257830138cd7c47f06881a81722aa5595073eb2df52c53d151bb7ae5dfd` | `29b85e81d079722870f4ccaa736634c8a1307073bc409ac4c1652e646dbf56ba` |

The installed Wire query probe on the final SDK used a smaller set
of 222 SDK inputs with digest
`05118241d73c48f0726763af47f227f7c23e84c389136d220f139bf88178af55`
and prepared Wasm SHA-256
`49a50426a8ff9f812382c654460aca911c39e62bfe97d818fb5a27888956ad6e`.

The separate IC source review used commit
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Reader's extra prefix call
uses a request slot and its response executes a callback. The IC charges
for appending and performing calls and for stable copies. Linux 4 KiB
tracking, Wasm growth and deterministic 64 KiB region charges have
different meanings. See the IC sources in
`rs/embedders/src/wasmtime_embedder/linker.rs`,
`rs/execution_environment/src/execution/response.rs`,
`rs/embedders/src/wasm_utils/system_api_replacements.rs` and
`rs/memory_tracker/src/deterministic.rs`. These explain the accounting
model. The measured binary is identified separately by its digest.

## Packaged rehearsal

On `315ea206569b3c06c57726001706db6862778401` I ran the
[packaged SDK driver](../../../tests/tools/rehearse-packaged-sdk.py)
with `--all-packages --cli`, a fresh output directory and the same
PocketIC executable. Stable Rust 1.100.1 built the CLI. The canisters
used the pinned nightly. The rehearsal rebuilt 67 archives locally
at the existing versions. I rechecked the 67 package digests, 1,881
extracted files, 331 embedded SDK lockfile checksums and the input
and output records of all seven prepared images. Cargo warned about
the already locked, yanked `pin-project-lite 0.2.17`.

- Quickstart passed fresh install, refusal checks and both KEEP steps.
- Ashroot V2 reindexed the original data. V3 recoded it with the V2
  insert retained. Clients agreed on relationships and indexes.
  Rejection preserved the old rows and indexes and allowed another write.
- Takt retained 24 permit decisions and accepted a new submission.
- Rechain retained nine notices, checked 64 records through both clients
  and published the final tip.

The tools bundle SHA-256 was
`de0dac4ba1a4521f2b157e5e8d193bc200eba29ca6d615b7029e46baf99caeea`.
The example report SHA-256 was
`166ed9011ccb649469c2c4e2dfbfac661d2f2dc8005a1c3bcd89807c8260a63c`.
