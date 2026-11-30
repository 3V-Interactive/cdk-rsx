# Component dependency explorer

A maintainer can register dependencies and ask whether a package depends on a
library, with the shortest unweighted path length. The prototype uses reverse
adjacency in a Minima `PagedGraph`. A root-attached Nyxus owner retains the
provider's `Root`, the graph descriptor, and at most three active
`BfsCursor` values indexed by app-generated IDs. Each update borrows one
provider and workspace for the call. Both variants use disposable local
installs. The day-two feature changes graph revision handling inside the app.

## Installed checks

Both installed runs passed on the pinned local PocketIC. Each runner verified
1,620 input and output hashes before installation.

- The fixture registers 17 dependencies over a 24-package domain. It includes
  an eight-way fanout, diamonds, a cycle, and a separate disconnected branch.
  The generated IC Wire client compares each of the 24 package IDs and
  distances with an independent JavaScript reverse BFS.
- The baseline stops a four-hop search across updates at three work units,
  one neighbor batch and two freshly loaded edges per turn. After the initial
  pause it needed 22 resume calls. The app refused a graph edit while the
  search remained live.
- The day-two variant permits graph edits with open searches. Re-registering an
  identical edge preserves the revision and keeps the open cursor usable.
  Adding a direct dependency increments the graph revision and rejects the
  old cursor on repeat resumes. A fresh search finds the new one-hop path.
- The oracle checks caller guards, malformed Wire, unknown IDs, invalid
  construction and turn bounds, the three-cursor admission cap, zero budgets,
  distinct visited and frontier capacity stops, terminal retirement and
  explicit cancellation. The app treats budget and capacity stops as
  inconclusive.

## Authoring findings

The creation skill linked Quickstart for the root and service envelope, the
Minima benchmark for the single provider, and the graph guide for the
persisted cursor contract. The first lock command was issued before
`src/lib.rs` existed, so Cargo reported that it could not find the library.
The first canonical compile then failed during native descriptor compilation
with E0599 for the guessed `Arena::descriptor()`. The Minima benchmark
initializer and provider guide show `arena.root()` to retain the Root and
`Arena::open(memory, root)` to rebind it. The baseline built after that
single correction.

The initial host runs used server-state folders nested below their result
folders. Both servers opened HTTP ports, but their instance lists stayed
empty. The unchanged runner passed with `RRT_PIC_STATE_DIR` pointing to a
short private folder. The benchmark guide documents that setting.
[PocketIC state path](../../../../benches/rrt/README.md)

The graph guide explains the two sets of bounds but has no end-to-end
canister example of moving one cursor through several updates. The shortest
route was to pair its persisted-continuation section with the native graph
algorithm tests and the benchmark's private owner example. A cross-link from
one to the other would let a new author find both the constructor and the
installed provider pattern. The SDK reports a stale cursor as
`InvalidInput("stale graph cursor")`. The app maps that exact case to a Wire
refusal and aborts unexpected provider failures. A typed stale error would
let callers preserve that distinction without matching the message.

[App creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
[Quickstart](../../../../tests/canisters/quickstart/README.md) ·
[Minima owner initializer](../../../../benches/minima/src/tables/memory/mod.rs) ·
[Minima provider](../../../../cdk-rsx/crates/cdk-rsx-engine-minima/README.md) ·
[Graph continuations](../../../../cdk-rsx/crates/cdk-rsx-graph/docs/guide.md#persisted-minima-continuations) ·
[Native algorithm tests](../../../../cdk-rsx/crates/cdk-rsx-collections-minima/tests/graph_algorithms.rs)

## Inputs and replay

Built from unified commit `3909f1346a7d993ce1e56310e4844d0ae5dfdb84`, SDK
tree `693b4c89854bbdd94b365b7a4d92c468763bab36`, target
`wasm64-unknown-unknown` and compiler `nightly-2026-10-15`. Both canonical
manifests declare 1,600 source files. The SHA-256 of the 1,589 SDK source
records sorted by SDK-relative path and formatted as
`<sha256> <bytes> <SDK-relative path>\n` is
`672eabf5232fa7f8796fde7569605ddaaf8e5ee9181117c4a6a5147fee66a7cd`.
PocketIC 16.1.0 SHA-256 was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| App features | Prepared Wasm SHA-256 | Canonical build | Install to first generated call | Installed check duration from install start |
| --- | --- | --- | --- | --- |
| Default | `facd5f0e4b8237f470014ce01e0624fba5a06ce7e4d29b24ac30d957fe92b0e9` | 36.7 s | 3.13 s | 6.44 s |
| `day-two` | `4d0dd5e4e085b017587fcb57c9371f5ed1435423da9acc588c9a53c3ce0e2503` | 25.4 s | 3.18 s | 6.06 s |

The baseline build time is from the retry with the native dependencies
already compiled and a cold Wasm target. The day-two build reused the same
target. The runs used a seeded registry copied into a private Cargo home. The
two artifacts have byte-identical Wire descriptors, clients and codec/runtime
modules. Descriptor SHA-256 is
`7dc372a2c45630527e2258246f8b5d8eb8405cd82961f9ef6d23465da4abe588`,
client SHA-256 is
`b60f28f3bdb698b2f60328378d0295b77eb2a088a77cad05f9602812a162ec74`,
and the host-runner source SHA-256 is
`382233ab99e83764f5dc8785ebfeebfb8a7ce67932c4c2378dbc3af6546c0326`.

From the checkout, use the pinned SDK snapshot named by the lane manifest
and a private seeded cache. Each invocation below requires fresh paths.

```bash
repo="$PWD"
app="$repo/playground/xx12"
wave="$repo/tmp/ai-app-trials-wave-2"
lane="$wave/xx12"
run="$(mktemp -d "$lane/replay.XXXXXX")"
export CARGO_HOME="$lane/cargo-home" CARGO_TARGET_DIR="$lane/target" TMPDIR="$lane/temp"
source "$wave/source/tools/env.sh"
cargo fetch --locked --offline --manifest-path "$app/Cargo.toml"
cargo fetch --locked --offline --manifest-path "$wave/source/cdk-rsx/Cargo.toml"
python3 "$wave/source/cdk-rsx/tools/build-app.py" --manifest-path "$app/Cargo.toml" \
  --name explorer --out-dir "$run/artifact" --offline --locked
RRT_PIC_STATE_DIR="$lane/pic-run" \
env -u RRT_PIC_SERVER_URL -u LD_LIBRARY_PATH -u LD_PRELOAD node "$app/tests/run-local.mjs" \
  --root "$repo" --stem "$run/artifact/explorer" \
  --pocket-ic "$repo/tmp/pr-benchmark-server-download/pocket-ic" --result "$run/result.json"
```

Repeat with `--features day-two` on the builder and `--day-two` on the Node
runner. App and runner source remain in ignored `playground/xx12/`.
