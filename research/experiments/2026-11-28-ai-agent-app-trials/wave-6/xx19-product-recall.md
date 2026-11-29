# xx19 · Product recall registry

The packaged V1 and V2 passed the local PocketIC rehearsal. Two enrolled
manufacturers published recalls, consumers verified 34 exact serial hits and
six disjoint serials, and the registry refused duplicate and unauthorized
publications. The failed V2 converter left V1's installed module, populated
reads and physical stable image intact. The supported V2 converter completed
KEEP, preserved the original client and accepted a new recall.

## Application contracts

The local registry enrolls two distinct manufacturer principals at install.
It allows eight recalls, with up to 512 UTF-8 bulletin bytes and 32 positive
serials per recall. Serial numbers are globally unique across the registry.
A lookup matches only the exact number and returns the bulletin and recall
ID. Authorization, batch size, duplicate recall IDs and both within-batch
and previously stored serial duplicates are checked before insertion.

A root-owned Minima descriptor controls the sole physical stable-memory
capability in both releases. Hylix leases its virtual byte image from this
authority. A closed Ashroot database owns the Hylix bulletin table and the
serial table. Its foreign key ties the serial payload to the bulletin. V1
uses Nyxus for serial rows. V2 opens the exact declared V1 contract, rebinds
the shared authority from its retained descriptor, then delegates to the
registry's converter. `Reindex` moves Hylix bulletin storage and `Recode`
stores each serial row at the same primary ID in Minima. The converter allows
264 total rows and 256 foreign references, based on V1's admission policy.
V2's evolving Wire reply adds optional tagged manufacturer text from the
unchanged bulletin record.

## Installed results

- The first prepared Wasm finished at 20:27:06 UTC on 2026-11-29. The next
  installed attempt returned a valid empty lookup at approximately 20:27:53
  UTC. Its host assertion assumed a standard JavaScript object prototype.
  The corrected generated-client prototype passed at 20:28 UTC, and the
  source, lock, prepared artifact and generated client were frozen as
  simulated production V1 at 20:28:29 UTC.
- The evolution replay used a full 512-byte bulletin and 32 full-width
  serial numbers in one publication, including a full-width recall ID.
  A second manufacturer published two more serials, one at `u64::MAX`.
  Oversized inputs, duplicate IDs, duplicate serials and publication by a
  consumer or controller left the populated stable image byte-identical.
- Both V2 candidates matched the V1 compiler policy. The original generated
  controller call paused dispatch with zero pending call and timer callbacks.
  The negative fixture returned `InvalidKey` in the serial recoder after
  writing 32 earlier rows to Minima. PocketIC reported
  `Ashroot migration map failed (source table 1, target table 1)`.
  It restored V1's module hash, all 34 matches, all disjoint reads,
  131,072 identical stable bytes and the paused dispatch state. A controller
  resumed, verified Running and paused again for the supported candidate.
- Supported KEEP reopened dispatch automatically, retained all 34 serials
  with their bulletins, and grew the physical stable image to 196,608 bytes.
  The original generated client decoded the same V2 replies as before while
  the V2 client saw a present manufacturer on every hit. The V2 client also
  decoded V1 replies with that field absent before the upgrade. A fresh
  publication into V2 was readable through both clients.

## Package guidance and corrections

Project-local copies of the shipped creation and evolution skills led to the
resolved owner, Wire and lifecycle guides. Hylix Quickstart showed typed root
and provider startup, and the Minima package README showed how Minima supplies
the Hylix byte image. The Ashroot authoring guide supplied `module_memory!`,
migration action and owner policy conventions. Its full shared-authority
canister, restore branch and converter are linked at the pinned Git commit
outside the tools bundle. The app assembled those pieces from the shipped
Minima README, Hylix example, Ashroot tests and Store predecessor and
conversion documentation. A bundled small Ashroot example that opens a
shared provider and rehearses one populated `Recode` and rollback would
give consumers a complete offline recipe.
[Package consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md) ·
[Ashroot engine guide](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/engines.md) ·
[Minima package](../../../../cdk-rsx/crates/cdk-rsx-engine-minima/README.md) ·
[Store upgrades](../../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)

The first actionable compile failure was `E0432`, unresolved
`cdk_rsx_engine_hylix::ownership`. The Ashroot guide names
`ownership::scope` without its import. The packaged `tests/engines.rs`
shows the direct `cdk_rsx_collections::hylix::ownership` import. The first
V2 Wasm compile found the app returning the detached replacement option from
`ChildSlot::attach`; the migration callback now consumes it using `?`
and returns `Ok(())`. The host runner encodes the Wire constructor's
principals as byte arrays and compares decoded fields of the generated
null-prototype records. These changes were confined to the app and runner.

## Reproduction and evidence

Use the original receipts with `bash playground/xx19-wave6/scripts/replay.sh`.
It verifies all recorded input and output hashes with the shipped PocketIC
helpers, then starts a private server and a fresh canister. The app source,
installed skills, lock, frozen V1 and runner are under
`playground/xx19-wave6/`. Original absolute build paths remain under
`/tmp/xx19-recall.uijxNX` and `/tmp/xx19-recall-evidence`. The replay
briefly restores each revision's source at the original absolute path to
verify its manifest.

All application resolution and build steps used private Cargo paths and the
release's staged source replacement. `cargo metadata --offline --locked
--format-version 1` selected 27 SDK packages, all at 0.1.0. Their resolved
manifest paths and lock checksums matched the staging archive receipt.
IC Wire resolved once at 0.34.0. The bundle's `tools/env.sh` selected
`nightly-2026-10-15` with rustc `7df81381d027710708209f36b98d11b1c88f8d2e`.
All prepared artifacts used `build-app.py --offline --locked` for
`wasm64-unknown-unknown` and passed canonical Wire export validation.
`qualify-compat.py preflight` found compiler identity
`dd41e7b94d3029b4961d8a13235edf5a678fc80c86a9aa374e05d95e21658f45`
on both release pairs.

- Unified SDK commit `a24fde63b53d13ac3ce2fa940504b330c0c2b5d6`, SDK tree
  `325fc94eacb63dd97b37b53434d4c4e546ba176f`.
- Tools bundle SHA-256
  `96fb851d4e9ce4c056005bb42b1b2816ec35e32970c2613b403e3d751fe5b987`.
  Its 1,688-file closure receipt `SDK-SOURCE.json` hashes to
  `5f78ca0c7e9d005749949af4aee31b74d72c39874e0782012717507ec1b27607`.
  The staged `release-inputs.json` hashes to
  `73fb5e6569c352617eebdd27fddfaca52f5f3f3323f80de09bcc130c0431b5ef`.
- Consumer lock SHA-256
  `669c7e31f2ed571f0ad8e651d2bf46889158a8e63b0a7136b6a12a2c7256c789`.
  Resolved SDK closure receipt `package-selection.json` hashes to
  `74d501d18c96c559991db742665ce2ac4e32121f5eae90bd75c07e94660c4f2a`.
- PocketIC SHA-256
  `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
  The runner used Node 24.22.3 and the tools bundle's npm lock.
- First full replay report `evolution.json` SHA-256
  `8aeac464e4e24a74988473defa9b4181cc2134c13fc595a86d0c47f478679f23`.
  Runner SHA-256 `3441450f2a5f435deb576f4faafee300448b40db9ab79de3c0644fbdf3a9f00a`.
  Logs `v1-attempt1.log`, `v2-attempt1.log`, `v1.log`, `v2.log` and
  `failed.log` are beside the report.

| Prepared artifact under the evidence directory | Wasm SHA-256 | Manifest SHA-256 |
| --- | --- | --- |
| `v1/recall` | `62f64b8b9a1f326c4c85e9392e43d9979f4efff0bc967a58ffd3fefe0a953a75` | `6e4b79aba8b1376d02f1caa93258e83f6858906c750698ac6e48d7e5fa76aba4` |
| `failed/recall` | `4188b55e3de76c9fbe5c0d459454babef5b84a2eac7305ca82b12cabee3bb67d` | `0f1a1b882c7bc27cef8efc4e6f0e83c6abc5947a7287c6a508c2ad2c27625fd0` |
| `v2-fixed/recall` | `685c5028207ae4c079e70e3e437d87c2e93f162b82d3b35ed7f97da62fd1faa8` | `917477f091d18de66eb032c7aff709196c299fef56e98c187a5d3ef1c5d4e48f` |

V1's root and registry `memory/v1.rs` sources are byte-identical in the
candidate. The original V1 source archive SHA-256 is
`e7b0c221d067d1a872ef84422b25461127822a590a9488c0d3f7dc58e0c76b9c`.
Its generated client SHA-256 is
`6e5326d4c464b82b23e556019380f5926f22e07f6f6c33f4fbc2e4cfe29609a5`.
The canonical manifests record the schema, runtime and codec hashes.
