# Wave 12 · Evolving the public-package prototypes

These rehearsals follow the [first-install app trials](overview.md). The same
agents revisited their apps with public CLI and libraries at 0.1.1, the
pinned nightly, and the skills and guides installed from the resolved crates.
They froze an exact supported image and generated client, populated a local
canister, then applied the requested change. The forum, archive, bookings,
and dashboard started from their working first-install prototypes. The
marketplace first developed a pickup workflow and the grants app first
developed a public register. Each of those features then established its own
supported baseline for the requested follow-up.

## Business changes

| App | Change | Published skills and contracts exercised |
| --- | --- | --- |
| Neighborhood Board | The moderator needs a queue of open discussions, newest first. Closing a discussion removes it from the queue and preserves public history. | App evolution, Ashroot table and index migration, original public client |
| Common History Archive | Give each scan revision an optional source credit. An editor can change or clear the published credit without replacing the scan. | App evolution, typed owner conversion, in-progress Hylix upload, original client |
| Community Room Desk | Staff can block a free room hour for maintenance or clear it. Public availability stays useful, and the newer client can distinguish a closure. | App evolution, retained room state, live holds and clock-driven query behavior, original client |
| Equipment Exchange | Add a pickup workflow for paid sales. Later shorten new pickup windows from 48 to 24 hours, while previously purchased items keep their original deadline. | App evolution, Takt workflow definitions and admitted timed work |
| Community Grants | Add a verifiable public award register. Later publish an informational `ReportFiled` record carrying the grant ID and time. The follow-up text stays private and payment planning continues. | App evolution, Rechain history and reader capabilities |
| Queue Pulse | Add counts above a 30-minute resolution target, then add an optional median to the new report while preserving existing dashboard clients. | App evolution, additive endpoint against a fixed V1 contract, tagged optional-field evolution across the newer editions |

## Installed rehearsals

| App | Positive checks | Failure control |
| --- | --- | --- |
| Neighborhood Board | Reindex preserved 52 discussions, 33 replies, the original constructor and eight methods. The moderator paged all 47 open rows across tied timestamps. The original client created and closed discussions and the queue followed both changes. | A unique date index rejected ties during migration. The old module, stable bytes, reads and fresh writes survived. |
| Common History Archive | Typed owner conversion moved both Hylix maps and kept the half-upload at 1,048,576 bytes. The original client resumed and read the complete 2,097,115-byte replacement. New calls wrote, corrected and cleared the credit while preserving file bytes. All nine original methods and their constructor remained usable. | A reordered retained owner passed compiler preflight and trapped `root catalog rejected` when installed. Rollback preserved the original module, stable bytes and draft. The original client appended a fresh chunk. |
| Community Room Desk | A typed conversion preserved 24 booking records and the exact expiry of a live hold. The original client continued to reserve and confirm. Staff could mark and clear a free hour for maintenance and the newer client could distinguish the closure. | A deliberate trap after conversion preserved V1's module and stable bytes. The original client read all retained records and confirmed a fresh booking. |
| Community Grants | Both generated readers independently verified 16 linked records over two full pages to the signed tip. The old award projection crossed the report event and reached grant 15. The new reader saw the event and the recipient recovered the private text. The payment plan stayed at $1,800.00. | A strict V1 projection refused the unfamiliar record without advancing. The unsupported upgrade from the earlier prototype to the first register rejected its root catalog and preserved the original app and a fresh original-client write. |
| Equipment Exchange | Takt retained two pending execution IDs, absolute 48-hour wakes, original receipts, and one debit per sale. The original pickup client also started a new 24-hour sale. Timers woke after KEEP and a seller collected an older purchase at hour 25. | An undeclared downgrade rejected admission and preserved the pause, pending work, and receipts. Manual resume let timers close. |
| Queue Pulse | V1→V2→V3 on one canister seeded with 33,796 tickets kept the original dashboard replies and saved receipt bytes. V2 read the exact V3 reply carrying a present tagged median. V3 read captured V2 bytes and left the median absent. All three original clients made fresh writes. | An untagged positional median still admitted KEEP with retained state. The original V2 client refused the changed reply with `WireError: wire malformed`. |

Replays and exact Wasm, source, lockfile, compiler and generated-client identities
are in each trial's `notes-evolution.md` and evolution README under the
[trial directories](overview.md#installed-main-flows). The forum, archive,
bookings and dashboard began with their original app builds. The Takt and
Rechain results qualify their respective feature editions. The original
marketplace remained a prototype before installing its first pickup edition.
The original grant prototype's unsupported upgrade provided a separate
rollback check.

## Prepared Wasm identities

| App | Supported baseline SHA-256 | Candidate SHA-256 in upgrade order |
| --- | --- | --- |
| Neighborhood Board | `56f01d3779ce673fdf536f69df679dc4aaf48af94f865118b396e99aff8502f5` | `728b90e298fe28a4fe15da7db183d6ffc196d9d152e619ed21922278db90b62f` |
| Common History Archive | `1d783976d771d6acd26d0c5e34b4bae379ff2741c9b5c0444c3c9a3f85629ff5` | `4a05b5e266dd27b2b0a554480d14fd9e5c398622803ac0eedc079bee21452e7f` |
| Community Room Desk | `ae6a5d798aa0ef611fd35bc952b3135be036cc0154ad8e7b7e5670f2ea7032a4` | `f4e29cd2827216ad18cf895273dc939585ea111783ec906b24a420f754191803` |
| Community Grants register | `dca5c6e8f3a1e76fe57486b4e750e9478a2f881f63145d2a1f6a1181ff28fed7` | `f5fa0fb56fda4d3e6a41b89ef4acff6991aa5864acdfccb130c67ff783ba66df` |
| Equipment Exchange pickup | `9dcf524a2c780fcc648529b9942afd2815d9595b0bbcf7861f4c7abd906d547e` | `34ede9f41b7770670c227ac65e9648b2a5dc78ee9260e91300c15a502de82fbb` |
| Queue Pulse | `fc1bc549d05ae6cf3f4fcd67102d685ad460cfd95cd9e06d578641bde48009aa` | `7b8667002ea6af14d172fed5c6d06d3b5c2a36acda41a1998a6fda547ffc0d62` → `ae04284a621a80d1cf49e66fe2174c3c32e54ea9663b5113d2ec6299c965433d` |

## What the published guidance supplied

- The app evolution skill sent agents to the resolved Store, Wire and
  dispatch guides. The unchanged fixed-layout methods kept their original
  clients usable. The archive and bookings added separate methods for the new
  information. The packaged runner checked both the installed module and
  stable bytes after rejected KEEP, and original clients exercised fresh writes.
- `cdk-rsx verify` checked the active source tree and named changed README,
  scenario or lockfile inputs. The documented saved-artifact path through
  `upgrade preflight` and `upgrade rehearse` worked after the active source
  advanced. Rebuilding the final source restored live verification without
  changing the prepared Wasm in the archive case.
- The documented `POCKET_IC_LIBRARY_PATH` resolved the `libunwind.so.8`
  launch error in the bookings and dashboard trials. The selected executable
  needed that search path after the shared runner cleared the inherited one.

## Follow-up from the evolution trials

- **The Ashroot skill now describes database-level reopen.** The authoring guide
  describes reopening an unchanged *database*. The published 0.1.1 skill
  describes reopening unchanged tables during a schema change. The migration API uses
  target-ordered actions. In the forum, replies kept their row and backend
  types but needed `Reindex` because their foreign index now targets the
  exact V2 discussions table. The follow-up skill now requires one action
  for each target table and calls out relationship reindexing. [Ashroot skill](../../../../cdk-rsx/crates/cdk-rsx-ashroot/skills/cdk-rsx-ashroot-evolution/SKILL.md) ·
  [Ashroot migration guide](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md#versions-and-migrations)
- **Expose complete plain Store owner conversion.** The room desk found the
  root and child wiring in the Ashroot starter. The archive combined a
  packaged Hylix handle-move test with separate root admission instructions.
  The forum consulted Store's `Upgrade::convert` source for a nested domain
  owner. Point developers to a single runnable plain Store root plus nested
  owner example and reuse it for both storage-engine variants.
  [Store upgrade guide](../../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md)
- **The validator label now uses the Cargo package version.** The archive's
  prepared memory reports said `cdk-rsx-wasm/0.1.0` although the build used 0.1.1.
  The follow-up derives the label at compile time. The admission checks
  use the verified policy inventory and memory geometry. [Transformer](../../../../cdk-rsx/crates/cdk-rsx-wasm/src/lib.rs)
- **Make independent Rechain verification easy to find.** The packaged starter
  checks certificate and witness presence. The successful register used the
  package's commitment and witness code, the agent certificate verifier and
  the PocketIC subnet key to check every record and the signed tip. A link to
  a runnable verifier near that starter would save this reconstruction.
  [Rechain history guide](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/history-evolution.md)
- **Expose a small pending Takt example with the starter.** The installed
  guide led the agent to public, pinned source examples for binding a timer
  driver and keeping two workflow definitions. The packaged starter models
  completed work. A runnable timed wait carried through KEEP would make the
  difference in setup easier to see. The marketplace rehearsal paused new
  dispatch, let a physical timer callback retire, and kept the future waits.
  [Takt evolution guide](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/evolution.md)
- **Treat installed memory and client admission separately.** The dashboard's
  positional control installed successfully and failed to decode for its
  frozen V2 client. The tagged version passed in both directions. The original
  fixed V1 method stayed available alongside the new version-ready method.
  The packaged guide's `Fixed<f64>` leaf wrapper let the agent send an optional
  fractional median after a compile-time rejection of bare `f64`.
  Comparing manifest shapes required resolving schema references because
  adding a method renumbered anonymous type IDs.
  [Wire evolution guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/evolution.md)

The follow-up skill passed frontmatter validation. The Wasm crate's 43 native
tests passed, including a version-label assertion in the existing wasm32 and
wasm64 memory-profile test. The trials used the published inputs throughout.
They cover same-SDK, same-compiler local upgrades. The Takt case exercises timed
work. The Rechain case exercises one certified source.
