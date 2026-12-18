# Which proof gaps the packaged CLI now catches

We repeated the [proof authoring experiments](../2026-12-17-proof-friction/README.md)
with a private package set. The applications chose the invariants, observable
state, ledger bindings and schedules. The SDK supplied the checks below.
No runtime or retained layout changed.

## What distinguished a real match from a misleading one

- **Notice history.** The [generated test](../../../../verification/proofs/reducer-graph/notices.rs)
  tried 39 probes. All 21 repeated pairs of projected state and next action
  agreed. Hiding the count made two histories look alike. After publishing
  2 alone, the reply to 3 was index 1. After publishing 1 and 2, the same
  request returned index 2. The full graph matched all 168 native transitions
  on both targets. The installed path exercised the longer history and
  matched three commits and three refusals.
- **App-defined provider.** A Python driver matched the same eight edges
  on `portable` and `ic`. A receipt one credit too small failed on the
  first request despite a correct balance. The provider was an ordinary
  external TLA+ module. The [ticket example](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#check-the-ticket-provider)
  uses a Rust driver. We ran its code from the packaged guide. It
  checked 14 design states, 22 exported transitions and eight native
  transitions. Changing the ticket on retry broke the design invariant.
  Inverting a receipt broke native correspondence.
- **Installed repayment.** The desk matched 100 native transitions and five
  installed steps. Changing just the async endpoint to look up `min(id, 1)`
  left the native graph unchanged. The installed comparison failed at
  step three. Block 2 should have cleared the loan. The endpoint refused
  it and left 1,000 due. Both observation receipts reported `PASS`. The
  [combined report](../../../../verification/docs/workstreams/reducer-graph.md#compare-an-installed-path)
  retained the native graph digest, input hashes, standards, installation
  identity and the mismatching reply and state. Both native digests were
  `963102beac2f2cee93f6fa803df04605ca518fb9f742aa03d3efcb2c21e6ceef`.
- **Missing evidence.** An injected failure in the notice scenario gave
  `unresolved` during observation. A build-recorded wrapper loaded its
  sibling rules. A recorded but unused design was staged only. Adding a
  file in the application source directory after the build triggered
  an error before installation. Removing the extra file
  restored the original source inventory.

## Replaying a ledger

We used [structured export](../../../../verification/docs/workstreams/app-kit.md#export-transitions-for-an-app-replay)
with the earlier app projection over [LedgerDesk](../../../../verification/proofs/icrc-ledger/LedgerDesk.tla).
The packaged CLI and checkout emitted identical bytes. Four initial rows,
251 submissions and 212 self-loops covered 255 states. The [starter check](../../../../verification/tools/model_starter.py)
also required both parallel actions leading to one state and refused a
set-valued observation without publishing a replay.

The app retained history in this model, mapped one unit to one fee and
used separate accounts per schedule on a local DFINITY ledger. All 539
submissions in 212 schedules agreed on projected replies, balances,
allowance, expiry, supply and log length. In a separate control, changing
the retry memo turned a duplicate into another successful payment. The
readbacks detected the extra effect. Two fresh PocketIC sessions gave
identical outcomes and coverage.

The export traverses the safety relation a second time with pinned TLC.
Matching counts alone cannot establish equal behavior for external inputs.
A graph that merges histories does not enumerate every schedule. The
alternate-history check covers only its chosen depth and action domain.
Installed results apply to the observed paths on these images.

## Regression checks

The [model starter and reducer graph tasks](../../../../verification/tools/checks.py)
passed through the root harness. The packaged CLI also passed the
[bid](../../../../verification/tools/dex_bids.py) and [peer payment](../../../../verification/tools/peer_payment.py)
examples. The bid model found the same underfunded order that the
private predicates had accepted. All four payment faults violated their
designated invariants. These are checks on designs. No exchange or
payment canister was installed for these two examples.

We also ran the [nested owner comparison](../../../../verification/tools/installed_graph.py)
with a CLI built directly from the same checkout. Both images matched
1,480 native transitions. The original matched eight installed steps.
The changed endpoint passed the opposite display preference to its
reducer. It returned the expected success reply. The independent query
showed the wrong value on the first step, producing an installed
refutation. This local setting has no Rechain history entry.

## Rehearsal identity

The unified commit was `dfff183a0967e2fce996d4514858a61af6a1571d`.
The SDK tree was `54c55d621f226882ecb7ddc0b33ff65c01df4c87`. We installed
CLI 0.1.5 from 67 privately staged packages. Every archived package
and all 2,220 files listed in the SDK snapshot matched their recorded
hashes. We locked a disposable copy of the repayment desk against the
private registry. We checked 26 staged package checksums in the notice
lockfile and 23 in the desk lockfile. We used JDK 21 and the
[TLC, PocketIC and DFINITY ledger pins](../2026-12-17-icrc-defi/README.md#rehearsal-identity)
from the earlier trials. All balances were synthetic.

| Input | SHA-256 |
| --- | --- |
| SDK export | `6d57a9abeba2157eb1b6be77ed1f991882bcf6e65e8966479f57ca14d50e1e6c` |
| SDK-SOURCE.json covering 2,220 files | `0ab00ba29286777287bac32eca10835f69a07c9da5612f5ce14a0d744c3c922e` |
| Compact sorted JSON map of package name-version to archive digest | `836e71af380ad12914bf154dfd26b69d44eb3a8a8498799223ebda3e7418522f` |
| CLI crate | `063eea07390c17ca9284fb67b03832efeb0353f05ed900d210fc93c31094b49a` |
| Ledger transition export | `6cc4f273c21aa4bca7564ec21f15e1540089fa33a7cdf0d181f55471f90daddb` |

| Installed Wasm | SHA-256 |
| --- | --- |
| Notice register | `60069aff34c7f36d1f64ff6977db683e365597c37e0118f587a0bcacc7da44ac` |
| Repayment desk | `c0487cf12486aa0066dfb0f6d84a62febb7bd25f1da9d7b1c744e984e20c33fd` |
| Desk with stale lookup | `aed41eaf9772d9fda19a573899b8bde8f71744a59503cbbcb37fbb2a86594c23` |
| Nested owner from checkout | `accd42e962dd4884c238770667073ffabc958ae27019c6d79ff7aa1a79bc64b8` |
| Nested owner with inverted setting | `4dbe154146acb64ef74df50d9a5c799fdaea27eb0ef3bffa79e7296220d111ec` |
