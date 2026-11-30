# Wave 7 packaged SDK application trials

Twelve fresh agents built separate portfolio apps from staged Cargo archives
and the release tools bundle. Each started in an empty ignored playground
directory and installed the skills into the application workspace. The SDK
source for the shared release stage is unified commit
`9bb086a9e2f57c54090861d06261638916d4cba0`. The stage uses the public Linux x86-64
PocketIC pin shipped with the consumer runner.

All apps start as prototypes. An assigned evolution scenario freezes and
populates a simulated local production V1 before preparing the candidate.
The agents preserve the original client, release lock, artifact, and
supported contracts for that exercise. The SDK and application builds stay
local throughout the run.

The team admits at most five active agents. The two model groups see the
same release inputs and authoring workflow. Their projects vary, so the
results measure SDK coverage and authoring friction across the portfolio.

| Portfolio app | Project | Agent |
| --- | --- | --- |
| 1 | Neighborhood forum | Sol 6.2 Max |
| 3 | Used-equipment marketplace | Astra 6.2 Max |
| 4 | Rental maintenance desk | Sol 6.2 Max |
| 6 | Local history archive | Astra 6.2 Max |
| 7 | Sealed procurement inbox | Sol 6.2 Max |
| 9 | Community hall bookings | Astra 6.2 Max |
| 11 | Civic services directory | Sol 6.2 Max |
| 13 | Support operations dashboard | Astra 6.2 Max |
| 15 | Courier dispatch network | Sol 6.2 Max |
| 16 | Public purchasing archive | Astra 6.2 Max |
| 19 | Product recall registry | Sol 6.2 Max |
| 20 | Event permit portal | Astra 6.2 Max |

Agents keep working notes alongside their ignored application source. This
directory records completed features, installed checks, failure
reproductions, and small SDK or skill improvements after review.

[Application portfolio](../app-trials.md#application-portfolio) ·
[Release consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md)

## Release inputs and control

Cargo verified all 61 SDK archives. The independent hash check matched every
archive and all 1,689 files in the tools bundle's source manifest. The
Git-free Quickstart passed a populated KEEP using the public PocketIC binary.
It retained all 34 scores, accepted fresh writes, and refused unauthorized
and malformed requests.

| Input or artifact | SHA-256 |
| --- | --- |
| Tools archive | `ff1d32486fc60575432bce80b315f57197610656770302b3b0e64ce88daabb0f` |
| SDK source manifest | `d75162de4b90ced07c59686afa74d20efd99767ce4a5fea9d3515704ce8b75d5` |
| Release inputs | `3cd1d35d6b15dd595e2cb2234bfb9a40a689bc15642b0908c11f49fab5f6a476` |
| Public PocketIC 16.1.0 executable | `b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db` |
| Quickstart prepared wasm64 | `9d1091ea765dcf75ad17eb6b7539bfd3e9793fcfd0f29c1cc27f55626f6c06bf` |

## Installed app results

| App | Installed result |
| --- | --- |
| 1 · Neighborhood forum | Populated KEEP retained 22 threads and 17 replies, with a 16-row board page tied on sort day. The original client decoded the same V2 reply as the new client. An independent installed replay passed. [Report](xx1-neighborhood-forum.md) |
| 3 · Used-equipment marketplace | A mock debit with an unusable reply left the sale pending. Reconciliation recovered the original receipt with one debit and one sale. Three distinct KEEP refusals preceded the drained upgrade and old-client readback. [Report](xx3-equipment-marketplace.md) |
| 4 · Rental maintenance desk | KEEP retained 22 work orders and the stable image. Both clients decoded the same 16-row page with nested optional fields. `Restrict`, `SetNull`, and a fresh work order passed after KEEP and in an independent replay. [Report](xx4-rental-maintenance.md) |
| 6 · Local history archive | A half-uploaded 2 MiB file survived an incompatible KEEP refusal and a supported upgrade. The original V1 client completed its upload and both clients recovered the replacement byte for byte. [Report](xx6-local-history-archive.md) |
| 7 · Sealed procurement inbox | The reviewer retrieved 32 exact ciphertexts, and independent HPKE clients both sealed and opened quotes. A 393,216-byte quote fit both directions under the ordinary Wire cap. An independent fresh install replay passed. [Report](xx7-procurement-inbox.md) |
| 9 · Community hall bookings | KEEP retained 18 receipts and 15 holds. The restored timer released one booking without an app update, and renewal at the deadline refused in both execution orders. An independent installed replay passed. [Report](xx9-hall-bookings.md) |
| 11 · Civic services directory | The installed Minima index matched all 99 seeded listings against an exact oracle. Replacement invalidated stale tokens even for a matching digest. An independent generated-client replay passed. [Report](xx11-civic-directory.md) |
| 13 · Support operations dashboard | Three queues accepted 18,810 observations. Both fresh builds passed 25 host comparisons and 38 expected refusals. A two-window merge matched direct ingestion. [Report](xx13-support-dashboard.md) |
| 15 · Courier dispatch network | The saved replay passed on the original prepared Wasm after fixing a Node fixture comparison. Reactor released the permit, retried the same bytes, delivered once per job in FIFO order, and drained all 29 jobs. [Report](xx15-courier-dispatch.md) |
| 16 · Public purchasing archive | An original reader resumed from its saved archive route after KEEP. The old generated client verified 44 signed records with 43 searchable awards. Both published replays passed. [Report](xx16-purchasing-archive.md) |
| 19 · Product recall registry | A duplicate-key recode rolled back completely. Supported KEEP moved 126 serials to Minima beside retained Hylix bulletins, and both clients accepted fresh writes. The isolated rebuild passed. [Report](xx19-product-recall.md) |
| 20 · Event permit portal | A pending timed wait retained the V1 execution, definition and deadline. V2 applied a different threshold and deadline to new work. The original client read both outcomes, and the clean rebuild passed. [Report](xx20-event-permits.md) |

All twelve lanes recorded a passing installed result on the staged SDK.
Eight exercised same-SDK KEEP with a populated baseline. Four exercised a
fresh installation. The final audit found registry locks in all twelve apps
and verified that all 61 archives and 1,689 recorded tools files still matched
the release inputs. The courier delegate stopped at an automated flag after
its app runner had saved a passing replay. The paired reports identify an
app assertion failure in the first run and identical SDK and Wasm inputs in
the passing run. [Courier evidence](xx15-courier-dispatch.md#classification)

## Repeated authoring findings

- **Keep local upgrade sessions alive during a build.** Seven lanes lost a
  populated V1 to the public PocketIC server's 60-second idle TTL. Existing
  read-only queries or the binary's `--ttl` option worked around it. Expose
  the existing TTL setting in the packaged session helper and show it in
  the build-between-phases recipe. Keep the default for short demos.
  [Forum](xx1-neighborhood-forum.md#authoring-findings) ·
  [Archive](xx6-local-history-archive.md#authoring-findings) ·
  [Permits](xx20-event-permits.md#authoring-findings)
- **Verify historical artifacts against their frozen app source.** Agents
  following the same-path KEEP recipe had to wrap the live-source verifier
  after switching from V1 to V2. Reuse the original completion marker,
  output hashes, and source receipt, with an explicit frozen app source
  location for the original input hashes. The currently active V2 build
  still uses live-source verification. [Purchasing archive](xx16-purchasing-archive.md#authoring-findings) ·
  [Maintenance desk](xx4-rental-maintenance.md#authoring-findings)
- **Close verified guide gaps.** Correct the existing DDSketch constructor
  row to include storage. Show a unit and non-unit constructor, a decoded
  record assertion, and the raw frame-cap error in the existing consumer
  recipes. The docs already describe byte-tagged retained enums. Include
  an optional collection descriptor and make the field path visible in the
  reflection diagnostic if practical. [Dashboard](xx13-support-dashboard.md#authoring-findings) ·
  [Directory](xx11-civic-directory.md#authoring-findings) ·
  [Procurement](xx7-procurement-inbox.md#authoring-findings)
- **Reuse maintained fixtures for packaged authoring.** Independent lanes
  assembled startup and ownership for Hylix/Ashroot and Minima, standalone
  Reactor, Takt pending-work KEEP, and certified Rechain archive readers.
  Smaller bundled paths through the maintained tests can remove repeated
  glue. Let a consumer install host dependencies beside the app so the
  extracted SDK can be shared read-only. [Recall](xx19-product-recall.md#authoring-findings) ·
  [Purchasing archive](xx16-purchasing-archive.md#authoring-findings) ·
  [Procurement](xx7-procurement-inbox.md#authoring-findings)

The installed results support the tested runtime contracts. The observed
failures were host orchestration, app or runner authoring, and documentation
or diagnostic friction. The lane reports preserve the limits of each proof.
[Follow-up tooling and example checks](follow-up.md) ·
[Version-only SDK package KEEP rehearsal](packaged-keep.md) ·
[Queued Reactor reply KEEP rehearsal](addressed-keep.md)
