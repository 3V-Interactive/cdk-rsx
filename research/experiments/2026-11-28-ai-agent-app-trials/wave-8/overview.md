# Wave 8 consecutive application upgrades

Six Astra 6.2 Max agents start fresh local apps from the packaged SDK and
its skills. The SDK baseline is unified commit
`8e8778de9083c956287a334220342d7968064dc8`. Each app starts as a prototype.
For the trial, the agent freezes a simulated first production release and
populates it before authoring its successor. The positive path takes the same
canister and its data through two KEEP upgrades. Refusal paths use populated
controls, and a fresh install keeps its own result. All canister operations
use local PocketIC.

## Packaged inputs and control

The release stager verified all 61 crate archives. A separate hash check
verified all 1,763 files recorded in the extracted tools bundle. The bundled
Quickstart ran from the staged registry packages and kept all 34 scores on a
populated upgrade. Its generated client also verified fresh writes, the
controller guard, and malformed input and missing-key refusals. The artifact
loader checked 1,953 recorded files, including its locked SDK archives.

| Input or artifact | SHA-256 |
| --- | --- |
| Tools archive | `9a6819d17cd5ba3e4ef05b264b29da369fc589fb0f974d5531dd3f0385cc2214` |
| Tools source manifest | `bdd435010c2d5cd618b6bed4b2e5cca6c3c7c3bbc2268ba5eea35f705f7a4aee` |
| Release inputs | `8e171c3c54e60b1cd2edbf636c88261b0e957c23901531af7363b83b40211828` |
| Public PocketIC 16.1.0 executable | `b44e1eccd66e02328146b3e209e3403e3a3428a25d25555aca2f67500e5ae9db` |
| Quickstart prepared wasm64 | `acc688345478470669e8c033eea32863e92caaafaa64fcce2b3b3ed300a0230f` |
| Quickstart build manifest | `d22567ddebb2d7bbcd2f61ff9b53c9ef657129e01cf1615d1e1d015907763a42` |

## Assignments

The six assignments cover public Wire, module versions, Ashroot, SDK build
qualification, Takt and Reactor, and Rechain. Installed root admission and
retained state are checked across the lanes.
[Evolution dimensions](../../../../docs/evolution.md#five-dimensions)

| App | Changes and checks |
| --- | --- |
| xx1 · Neighborhood forum | Add two rounds of compatible Wire changes. V1 and V2 clients work against V3 with populated optional fields and full pages. Test the original request contracts and published limits. |
| xx19 · Product recall registry | Evolve the serial index owner and root through three versions while retaining the bulletin owner. Check exact predecessor selection, conversion rollback, and an explicitly supported skip if available. |
| xx4 · Rental maintenance desk | Reindex active orders, then recode rows. Compare retained IDs, primary rows, secondary results and relationships against a host oracle after each hop. |
| xx5 · Community tool library | Keep the installed SDK lock for an app update. Then qualify an exact version-only SDK package pair in a provisional build. Exercise original clients, rollback controls and reverse KEEP. |
| xx3 · Used-equipment marketplace | Preserve admitted Takt executions and an accepted Reactor reply while graph and business rules evolve. Verify saved requests, local payment receipts, and physical versus logical accounting. |
| xx16 · Public purchasing archive | Evolve Rechain payloads and actions across independently upgraded source, archive and reader canisters. Preserve checkpoints and verify mixed history through the signed tip. |

Each app under ignored `playground/` keeps its working notes and runnable
rehearsal. The lane reports in this directory record exact build and installed
evidence, the first failures, their causes and fixes, and any guidance gaps.
Use a populated negative case to establish whether a failure came from the
application, the host tooling, an expected SDK refusal, or an SDK defect.

## Installed results

- **Community tool library.** The same canister completed V1 → V2 → V3 → V2
  with original-client writes and an independent oracle for active loans,
  availability, and slot generations. The full qualifier passed twice over
  the 24 metadata-only SDK package pairs using 12 provisional aliases. Raw,
  wrong-scope, layout, meaning, and restore-trap cases preserved the old
  state. The agent needed the qualifier source and a repository report to
  discover the two-source-closure setup and suite shape.
  [Tool-library report](xx5-tool-library-sdk-keep.md)
- **Product recall registry.** V1 → V2 → V3 and a supported direct V1 → V3
  produced identical public records and Hylix bytes. Both hops also passed
  at the app's cap of 256 bulletins and 4,096 serial ranges. All nine client
  and image pairings passed. Three rejected upgrades preserved the paused
  old image and fresh writes, including a late trap after writes to both
  storage engines. The packaged example resolved the sole app build error.
  [Recall registry report](xx19-recall-owner-keep.md)
- **Rental maintenance desk.** The same canister reindexed with its primary
  storage intact and then recoded estimates from hours to minutes. All three
  clients read and wrote on V3. A second population grew from 1,024 to 1,029
  tickets across both hops. Duplicate bookings and missing tenants trapped
  during conversion, preserving the source for fresh writes and a corrected
  KEEP. The bundled example's multi-image commands still require checkout
  runners. [Rental maintenance report](xx4-maintenance-ashroot.md)
- **Neighborhood forum.** Both hops and all nine original client and service
  pairings passed. A clean replay ended with 46 threads and 122 replies. A
  required tag passed the candidate's metadata check and KEEP, then broke
  existing writers. A populated reply exceeded a separate legacy client's
  270 KiB cap by 311 bytes. Making quote titles opt-in recovered all 32
  rows and the original cursor. The retained-key order change refused at
  the catalog and left V3 usable. [Forum report](xx1-forum-wire.md)
- **Used-equipment marketplace.** V2 consumed one saved Reactor reply. V3
  consumed two from different Takt namespaces. Each retained the original
  execution ID, address, deadline and request bytes with no resend. All ten
  replay modes passed, including missing-reply refusal and late rollback.
  The capacity run settled 128 reservations with exactly 128 ledger effects.
  The app should map a full workflow owner to a typed busy response. The
  packaged Chat guide omitted the queued-reply replay flags.
  [Marketplace report](xx3-marketplace-takt-reactor.md)
- **Public purchasing archive.** The source completed both upgrades with its
  original archive. The gross award register verified past the first credit
  to the signed tip. The authoritative ledger stopped at that credit. Its
  separately upgraded reader resumed from the saved route and matched a
  fresh replay. At 2,048 records, all three clients read the same full page
  from source and archive. A fractional-clock assertion in the bundled host
  interrupted the first capacity run. [Purchasing archive report](xx16-purchasing-rechain.md)

All six apps passed their populated V1 → V2 → V3 sequence. Every lane kept a
runnable replay and exercised a refusal or rollback. Restore controls verified
that the original app could still accept writes. The tested SDK memory,
transport, workflow, and history contracts passed their installed checks.

## Follow-up findings

1. **Keep the benchmark clock assertion out of consumer sessions.** The
   packaged session applies the benchmark integer-millisecond tolerance to
   every replica read. The purchasing capacity run hit it after 2,048
   committed writes. Its empty-instance reproduction shows the assertion can
   fire before any canister is installed. An independent run on the pinned
   binary matched tick 1,154 and `1795867200000.0012` ms. Advancing time to the
   next whole millisecond let the original verifier finish. Keep a long-run
   regression on the public PocketIC pin when changing the helper.
   [Clock reproduction](xx16-purchasing-rechain.md#developer-experience-and-diagnostics)
2. **Make the existing multi-image examples runnable from the bundle.**
   Ashroot's Reindex and Recode commands depend on checkout runners even
   though the fixture source ships. The bundled Chat runner already supports
   queued-reply candidates and restore traps. Its README needs the flags
   and the order for attaching multiple workflow drivers before restoring
   watches and starting Reactor. Rechain's feature-switch runner also needs
   a pointer to frozen-source verification when the app changes in place.
   [Ashroot](xx4-maintenance-ashroot.md#storage-and-authoring) ·
   [Takt and Reactor](xx3-marketplace-takt-reactor.md#packaged-developer-experience) ·
   [Rechain](xx16-purchasing-rechain.md#developer-experience-and-diagnostics)
3. **Provide a packaged qualifier suite example.** The tool-library lane
   passed the full qualifier twice. Discovering its suite format and keeping
   both source closures available required reading the tool source and an
   earlier checkout report. A runnable example can show the existing gates,
   physical vendor copies and frozen inputs with the approval index left
   empty. [Qualification report](xx5-tool-library-sdk-keep.md#first-failures-and-packaged-guidance)
4. **Show the limits of build-time Wire checks with original clients.** The
   forum's candidate descriptor passed its own Wasm check and the new image
   passed KEEP. All three old writers still missed the new required tag.
   A separate optional field exceeded a deliberately narrow old client's
   full-page byte cap. A two-client example with a populated page can make
   both failure modes visible. [Wire controls](xx1-forum-wire.md#limits-and-reproduced-failures)

The marketplace's capacity trap belongs to the application error mapping. At
64 pending executions in one owner it kept the 65th lot available. A typed
busy result would give the buyer a way to retry through the normal client.
The Rechain trial also found historical implementation details in packaged
`UPSTREAM.md` that need an explicit historical label.
[Marketplace admission](xx3-marketplace-takt-reactor.md#installed-coverage-and-failures) ·
[Historical Rechain guidance](xx16-purchasing-rechain.md#developer-experience-and-diagnostics)

The [packaged upgrade follow-up](follow-up.md) records the fixes and their
installed verification.
