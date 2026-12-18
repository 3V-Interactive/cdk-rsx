# What three app builders learned about private reducers, history and Takt

An expiry can preserve every unit of money and still release the wrong loan.
The lending builder found this by asking the reducer to expire a cancelled
hold after its funds had been lent again. A balance check passed even in
the broken version. A check of the active ID and release count caught it.

## Rehearsal

Three fresh builders took the [prototype briefs](../../../../.agents/skills/cdk-rsx-maintainer/references/rehearsals.md#rehearse-application-invariants).
They used local, unpublished 0.1.5 packages, generated Codex skills, separate
Cargo targets and synthetic data. Each wrote its own model, changed only
Rust for the negative control and reran the original. Each also built
wasm64 and used generated Wire clients on local PocketIC. The only setup
help was clarifying that npm could fetch locked host dependencies while
Cargo stayed offline. A fourth reader tried the revised counter guide.

| App | Native comparison with TLA+ | First counterexample in the broken copy |
| --- | --- | --- |
| Vouchers | 16 ordered subsets of serials 0, 7 and 8. 15 commits and 33 refusals | Skipping the first occupied slot let 0 through twice. |
| Badges | 26 states and 7 actions including display changes. 76 commits and 106 refusals | The first valid issue returned 1 and advanced the serial, directory and history. The count stayed at 0. |
| Holds | 12 states and 12 actions over two IDs and amounts 0, 40, 100 and 101. 18 commits and 126 refusals | Reserve 40, cancel 1, reserve 40 again, expire 1. The faulty owner released the funds for hold 2. |

The voucher and hold adapters exercised their actual decision and write
functions. The badge adapter dispatched through the bound service and
read the owners and indexes back. TLC also explored a separate 76-state
badge design and reached both the unknown-club and recovery witnesses.
The compiled Takt checks visited six states for voucher review and 17
for expiry. They established the modeled step order with reachable
successes. Rust behavior, the adequacy of the selected projections and
the correspondence between the models and installed code remain separate
obligations.

## Installed observations

- **Vouchers.** Takt review of 7 and direct redemption of 8 used the same
  thunk. A direct repeat of 7 and a later review of 8 left two original
  action payloads, `0700` and `0800`. The latter review retained a
  duplicate failure. Both routes rejected guests. A second installation
  exercised a 12-record limit before the owner's 16 slots filled.
- **Badges.** An unknown club and a taken alias left the serial, count,
  table, indexes and log unchanged. A valid action reused number 2.
  A listener failure after the writes trapped and rolled back the turn.
  This injection exercised the listener boundary. It did not induce a
  storage-engine fault. A second canister replayed 16 decoded actions
  with the opposite display preference. Every prefix agreed. Both
  certified histories passed and the tampered tip failed verification.
- **Holds.** The installed run cancelled 40 and reserved 100 under a new
  ID. The old timer ran and returned `released = false`. The next expiry
  released the new hold once. All 51 balance queries summed to 100. Eight
  outstanding timers filled admission, the ninth request returned busy
  without debiting funds, and a fresh reservation succeeded after delivery.
  This app used private Store state without Rechain history.

The two package sets produced different Wasm hashes. We checked each
installation against its own build and reran all three native comparisons.
The 374 transitions and the three first counterexamples matched across
the sets. No performance comparison follows from this exercise.

## Where the guides changed

| First obstacle | Correction and check |
| --- | --- |
| The badge builder read macro source for private children. | The [Store guide](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#bind-services-once-borrow-access-per-call) shows how to reuse the frame. The [Ashroot example](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/authoring.md#compose-a-table-reducer) joins that count leaf with a private table. |
| The builder inspected the CLI runner to install a second copy. | The [peer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/peer-testing.md#install-a-clean-copy-of-the-same-app) and [action replay example](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/verify-history.md#replay-into-a-second-installation) use the supplied image. We ran the counter and replayed nine road notices on a second installation. The road test also checked 64 records after same-image KEEP. |
| The voucher app had to combine two starters and decode an action with no custom envelope. | The [Takt guide](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/authoring.md#call-a-thunk-from-a-local-step) shows one shared scheduler, the admitted ID and the retained failure. The [Rechain guide](../../../../cdk-rsx/crates/cdk-rsx-rechain/docs/verify-history.md#decode-the-default-action-record) checks the original tuple bytes. |
| The hold builder found the native adapter through a Rechain starter. | The [comparison guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#compare-the-reducer-with-the-model) points directly to the exported helper for Store-only owners. |
| The first hold installation failed a test comparing the host clock with a deadline. The JS number had lost 10 ns. | The builder used the next full millisecond as a host test bound and retained exact IC timestamps. The corrected test passed on unchanged Wasm. The [wait guide](../../../../cdk-rsx/crates/cdk-rsx-takt/docs/timed-wait.md#test-one-deadline-across-keep) explains the distinction. The venue starter also retained eight waits across same-image KEEP. |
| A generated counter could not open the CLI package README through its app lock. | The [installed owner law](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#check-an-independent-rule-on-the-installed-counter) now lives in the resolved facade guide. TLC checked the initial query and three calls. Weakening the successful case to check only the answer triggered `RejectsLostWrite` and left the claim unresolved. |

In a separate native check of the guide's permit handler, reducing the
permitted output size left the action committed and the Takt execution
blocked with `StorageLimit`. Manual retry returned `UnsafeRetry`. This was
a native result-size control. We did not reproduce it in installed Wasm.

### Checking the counter rule

The fourth reader followed the revised quickstart without assistance.
The installed private counter reported totals 7, 7, 8 and 8 across
initialization, guest rejection, increment and zero refusal. With
`--bounded`, the original rule exited 0 with four conditional `OwnerLaw`
comparisons. The weakened rule exited 1, unresolved at checkpoint 2.
The runner substituted 7 for the observed 8 to see whether the rule
would accept a missing write. Restoring the rule passed. The observed
calls matched across all three runs. Each installed Wasm SHA-256
`7d34e32216b851eb4dafe3cfd076c227c2d6594a258c58fcd07f62bc5fc188f3`.

## Repeat the exercise

Give new readers the briefs separately from this report. Use the
[lab instructions](../../../../.agents/skills/cdk-rsx-maintainer/references/rehearsals.md)
for isolation, inputs and notes. Require a successful case, refusal, fresh
write, and an independently detected mutation. Inspect the scenarios
and the actual decoded records. Rebuild from authored sources with a
fresh lock and synced skills before repeating on changed packages.
The prototypes and raw receipts are disposable. The briefs preserve the
questions and acceptance cases. A new builder can choose different code.

Two scoped sets of 37 Cargo archives were staged from committed source.
The CLI was installed from each set. Both used the repository toolchain,
Node 24.22.3, the pinned TLC 1.7.4 JAR and local PocketIC 16.1.0.
The scoped packaging run did not exercise the public release roster or
the supported upgrade chain. No production deployment was involved.

| Input | Builder run | Revised guides |
| --- | --- | --- |
| Repository | `961883de9eb9b621277f4f6b36880bb4445bf45e` | `31b678487f691d4f6906c75b2f1d44830be51c74` |
| SDK Git tree | `fed65d043f7c91addddfd462adf27f942569a922` | `8c7faceaa1d1a65e13a56df1035aef1b99126211` |
| SDK-SOURCE.json SHA-256, 2,109 entries | `8aa9ce71aab9acf2bf18857ed1601f104536fa9e01b7e3349d2f1a2e83d87a5e` | `ff40ffab025acdc79d5b075fe8d3e57f0a83a1c46fa33eb9a3c9016acc68c94a` |
| Tools archive SHA-256 | `0ce4952913efe32a969a55682c1890d298835a8d16dc33f58b628c1ccde35df7` | `475bf277152cfe1a60674c230729da9732a6289a6300fc358ad42a08cbee152a` |

PocketIC SHA-256 was `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The TLC JAR SHA-256 was `936a262061c914694dfd669a543be24573c45d5aa0ff20a8b96b23d01e050e88`.

For each run we compared the app's locked SDK package checksums against
the staged archives and rehashed its source inventory, outputs, scenario
and PocketIC executable. The last column hashes the manifest's `sources`
array as compact JSON with sorted object keys. It includes local paths.

| App and package set | Inputs | Wasm SHA-256 | Source inventory SHA-256 |
| --- | ---: | --- | --- |
| Vouchers first set | 761 | `b96cb7792797e5858ee22d5c9b6c0903322e425a1853c4911027f588e4299232` | `d38ce242cd51dce3fed2a060e8560397dcd918db2d7027ecbe0736e47706ca39` |
| Vouchers revised | 761 | `77bde84eee3b49426e9ab72dbfb0681937eb2cfc41331f06e4f4e668ce6a0a0c` | `065ede99fcae5d50835148704d52c66d393d72f8e6fa749e9ed7409de5287556` |
| Badges first set | 610 | `cf5e9d7edcd2bf4ee3d0fe882e9fb6853a871e0e3b176d484e2ba607d43d2113` | `03e4e7009c09445d413fca95a635876d7d9908d9452f562182a968205d0192c4` |
| Badges revised | 610 | `dc3db9374344f9e7f52d79b6fc3927427758ca4a3c55f4b88fb32944cd63c0b2` | `690ca9ae1f790677f450da291a97d334d6fc2a9843b8043c1833e492fa75b748` |
| Holds first set | 713 | `7266d6d2ca8e7f5f57b5e8d114b024882df82bd46a89703ee567e5cc81672335` | `10b8a29bfbf86f7654185a639f90a993b4714c2376b98b34840c95e749001ef3` |
| Holds revised | 713 | `0855197607b7bb2a0648eb1d56b4f0b474357a85afb21adaee151344e022a0fb` | `5b3404ff9342a506b0f904dba62941f40c63e3bfd02ad955bee73d82b72fee8d` |
