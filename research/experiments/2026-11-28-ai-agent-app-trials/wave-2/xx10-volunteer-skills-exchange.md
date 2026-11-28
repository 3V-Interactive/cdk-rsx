# App 10 · Volunteer skills exchange

## Slice and installed result

Three community groups refer tutors and repair volunteers. A directory
controller publishes referrals with confidence scores. Public callers can
browse a group's referrals, see which groups referred a volunteer, or find
the volunteers two groups endorse with both original scores. The prototype
uses predefined group and volunteer IDs. The graph shares one logical ID
namespace for those roles and lives in one private Nyxus memory owner.
The declarative root attaches the owner through `module_memory!`.
[Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md) ·
[Nyxus graph ownership](../../../../cdk-rsx/crates/cdk-rsx-graph-nyxus/README.md)

Both canonical wasm64 builds passed on pinned PocketIC using their generated
IC Wire bindings. The host seeded 640, 456 and 3 referrals in reverse insertion
order and compared results with independent JavaScript maps. The largest group
crossed the graph's 512-edge native promotion threshold. The two largest
groups produced exact ordered pages across 20 and 15 queries. Their shared
search returned 394 matching volunteers with both weights across 53 pages.
The sparse search took 40 pages for two results and continued through empty
result pages. Each matching request loaded at most 16 edges per side, allowed
23 comparisons and returned at most eight matches. The largest observed work
unit count was 16 comparisons per page.

The trial fed the generated client a full 64-row legal batch and a full 32-row
page. The largest legal populated batch encoded to 195 bytes. Tests refused a
non-controller update, a mixed-validity batch, confidence above 100, excess
batch and page sizes, truncated Wire input, and a continuation presented for
the wrong group pair. The bad batches and truncated request left the previously
empty group unchanged.

The day-two change added controller-only withdrawal in the owner and at the
endpoint. A clean local install reproduced the baseline state. Withdrawing
group 0's referral for volunteer 521 removed the edge from both outgoing and
reverse results. The other two groups' referrals for that volunteer survived.
The match count fell from 394 to 393 and still matched the independent oracle
exactly. The graph revision advanced once. The old continuation returned
`StaleCursor`, and a newer continuation worked after a duplicate withdrawal
returned false. The outsider's withdrawal was refused. This was a prototype
reinstall exercise.

## What the agent learned

- The creation skill's Quickstart link supplied the private owner, generated
  views and root lifecycle. The canonical build and generated client links
  were enough to complete both runs with zero compiler or runtime debugging
  iterations. The Nyxus graph benchmark gave a compact example of composing the
  graph policy into the owning memory. Use Quickstart's current
  `module_memory!` form for the named attachment.
  [Creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
  [Quickstart](../../../../tests/canisters/quickstart/README.md) ·
  [Graph benchmark owner](../../../../benches/nyxus-graph/src/lab/memory/v1.rs)
- The exact graph guide explains `neighbors_into`'s exclusive anchor,
  `merge_neighbors`'s two consumed counts, and where the graph contract
  belongs. The app resumed from the last **consumed** edge on each side.
  Advancing to the last fetched edge would skip unconsumed candidates when
  work or result limits stop a page. Returning a continuation even with zero
  matches proved necessary in the sparse fixture. A short concrete example
  of a native public intersection with separate anchors and revision checking
  would help agents carry the host-side pagination rule into a real endpoint.
  [Graph authoring](../../../../cdk-rsx/crates/cdk-rsx-graph/docs/guide.md#bounded-algorithms)
- The standalone app reused the repository's PocketIC and provenance
  helpers and called the generated endpoint methods directly. Build and test
  outputs lived outside the app's source tree. Linking the exact graph guide
  from the creation skill makes this feature discoverable without copying
  the graph API into the skill.
  [Generated-client example](../../../../tests/pocketic/packaged-quickstart.mjs)

## Reproduction and provenance

Source was frozen from unified commit
`3909f1346a7d993ce1e56310e4844d0ae5dfdb84`, SDK Git tree
`693b4c89854bbdd94b365b7a4d92c468763bab36`, with pinned
`nightly-2026-10-15` (`7df81381d027710708209f36b98d11b1c88f8d2e`).
Each manifest covered 1,600 source inputs, including 1,589 under the SDK.
The SDK subset SHA-256 was
`672eabf5232fa7f8796fde7569605ddaaf8e5ee9181117c4a6a5147fee66a7cd`
over records sorted by SDK-relative path as `<sha256> <bytes> <SDK-relative path>\n`.
The host verified 1,620 input and output file hashes per run before install.
PocketIC 16.1.0 executable SHA-256 was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

| Artifact SHA-256 | First feature | With withdrawal |
| --- | --- | --- |
| Prepared Wasm | `4aaa80370a8df007b811d75a475ec12b09ddbcc243b63a2e8acc7641e37c4954` | `9d11f003ac762e6f1ac08520d44990b841725f97db7216990a88e303f74f1ecb` |
| Wire descriptor | `ab437feb2eabdaafee54392db678695189b0bd5a61602ee2dfde264e06305f3c` | `700240f591b41f210022b091baa3c48157e7b213ebef0317ce81e1ed491a1383` |
| Generated client | `294b4c7385e9623e04c69cfebe6f31d56b7ea913c703048d363f815632634aa2` | `534e1d49744c6afdfaf37243bb4e3338b40c8739f4d931653b7f521f806e347e` |
| Canonical source receipt | `861132402d900c77b75ccaa9acc9834f18f2b4f67e725cc8cb5d6faacb7b2686` | `df0c5915766ba19a09617baadafe54ad963ef603b4921a9b5944caaa0176464c` |

The private registry copy took eight seconds. Creating the app lock and
checking the two locked offline dependency sets took less than one second once
the seeded registry was available. The first build took 69.4 seconds and the
warm day-two build took 24.3 seconds. First generated-client calls took 3.7
and 4.0 seconds from install start. The full installed checks took 5.1 and
6.0 seconds from install start. These are setup and iteration observations
for one agent and a seeded cache.

With the archived SDK in `tmp/ai-app-trials-wave-2/source`, the app in
`playground/xx10`, and a prepared private registry, run the candidate locally
from the repository root. The first prototype omitted the withdrawal endpoint
and its owner method. The host runner detects the generated endpoint and adds
the withdrawal assertions when present.

```bash
wave="$PWD/tmp/ai-app-trials-wave-2"
lane="$wave/xx10"
app="$PWD/playground/xx10"
export CARGO_HOME="$lane/cargo-home" CARGO_TARGET_DIR="$lane/target"
export TMPDIR="$lane/temp" CARGO_BUILD_JOBS=4 CARGO_INCREMENTAL=0
source "$wave/source/tools/env.sh"
out="$(mktemp -d "$lane/replay.XXXXXX")"
python3 "$wave/source/cdk-rsx/tools/build-app.py" \
  --manifest-path "$app/Cargo.toml" --out-dir "$out" --name exchange --offline --locked
env -u RRT_PIC_SERVER_URL -u LD_LIBRARY_PATH -u LD_PRELOAD \
  node "$app/tests/run-local.mjs" --artifact "$out/exchange" \
  --pocket-ic "$PWD/tmp/pr-benchmark-server-download/pocket-ic" \
  --pic-state "$out/pic-state" --result "$out/result.json"
```
