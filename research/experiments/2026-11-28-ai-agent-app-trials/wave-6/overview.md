# Wave 6 packaged SDK application trials

This wave tests how fresh agents use the SDK's staged Cargo packages,
version-matched tools bundle, and project-local skills. Each agent builds a
usable slice of one portfolio app in a Git-free workspace and keeps its
source, runner and working notes in a separate ignored playground directory.
The apps start as prototypes. Lanes testing evolution freeze a populated
and supported V1 locally before preparing V2.
The courier lane used the slot freed by the signed registry.
[Application portfolio](../app-trials.md#application-portfolio) ·
[Consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md)

## Release inputs

The all-package rehearsal started from a clean detached checkout of unified
commit `a24fde63b53d13ac3ce2fa940504b330c0c2b5d6` and SDK tree
`325fc94eacb63dd97b37b53434d4c4e546ba176f`. Cargo verified all 61 archives.
An independent hash check matched all 61 archive checksums and all 1,688
files in the tools bundle's source manifest. The tools archive and shared
source replacement are built by the normal release stager.
[Release rehearsal command](../../../../docs/building.md#rehearse-the-quickstart-release)

| Input | SHA-256 |
| --- | --- |
| `cdk-rsx-tools-0.1.0.tar.gz` | `96fb851d4e9ce4c056005bb42b1b2816ec35e32970c2613b403e3d751fe5b987` |
| `SDK-SOURCE.json` | `5f78ca0c7e9d005749949af4aee31b74d72c39874e0782012717507ec1b27607` |
| `release-inputs.json` | `73fb5e6569c352617eebdd27fddfaca52f5f3f3323f80de09bcc130c0431b5ef` |
| PocketIC 16.1.0 executable | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

Each app has its own Cargo home, target, build artifacts and PocketIC
session. The pinned compiler is Rust `nightly-2026-10-15` at
`7df81381d027710708209f36b98d11b1c88f8d2e`. The installed target is
`wasm64-unknown-unknown` and the generated clients use IC Wire 0.34.0.
The source-replacement registry is populated from the verified local
archives.

The archive listing found 37 of 61 packages without root-level license or
notice text. The release artifact review still needs to check each package's
license and attribution payload against its declared terms.

## Packaged Quickstart control

The generated standalone Quickstart resolved 23 SDK packages from the
staged registry. The bundled host runner used Node 24.22.3 and verified
1,640 build inputs and outputs. A populated KEEP retained the constructor's
initial score and all 33 seeded scores. Permission and malformed-input
refusals passed, and the client made a fresh write after restore. Prepared
wasm64 SHA-256 was
`20a5b0decf1a8d8ba75c5f666a7cfed8c7a2860f67e22dfed910b659143b0177`.
[Quickstart runner](../../../../tests/pocketic/packaged-quickstart.mjs)

## Installed app results

| Portfolio app | SDK packages | Installed result |
| --- | ---: | --- |
| 2 · Cooperative grants DAO | 27 | The original client verified all 17 certified records and its award view kept reading after an auxiliary note. Its authoritative budget projection stopped at the new reserve. V2 replay and live retained balance both reached 500,000 credits. [Report](xx2-grants-dao.md) |
| 8 · Signed release registry | 29 | The app resolved the optimized BLAKE3 and Dalek packages. An independent client verified 35 seeded releases plus a fresh release. Unauthorized, tampered and duplicate submissions were refused. [Report](xx8-signed-release-registry.md) |
| 12 · Component dependency explorer | 26 | KEEP preserved a partially advanced BFS cursor over a 535-edge Minima graph. The original client resumed to a verified four-hop path. A graph edit refused the stale cursor and a fresh search found a one-hop path. [Report](xx12-dependency-explorer.md) |
| 15 · Courier dispatch network | 25 | Separate depot subnets admitted a partial prefix and retried the exact exchange after a malformed ACK. The busy depot recorded eight FIFO jobs once each and the quiet depot made progress while busy work remained. Callback and transport accounting drained. [Report](xx15-courier-dispatch.md) |
| 19 · Product recall registry | 27 | A deliberate Recode failure preserved the V1 module and stable bytes. Supported KEEP moved 34 serial rows from Nyxus to Minima beside the retained Hylix bulletins. The original client still read matches and a new recall succeeded. [Report](xx19-product-recall.md) |
| 20 · Event permit portal | 28 | Running KEEP retained a V1 review with its original policy, deadline and wake. V2 applied a stricter threshold to fresh requests. The original client read a populated V2 reply, and a reverse upgrade refused while preserving the pause. [Report](xx20-event-permits.md) |

## Independent replay

All six saved runners passed in fresh PocketIC instances using their
original prepared artifacts and generated clients. For each retained app,
the installed skill bodies and locked SDK package checksums matched the
staged archives. The tools manifest and all 61 archives still matched
their hashes after the replays.

## Authoring findings

- The packaged examples lead to Nyxus, Hylix and shared Reactor startup.
  Two lanes still assembled Minima lifecycle wiring from library source
  and separate guides. A compact mixed-engine example can reuse the
  Hylix Quickstart's root and host runner to show one stable authority,
  Minima reopen, and a populated owner conversion with rollback.
  [Dependency explorer report](xx12-dependency-explorer.md#package-consumer-friction) ·
  [Product recall report](xx19-product-recall.md#package-guidance-and-corrections)
- Recall and permits both needed to handle the displaced owner returned
  by `ChildSlot::attach`. The permit restore also needed const-evaluated
  catalog construction. A short Store restore example can make both
  requirements visible before the first canonical wasm64 build.
  [Recall conversion](xx19-product-recall.md#package-guidance-and-corrections) ·
  [Permit authoring](xx20-event-permits.md#authoring-friction)
- The Takt and Rechain skills lead to their owning guides. The complete
  pending-definition and certified-reader fixtures are linked outside the
  tools bundle. The permit lane reconstructed the scoped factory and
  startup sequence. The DAO built a Node verifier that needs the released
  fixed-payload tuple wrapper and the precise V3 header core. Reusing the
  maintained fixtures and verifier in the bundle would make these paths
  reproducible from the release files.
  [Takt authoring](xx20-event-permits.md#authoring-friction) ·
  [Rechain verifier findings](xx2-grants-dao.md#authoring-findings-and-replay)
- Point the app creation skill to a unit constructor alongside the typed
  constructor example. Use the actual generated DTO types in the host
  recipe to show optional values and decoded records. The signed registry,
  recall and permit lanes encountered these integration details while
  wiring their first installed client.
  [Signed registry corrections](xx8-signed-release-registry.md#authoring-and-recovery) ·
  [Recall client corrections](xx19-product-recall.md#package-guidance-and-corrections) ·
  [Permit client corrections](xx20-event-permits.md#authoring-friction)
- The standalone Reactor lane combined the typed root with transport hooks
  from Chat and the standalone APIs from the resolved Reactor package. A
  packaged request-and-reply example can reuse the callback fixture and
  shipped runner. Show the facade's `#[cdk_rsx::dto]` in the example so the
  peer type compiles for both native metadata and wasm64.
  [Courier package guidance](xx15-courier-dispatch.md#package-consumer-guidance)
