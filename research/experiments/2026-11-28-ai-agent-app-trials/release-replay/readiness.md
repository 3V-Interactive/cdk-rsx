# SDK release consumption and evolution readiness

The package work starts from the outside-checkout Quickstart rehearsal. The
evolution work uses separate local proof points for Takt execution and Rechain
public history. A frozen application and client simulate the first supported
production release in each fixture. [Packaged Quickstart baseline](packaged-quickstart.md)

## One source for skills and guides

The facade package owns the skill folders. Checkout discovery uses directory
links under `.agents/skills/`. The release bundle carries those same folders
and generates a standalone Quickstart manifest from the maintained fixture.
Project installers copy selected skills. Agents use Cargo's resolved package
paths to read the guides and source that match the app's dependency versions.
The creation and maintenance skills point to those guides, and the Takt and
Rechain skills route the separate evolution tasks.
[Release consumption guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md)

The outside-checkout Quickstart resolved all 23 staged SDK archives. Its
manifest came from the shipped `examples/quickstart` and selected registry
versions. The installed creation skill matched the one in the resolved facade
archive. The rehearsal opened Store's guide using the resolved package path.
GitHub CLI also installed the skill into a new project with no Git checkout.
PocketIC accepted a populated KEEP with 33 scores, preserved all values, and
passed fresh writes and refused calls. An independent replay used only the
bundled host files, their npm lock, the prepared artifact and the pinned
executable. It verified 1,628 build input and output hashes.
The final single-command run also built and installed with the complete
bundle, verified 1,629 build input and output hashes, and passed the same
client, retention and refusal checks.

| Quickstart input | SHA-256 |
| --- | --- |
| Build SDK tools bundle | `ad1c5cc516a109b4242b98edf6023449f94c95c51900f7755fd6efbf19811bea` |
| Build bundle source manifest, 1,624 files | `37f9776f5982dbcfa791724d09b4de8da8f7cfb4e6a31dedbab5814bd2a2e1cc` |
| External app lock | `a8edfcda8d61cb9fb31cc3040f9d9171f7beb1367ce5adaefe4006bcdc88d477` |
| Prepared wasm64 | `8a412cfd04f27e31bba1c2b4fc0a5e9c836ff3bd2d8c0cfc850b11d0925953ae` |
| Host replay bundle | `0a438e89668a4b8f07821fc9414538184892de020ddfa2f21535ead403821268` |
| Host bundle source manifest, 1,632 files | `1bfe4a38ae1e52166dfe60fb6d21c3909dfb614b18785fdc8c7e67e92b737113` |
| Creation skill | `27db0340e0de5013350a637e37dcd1e7ed9b9ad3055d7930385fc12a3dfc98cf` |
| Final single-command app lock | `794573356aa109b7e3a40111ccec9dea49cef8abd8571e83115204aed129fa2d` |
| Final single-command wasm64 | `1fd5fc90ebc39b281c9b590ab677996510e21d44bf50ff1f30586d8174dd1d59` |

The orchestration rehearsal verified 30 normalized archives. Versioned
manifest edges make the internal dependencies resolvable after Cargo drops
checkout paths. The package lock verified stock registry BLAKE3 1.8.7,
`ic-certification` 3.2.0 and LZ4 0.14.0. The unchanged Chat fixture prepared
wasm64 with default IC Wire. Its optional Reactor Tripwire dependency
closure was checked separately. That feature changes the transport entry
helpers, so enabling it in the ordinary Chat build exposed a fixture mismatch.

Cargo normalization also merged the LZ4 wrapper's path dependency and
independent stock comparison dependency. Moving the two interoperability
cases to the existing benchmark oracle preserves the comparison and removes
the duplicate import from the published wrapper. Both cases passed.

| Orchestration input | SHA-256 |
| --- | --- |
| Build SDK tools bundle | `15688b457ea6496dd0bc2a571dbd949da03bb562116b33dfc9f8cc1bffa29b96` |
| Source manifest, 1,625 files | `713ad9ec2f5277b325d396d5abd41dbc9b57a05c7eda6f72afcc773a01ce5cce` |
| External app lock | `8f8da0daf646e62ac5b9328a8089c1bacfb572720e60188a9754bdac921d095a` |
| Prepared default IC Wire Chat Wasm | `ba8108844ff5ca6c0124c5448efc1e5f3f561f0ec5181e13046e30382be12d76` |
| Chat Wire descriptor | `573aa0447359288c8ea7868cf5de99add7b12b34fc9cff95b62c07bd42b48e2e` |

The package evidence comes from base `b9a4322fbc25b43848c26affbb3565f62556dacd`
with the release changes applied. Registry-side metadata and publication remain
release tasks. The Chat check qualifies packaging and canonical preparation.

## Takt and the physical callback boundary

The supported local-work gate can retain a pending timer without holding a
Rust future across KEEP. The old root must still pass the SDK callback,
executor, timer and provider checks and the Reactor and scheduler shutdown
checks. Pre-upgrade runs in the installed old image. A newer image cannot
retroactively give the original image a safe teardown.

The IC source review used Git revision
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. An outstanding callback saves a
Wasm table index and environment. The replica invokes it against the current
execution state, which install replaces. This SDK registers a Rust-owned
callback environment. Retaining its heap bytes gives no contract for invoking
it in a successor. Management KEEP can run while the canister is Running
when the old lifecycle admits it. The reviewed replica revision and measured
PocketIC binary are different inputs.
[IC response execution](https://github.com/dfinity/ic/blob/49a94778d9aff90139cadc4f9c14b98b2aae42a4/rs/execution_environment/src/execution/response.rs#L1331-L1376) ·
[Management upgrade contract](https://docs.internetcomputer.org/references/ic-interface-spec/management-canister/#ic-method-install_code) ·
[SDK callback registration](../../../../cdk-rsx/crates/cdk-rsx/src/call.rs#L950)

Two installed replays passed all four side-by-side checks. KEEP admitted the
frozen predecessor while V1 was waiting on its original deadline. Its unchanged
client still read the old execution and terminal result. V2 started a fresh
execution under a separate namespace on the shared scheduler. Both versions
survived another KEEP while waiting and an undeclared downgrade rolled back.
Each resumed at its original deadline and completed under its own definition.
The existing typed carrier conversion also passed all five installed checks.
[Installed fixture](../../../../tests/canisters/rrt-cold-migration-probe/README.md#run-v1-and-v2-side-by-side)

| Takt input | SHA-256 |
| --- | --- |
| SDK source closure, 1,590 files | `0f8abe3d235459cb549a9babb051d8f0ad27ffd34d20f83ec5bbe8299f489540` |
| Test source closure, 261 files | `785ed6feb678e404395a1823dda92c6572a1b42b8cbd80b78f267c0334417206` |
| V1 wasm64 | `c383de49c156ed55189192a15b777368ef94566e344631791d3a56e06ec73da0` |
| Side-by-side successor wasm64 | `1c37418608c70f7a3c1649aa211611da062efaad385f02c98d5c475c88a183a8` |
| Carrier conversion successor wasm64 | `01b3f22df4abc255ef62ac4586263adfcfd61a0c770429049074488b77c15341` |
| Side-by-side runner | `e77af9c10ba12349cf3bb9f437ce2570365716fc7d2ac1a25dce7ce5ab8a1a97` |

The frozen build used base `b9a4322fbc25b43848c26affbb3565f62556dacd`, SDK tree
`2b72d07fb596d69847ec154250f57358c71002c4` and the test fixture overlay. Each
side-by-side artifact verified 1,871 build input and output files. Closure
hashes count sorted `sha256 bytes path` records at repository-relative paths.

A next addressed profile could start with ordinary Reactor response mailboxes
whose requests have already been acknowledged. Each retained mailbox must
match exactly one saved Takt attempt, address, peer and route. Keep other
transport work and physical callbacks drained. Release transient bindings
after validation, then rebind both definitions and install watches on the
same addresses before the controller starts. This would also have to check
ready and pending mailboxes and reject unmatched or uncertain work.
Coordinated events have an additional producer and address mapping to restore.
These are design inputs for a later runtime rehearsal.
[Workflow evolution](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md)

## Rechain record compatibility

The maintained scenario uses one stable record-family envelope around
per-kind IC Wire payloads. V1 can project transfers through unknown auxiliary
kinds that its contract marks as irrelevant. An unsupported economic effect
stops that projection. The certified hash and archive retention operate on
the complete original bytes. A supported V1 client and indexer provide
controls for a V2 payload field that is actually present and for added
actions. [Record evolution](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/history-evolution.md)

The first installed transfer exhausted the fixture's 1 KiB inner Wire
allocation allowance. The final fixture uses a 32 KiB allowance with the
same 24-byte body and 32-node caps. A native check encodes and reads the
maximum-width fields at those limits. This was a budget choice for the app's
payload codec.

All five installed evolution checks passed in the fixture run and independent
replay. The V1 archive and indexer kept
their original images, and the V1 generated client called the V2 source.
V2 read the old transfer with its memo absent and returned a new transfer
with a present memo that V1 ignored. The old indexer refused altered bytes
for an unfamiliar note in the V1 archive, then advanced through the intact
note and reached the signed tip. It stopped at an unfamiliar required fee.
The V2 indexer replayed both new kinds and reached the new signed tip. A
malformed known record stopped its batch before the valid leading transfer
could change projected rows. All four checks in the original archive runner
also passed with the V1 artifact.

The V1 build physically omitted `records/v2.rs`. Adding that file let the
same frozen envelope and V1 source build V2. Both source receipts checked
the file's expected presence or absence. The snapshot started from
`b9a4322fbc25b43848c26affbb3565f62556dacd` and used its SDK tree plus the
fixture overlay. The host verifies the subnet certificate, canister scope,
certified witness root and Reader hash and index. The local certificate
verifier uses the PocketIC world without wall-clock freshness checks.

| Rechain input | SHA-256 |
| --- | --- |
| V1 build closure, 1,851 files | `6ce14939d66a40256d9cfb240a0da7433ad66fb1f55621f77d111bc1b98c6708` |
| V2 build closure, 1,852 files | `a99f34515ec6f0ae132672efb35d8b35f7763f9b88b963480a5c0c3119aa66ce` |
| V1 wasm64 | `bd35edbf085e674ba6588f84d63d0510baf3e6e8d0ddb6a2e85544bc7b275f4b` |
| V2 wasm64 | `e7fd533731ddb9fc8af0e240292ceacced8e294e58726002da53bff776a22741` |
| V1 generated TypeScript client | `ca4c896daefb3c4a65d7819aa674dbc2a0b431f338d2b7c668bd7cd409907af9` |
| V2 generated TypeScript client | `6a19e1c7695f2833337622cf154b03c9bdbd945b877587d5b6734ef03804e947` |

[Installed Rechain fixture](../../../../tests/canisters/rechain-archive-reader-probe/README.md)

## Installed inputs

The local installations used PocketIC 16.1.0 with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The canonical compiler was `nightly-2026-10-15` at
`7df81381d027710708209f36b98d11b1c88f8d2e`.
