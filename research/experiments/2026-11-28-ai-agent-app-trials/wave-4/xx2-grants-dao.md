# Neighborhood Cooperative grants DAO

The app lets an operator open a proposal against a 100-credit sandbox and
snapshots the roster into that proposal. Members vote through the generated
IC Wire client, and an approved award posts once to the recipient's balance.
The interactive console reads proposals, balances, available credits and
verified public history. Its piped demo uses the same commands and installs
a fresh local canister.

## Authoring route

Used the app creation, app evolution and Rechain evolution skills. The
consumer guide pointed to Store and Ashroot authoring. Quickstart supplied the
typed root, Ashroot's conventions put the ballot schema inside the DAO
memory version, and the archive-reader probe showed the Reactor-driven
publisher and stable record envelope. The new app started as a disposable
prototype. V1 was frozen for a simulated production upgrade after the
installed flow passed.
[Creation skill](../../../../.agents/skills/cdk-rsx-app-create/SKILL.md) ·
[Evolution skill](../../../../.agents/skills/cdk-rsx-app-evolution/SKILL.md) ·
[Rechain skill](../../../../.agents/skills/cdk-rsx-rechain-evolution/SKILL.md) ·
[Ashroot conventions](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/convention.md) ·
[Rechain fixture](../../../../tests/canisters/rechain-archive-reader-probe/README.md)

The owner keeps ordinary proposal and balance data in Nyxus and an opaque
Ashroot ballot database under the same Store root. The database's unique
`(proposal, electorate slot)` index admits one ballot before updating the
app tally. The pure award reducer checks quorum and balance before commit.
A single commit marks the proposal paid, changes the budget and credits the
recipient with the Rechain block index.

## Installed baseline

The native descriptor initially failed with E0433. The app imported
`NyxusData` from Collections, while the derive expansion needed a direct
`cdk-rsx-engine-nyxus` dependency. Store authoring already explains this
at **Declare the record**. The skill led through constructor and view
conventions and I missed the separate declaration section. Put a direct
link at the point where the creation skill asks the author to pick the
engine or in the consumer guide's engine row.
[Store record declaration](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#declare-the-record)

The first prepared image reached the original generated `available` query
at about 22:57 UTC. The host then encountered `Uint8Array expected` in
BLAKE3. The generated fixed-array opening decoded as a numeric array
while the opaque payload decoded as bytes. Converting the opening to a
`Buffer` let the verifier hash the exact bytes. A short certification
example could show this conversion where it combines the opening with the
opaque payload.
[Canonical hash contract](../../../../docs/orchestration.md#hash-contracts)

The first certified V1 build took 63.7 seconds on a warmed lane target and passed
its installed baseline at 22:59 UTC. The generated client read the initial
100 credits, exercised roster changes between proposals, and demonstrated
that each proposal still admitted its own electorate. It refused a repeat
ballot and a premature payment. The accepted 55-credit award appeared once.
The verifier recomputed its body and header hashes and matched the signed
PocketIC tip. Both V2 source files were physically absent from the V1
build and are absent from that source receipt.

## Release rehearsal and reply budgets

The second release adds an operator's public round reference and an optional
reference on an award. Both are part of the certified record. It also has
a required budget reserve, which makes an unsupported effect observable in
the old projection. V1 defines the auxiliary family as irrelevant to balances
and budget. A reader verifies its original bytes before omitting that record
from the budget view.

The first upgrade restored the state and admitted the original V1 client.
The first mixed-page query then trapped with `Wire reply rejected: wire
allocation limit`. A one-record reply fit the initial 96 KiB allowance. The
mixed page exceeded it despite an 8 KiB byte cap. Split the reply budgets
and gave the history page 512 KiB of allocation allowance. That exposed a
second trap for the 4,096-node limit, in both the upgrade runner and the
console. The final history budget gives the four-record page 32,768 nodes.
The certificate keeps 96 KiB and 4,096 nodes, and both replies keep 8 KiB
encoded caps. Rehearsed from a fresh V1 after sizing those app limits.
Test the full mixed page while the app is still a prototype.
[Wire guide on sized replies](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)

For the small local log the host verifies original records directly. The
certification proof uses the local subnet key, verifies the canister's
certified-data witness and matches the exact last block index and hash.
The host advances simulated time to let Reactor publish deferred tips. The
certificate verifier disables wall-clock freshness for this local clock
fixture and checks the signature and witness independently.

## Accepted V1 and V2 pair

All five installed groups passed on PocketIC 16.1.0:

1. Read the initial 100 available credits using the generated V1 client.
2. Accept 12 full-width principals and refuse a thirteenth. Replace the
   roster between two proposals, refuse ineligible callers and repeat
   votes, and require quorum before allowing an award.
3. Post the 55-credit grant once. Read the correct balances and verify the
   award block against the signed V1 tip.
4. Perform populated KEEP and compare the original record and payments.
   The original generated V1 client reads through the auxiliary note,
   preserves both award positions and skips the present V2 award reference.
   V2 reads the first reference as absent and the new reference as
   `u32::MAX`. Altering even the omitted note's body fails commitment
   validation.
5. Refuse an over-budget reserve. Commit a reserve of four credits and
   verify it through the same signed chain. The old authoritative
   projection stops at block 3. The new projection and retained DAO
   state both report six credits. A later seven-credit payout is refused
   without adding another record.

The full four-record response was 1,084 encoded bytes. The acceptance run
verified 1,628 V1 and 1,630 V2 build input and output hashes. The independent
V2 piped console accepted the original scenario, printed the ineligible,
duplicate ballot and duplicate payout refusals, and displayed its award
reference 314, note reference 315 and independently audited 41-credit balance.
A bare V1 artifact run passed the first three groups separately.

## Reproduction and input identity

From the repository root, run `playground/xx2-wave4/run.sh test` for the
paired rehearsal or `playground/xx2-wave4/run.sh demo` for the console
fixture. `console` accepts interactive commands on a fresh V2 canister.
The runner allocates a fresh result directory and local PocketIC session.
Both app source and working notes are in the ignored app directory.

Both accepted artifacts used unified commit
`8b85e4805fd95f3c2dc3541056ad33a5cd27ae6b`, SDK tree
`d405961cde695504e25d8d1e0618ddd37f13d886`, compiler
`nightly-2026-10-15` at `7df81381d027710708209f36b98d11b1c88f8d2e`,
canonical wasm64, Node `v24.22.3`, and IC Wire 0.34.0. V1 took 62.0 seconds
and V2 took 63.5 seconds on the private warmed target. V1's source receipt
excludes both V2 Rust files. V2 adds those two files without changing the
common program, its retained owner declarations or the dependency lock.
Closure digests use path-sorted `sha256 bytes relative_path` records.

| Artifact | V1 SHA-256 | V2 SHA-256 |
| --- | --- | --- |
| App source closure | `35d612c97d374b41f55eecefca5db796771c2b06eb8423ee3670ed9112f3b4ce` | `351fcb2546f4dab57284edc1320d00a60604ff5bf95bd536416c8ed962c1da33` |
| Prepared Wasm | `a9ff68c26bc6258f245f6c45ea606b3b6668f3d64e82a56e080401dc03dbd9c5` | `ba7e0256955d593785b478ed85b4a81efa778b77d89e2409309d421b08edf6f6` |
| Wire descriptor | `2dfabb4055e469592ef170702edaec664b283fe4727100d9557e6843b30f8e0e` | `ad243d0bcab81d76493f50947870013e15d00fc43c98f491df965f0a8515e39d` |
| Generated TypeScript | `ea2a481f4016c35b8ec33e17744782da0664440193f7920dba346d14e0cc6fb3` | `616011177618b91d53100b0ea99cf4c1ed993ef4db7c5d3adb53ca2fdbb7e2e7` |

- SDK closure, 1,596 files `c6575d3242b2e76552415079dc506c64b1dcbb72c0d70ff4490ec946b7d6c593`.
- App Cargo.lock `af154595ed93876d50aa5a10a1689b2028022b096a4a799330686b759b285d95`.
- PocketIC executable `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
- Acceptance runner `f56425bf9172cfa54f841fadf4ba02e14ecb542e836f1a99579bc42764239298`.
- Shared host verifier `5fd057c74fc37ef2a4b55a872369365ecda079ed1ea9c570068c393228a32b6f`.
