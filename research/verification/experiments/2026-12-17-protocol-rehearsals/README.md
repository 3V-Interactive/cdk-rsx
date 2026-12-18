# Five protocol rehearsals with the packaged RSX SDK

All five prototypes passed a second build and fresh installation after
the SDK guidance and proof starter changed. The most useful extra test
was a lost buy reply. Repeating the same buy without an operation ID
bought twice. The book still balanced. A conservation check alone cannot
choose the intended retry policy.

## What was checked

Five independent builders worked in isolated playgrounds from the
[protocol briefs](../../../../.agents/skills/cdk-rsx-maintainer/references/rehearsals.md#rehearse-a-protocol).
Each used the staged creation skill, generated an app and read the
resolved skills and consumer guide. Each wrote a small TLA+ design before
implementing the business rules. They could choose their own storage,
adapters and models. All identities and assets were synthetic.

The first numeric column counts distinct protocol states explored by
TLC. Each witness is a reachable outcome checked by requiring TLC to
refute a predicate excluding it. The native counts are separate. A test
adapter replayed actions on fresh Rust owners and compared projected
state, reply and outcome with an independently specified transition.

| Prototype | Design states | Witnesses | Native states × inputs | Commits | Refusals |
| --- | ---: | ---: | --- | ---: | ---: |
| Grant DAO | 14,272 | 4 | 17 × 10 treasury and 64 × 36 ballots | 220 | 2,254 |
| Fee ledger | 234 | 2 | 211 × 12 | 620 | 1,912 |
| Order book | 234 | 3 | 70 × 9 | 114 | 516 |
| Market and payment peer | 81 | 4 | 65 × 48 market only | 112 | 3,008 |
| Lending pool | 91 | 6 | 18 × 19 | 23 | 319 |

The six native graphs matched on 9,098 transitions in each round.
Their graph digests agreed across the two kits. We also required the
following seven changes to the Rust implementation to disagree with the
unchanged rule and the restored implementations to pass.

- **DAO.** A payout of 30 debited the treasury without crediting its
  recipient. A separate change allowed a vote at the cutoff.
- **Ledger.** Changing `now >= expires` to `now > expires` allowed a debit
  on the first clock tick at the exclusive deadline.
- **Order book.** Two placements followed by a buy caught reversed price
  priority. Three placements followed by a buy caught reversed FIFO.
- **Marketplace.** Reserve then confirm returned success without saving
  the sale. The reply alone would have missed the fault.
- **Lending.** A comparison change allowed liquidation exactly at the
  healthy threshold, seizing all collateral.

Two additional changes to the protocol models admitted a late vote and
accepted a mismatched receipt. TLC violated `Eligible` and `Confirmed`,
respectively. These controls tested the models themselves.

## Installed observations and limits

**DAO.** Three members voted, two distinct approvals were required and
Takt settled after the deadline. The treasury paid 60, refused 70, then
paid 30 of the original 100. No-quorum, late votes and new execution IDs
for a paid grant produced no extra payout. Separate runs drained the
treasury and filled the two-record history with funds still available.
The client checked certified action bytes and rejected an altered tip.
The Rust graphs cover ballots and treasury separately. The installed
tests covered their interaction with Takt. The payouts were local credits.

**Ledger.** Two authenticated senders shared two receipt slots. Checks
covered a fee, arithmetic at the limits of `u64`, full live slots, a late
loan conflict and ten certified records. The same saved bytes recovered
the original block while live and returned `Expired` after eviction.
A per-sender nonce floor prevented rebinding an old nonce to a later
expiry. This choice rejects out-of-order lower nonces. The installed
test advanced past expiry. Exact equality was checked in TLC and Rust.

**Order book.** Four traders, four open asks and 16 records exercised
price priority, FIFO, partial fills, a buyer short of funds on a later
leg and cancellation near capacity. The app reserved room to release
escrow. A second installation replayed 12 original actions and accepted
the same next trade. Balances totaled 12 base and 22 quote units.

A separate reviewer sold one of five units for 2. A forged maker was
refused. The original legs still fit on retry, but retrying at the old
index trapped and left the book, wallets and blocks unchanged. Two
ordinary identical submissions then filled at indexes 2 and 3. An
expected index is a precondition. To recover a lost result, give the
order its own authenticated identity and define its lifetime and lookup.
This prototype offered no such guarantee.

**Marketplace.** Two buyers submitted competing requests before awaiting
either one. The peer charged 31 and returned the wrong nonce. Ownership
remained unset. Two deliveries produced one debit. The market completed
the sale after a lookup, and the other buyer bought a second item for
57. Both installed module hashes were checked. The peer had already
charged after one tick in an early attempt. The final test used peer
readback instead of predicting the round. The model assumes a truthful
retained receipt. Recovery needs a buyer and an available peer. Neither
the local graph nor these traces establish eventual completion.

**Lending.** The controller supplied prices. Two borrowers exercised a
50% debt limit, repayment, stale quotes and one successful close after a
price drop. The client read primary rows, ordered debt indexes, neighbors
and totals. A second image forced a late Store error after both owners
wrote. The next queries showed rollback, then repayment and fresh close
worked. The ordinary install checked 20 commits, 26 refusals and a
malformed frame. The first authorization test accidentally chose the
runner's controller as the outsider. Distinct test identities fixed it.

## Changes prompted by the trials

- Three invalid models produced the same empty-search message. The CLI
  now cites the case log and shows the first parse, semantic or evaluation
  diagnostic after normal validation fails. The three invalid examples
  still exited unsuccessfully and produced no success summary.
- The [Rechain starter](../../../../cdk-rsx/crates/cdk-rsx-cli/templates/rechain/README.md.in)
  now dispatches through real Store and Rechain services in the native
  test. The [model](../../../../verification/proofs/reducer-graph/NoticeRules.tla)
  distinguishes notice number from record count. The packaged example
  matched 168 transitions and passed a fresh install. Its duplicate
  mutation left the number unchanged but appended a second record.
- We exercised the [indexed replacement](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md#replace-an-indexed-row)
  against the packaged leaderboard. It reordered two rows and refused
  stale, absent and overflowing awards. The [competing Wire calls](../../../../cdk-rsx/crates/cdk-rsx/docs/peer-testing.md#submit-competing-wire-updates)
  ran against the market and peer after renaming two colliding local
  variables in the surrounding scenario.
- The [consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md)
  now covers constructor arguments, caller identity, release capacity
  and one optional nonce policy. The [timed wait guide](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/timed-wait.md#publish-a-recorded-decision-after-a-wait)
  connects a scoped thunk, Takt driver and Rechain publication. We also
  rebuilt the DAO with both published snippets and reran its main
  payout scenario, including the certificate and altered-tip checks.

## Repeat the exercise

Follow the [package and playground procedure](../../../../.agents/skills/cdk-rsx-maintainer/references/rehearsals.md).
Each builder kept an attempt log, model, mutation script and replay
command until review. We staged two sets of 67 local package archives,
installed the CLI offline and used isolated caches. For the second set
we copied the authored sources and test inputs, generated fresh Cargo
locks, synced the installed skills and reran the designs, mutations,
native comparisons and eight main PocketIC scenarios. We compared the
lock entries with the compatibility archive hashes for all 30 distinct
SDK packages in the apps. We rehashed the manifest inputs and outputs,
scenarios and PocketIC executable and matched the reports to the images.

These are prototype trials. The trusted adapters can omit distinctions,
and a bounded graph does not establish a general theorem about Wasm or
the IC. No production deployment, KEEP qualification, throughput claim
or release certification was attempted. Disposable app sources and raw
evidence were removed after review. The briefs support a fresh independent
trial. The retained regression for the packaged starter is
[model_starter.py](../../../../verification/tools/model_starter.py).

### Trial inputs

Both kits used SDK 0.1.5, Rust 1.101.0-nightly (7df81381d), Node 24.22.3,
TLC 1.7.4 and PocketIC 16.1.0. SHA-256 values refer to these local
builds. The package set digest hashes compact JSON mapping each
`name-version` to its archive hash with keys sorted.

| Input | First kit | Revised kit |
| --- | --- | --- |
| Unified commit | `c821c29377bfe6b91278c6a74569c0906cf7c19c` | `727593ac9ccc47b50222ab5ccc8318a525ac8777` |
| SDK tree | `8c7faceaa1d1a65e13a56df1035aef1b99126211` | `5e35cdcf5c18a93e586b30255aef4e8000bfd6c1` |
| Export archive | `204826b8e753fab805b28cd83535872826b3e5bf4aa37ed0a787d879277385e4` | `0ec8d679435faa4bbd2416dea00c2ddac7d723699392a669db2d0449defc485d` |
| SDK-SOURCE.json, 2,109 entries | `ab6a3ba494a1b10796d9368007e076a114d5ed711013eca44b3b5031f63a210a` | `7f1b59b8c9ce0aef95600acef1937a51faa02ca785a7c0243701fc2ac9e32819` |
| 67 package archives | `4c7e4d2807f4606ba46021e0ceadc8eaacea784fbf978268010758a334eb93a4` | `3f15d659f1c7981d2e32e4a70148fbae902d62fa6a44d20de65e26a1baffb411` |
| Installed debug CLI | `79e7947663ac8f2b57e7b70465ab3bb9ec25c9ade1451ca046e5b9aca2c85098` | `5bdaec4a9bb8ad1520516ee6f54bdef6f912cb214f6c6b31482dc3f4bc9fca0f` |

The TLC JAR digest was `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`.
The PocketIC executable digest was `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.

The inventory digest hashes the prepared manifest's `sources` array as
compact JSON with object keys sorted. It includes local paths. The two
lending images used the same sources and different feature selections.

| App and kit | Files | Source inventory SHA-256 | Wasm SHA-256 |
| --- | ---: | --- | --- |
| Marketplace, first | 337 | `7cf2ce24d32988a4cb05e6a5f723cf06ba293af6cb6bcc99b03ba141d92087a7` | `c28b851e93610185aec5b8ec0ccf77b52f92d2a7cabb66e16bfbb8e429ce2fae` |
| Payment peer, first | 331 | `3981346dbaf8ed5ae06be40ef409e4c36ce0ce298fe92e58591fc8cc84e807f1` | `03688da930c7609d5b4d46f0f94845f1db01efdf1024f484889b1ef3e19d0e5d` |
| Order book, first | 558 | `bf0f5a5375031075dab159643514731ff8e063305b3b565d723f5fcc0a839d6e` | `fec15e31beb4764506020a0340bc175ba8c3e9036887347c96ade768d14da37c` |
| Ledger, first | 558 | `240af7879333ced8c70b3c4494340ea5d14b46808a955c5e57937d73ecd54e73` | `789e3db9d55b0d5d644c8a5a375f8b60e4f0ecf322235ee282a629d68eac0f75` |
| Lending, first | 430 | `0873a80a07899fad816f20bff57599becf82a83f462b8df9f5e30142786c2940` | `84302546fba8d04bb78a99d6fd7884e8e38fe178624e706afc27df5b7f39c462` |
| Lending rollback, first | 430 | `0873a80a07899fad816f20bff57599becf82a83f462b8df9f5e30142786c2940` | `73921abf0a84818ba17e6ae554bd21b7303c64b424bf8ad21cb75a2e9d1c0e49` |
| DAO, first | 769 | `f807a604415cb532093451a4307035025e0ab62e4993bed462047720f0dfc5ca` | `cfa90f3c046d7f5ee44735f34a255fc545471e86f384d0a6586ae45fda00d8eb` |
| Marketplace, revised | 337 | `6c116c48f31c9e2ff68f0a1b452188edcc07cc1672e3c95caa310fba77dcf921` | `16c20203541c0b8308ea90562a7dbdfe0137518c6efdead66f3f0ded134d5da9` |
| Payment peer, revised | 331 | `2d49da45560ed885d03caf10a90b642b476979cd1edd06c6c03b5ef85a04f9e7` | `f179815382ad7248801cfcfcff42bbc21005f2b0873e26bda43d384c56e59ac2` |
| Order book, revised | 558 | `0f00c41496163449e7ae55eef298d88c1daa3ef1a0596c262bec7fca12bee158` | `ce1cab2c1bd7c2ba376877f1ce9d34ab8fe4be9c581ff33494b9d05375dd0c50` |
| Ledger, revised | 558 | `66e4a7f26b8d67771300ce308fc7598e72bb58ae576dbaa15e887986fc78437c` | `f62bf808e0aa0e4b2ccbdd9c83a884f0394d87b73227c3a5e7332f1c76edab70` |
| Lending, revised | 430 | `271722992b0dc4c76212e2cfe467fcfb5dc7695bf67257a1f5f58983353f5b21` | `8adc811505da0035686dea287e66211ac0f559cee139760630797b96a818811b` |
| Lending rollback, revised | 430 | `271722992b0dc4c76212e2cfe467fcfb5dc7695bf67257a1f5f58983353f5b21` | `5b4cb3b4ea627e16f2b2b2be15634da989d1f8c2d24d2424872691d6448c485d` |
| DAO, revised | 769 | `062c1735508096dbca18e7a10fe61142dc6d4b165fc08c87bb44310eeaad8c5d` | `75b200c2ce4dbaf19b446aba7938b4eee1e6fb7a1b51c966d794f16d50343ff7` |
| Timed wait snippet, revised | 769 | `f01a5bd7ee1c7399f63e6900721f24b2f9d7b1b2edd4202f92bae5f91cc59d25` | `1dfa9470b5af01bd34836614072fd0b11496cddd82c268f97aba9d150a2eaa00` |
| Rechain starter, revised | 554 | `0f5049c7c8a01ed2d7428c6d8b7a1bf467878b08ae33b1041af9eeab0fac0e5e` | `cc6b49e99e009acbbdb632b8272db18f23d7b2e76044b879aa210e8137c0a013` |
