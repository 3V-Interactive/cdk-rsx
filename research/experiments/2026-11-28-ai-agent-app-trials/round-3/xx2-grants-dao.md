# Grants DAO certified award tips

28 November 2026. The third app is in `playground/xx2-round3/`.
[Round-two DAO](../round-2/xx2-grants-dao.md)

## Reused implementation and new path

Copied round two's app manifest and lock, council owner, Ashroot ballot table,
Rechain award actions and host business checks into a fresh ignored directory.
The council still snapshots electorate membership, enforces one ballot per
frozen ordinal, and pays each eligible grant once. The original audit-body and
header verification remained the source of the expected certified tip. The
post-upgrade test fixture splits the remaining 35 credits into four awards to
exercise adaptive publication.

The app exposes Rechain's standard `get_tip_certificate` query. This trial
used an experimental local wake adapter for its standalone certification case.
At init and restore it starts the publisher from the durable chain and attaches
the Reactor scheduler's wake callback to a coalesced SDK timer. The timer opens a
fresh Store write frame, runs the scheduler and rearms from its wake plan. The
root shutdown clears the wake callback and timer before dropping the Rechain
controller and scheduler. The app keeps its local-history structure and uses
the SDK's Rechain certification tree, hashing and tip API. [Basic Rechain canister](../../../../tests/canisters/rrt-rechain-basic/README.md) ·
[Rechain certification](../../../../cdk-rsx/crates/cdk-rsx-rechain/README.md#retention-archives-and-certification)

## Verification oracle

The host uses the actual generated IC Wire 0.34.0 bindings. It first derives the
exact index and hash from independently checked committed award bodies and
parent links. The certificate oracle follows the maintained Heavy16 verifier:

1. Get the installed canister's serving subnet key from the owned PocketIC
   instance. Verify the BLS certificate for that canister using `Certificate.create`.
   The runner aligns PocketIC's initial clock with the host and uses the
   verifier's default freshness checks.
2. Find the canister's signed `certified_data`, decode the reply's CBOR witness,
   and reconstruct its root. Require byte equality with that signed value.
3. Check the Rechain state, canonical unsigned LEB128 index and hash in the
   witness against the independently reconstructed award. Require the typed
   reply's tip to say exactly the same thing.

The cases cover a fresh empty tip, populated proof before KEEP, a verified
proof over the retained history after KEEP, and the next newly committed award.
They also replace a new proof's witness with the earlier empty witness and
flip a byte in its separately reported tip. Both mismatches should fail the
host oracle. Four quick payments after KEEP exercise deferred publication.
While the newest commitment waits to be published, the previous signed tip
can still authenticate its older award. Advance PocketIC time across the
deadline and drive the real SDK timer to the latest committed tip.
[Heavy16 certificate verifier](../../../../benches/rrt/support/rechain-client.mjs) ·
[Orchestration hash contracts](../../../../docs/orchestration.md#hash-contracts)

## Installed results

The installed PocketIC run passed the electorate, ballot, quorum and
one-payment checks from round two. The verifier accepted seven certificate and
witness pairs across the empty, populated, restored and subsequent award
cases. It rejected both a stale empty witness combined with a newer
certificate and a changed reported tip hash. After the last rapid payment,
the report still authenticated index 4 while durable history contained index 5.
Advancing PocketIC 1,100 ms and ticking drove the timer and certified the
independently computed index 5 hash. All six award bodies and links matched
the expected grants, and the recipient held all 120 sandbox credits.

The result covers a canister on an isolated PocketIC application subnet,
the ordinary publisher and one delivered adaptive deadline. It uses the
serving subnet key and the JS agent's default BLS and certificate freshness
checks. A delegated mainnet trust path, scheduler wake-loss faults, and
upgrading from the separate round-two executable would need their own runs.

| Identity | Value |
| --- | --- |
| Unified commit and SDK tree | `4c57b5943ff45130649d3e46429c7601939cbaa8` and `087b314d4f2d7a8b0a4a1b9f403a340497304803` |
| Build target | Canonical wasm64, no app features, `nightly-2026-10-15` at rustc commit `7df81381d027710708209f36b98d11b1c88f8d2e` |
| Exact recorded source list | 1,601 entries in `council.source-before.json`, SHA-256 `b431ebb15ab05b3a1d0c13d4a0f3936ebb265fbcfd922099abd0dce1cc1dbd62` |
| Installed Wasm SHA-256 | `1bd93b307a07b642d2df1e6662d86453b9e563c94a98f04f3f1b921f5f46c79f` |
| Generated Wire JSON SHA-256 | `2f18f11148ebab1650d6d07d9eb71801e479c708049ef95aac061791d365ea5b` |
| PocketIC 16.1.0 SHA-256 | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

Native checking took 28.59 seconds from a cold private target. The first
canonical build took 266.13 seconds and reached the installed oracle at
19:08:17 UTC. Recapturing the corrected runner took 52.89 seconds and produced
the same Wasm and Wire descriptor. The passing host run ended at 19:09:53 UTC.
It verified 1,621 artifact and input files and took 9.315 seconds after
artifact verification, including startup of the owned server.

## Skill input

- Follow Basic Rechain for the usual startup path. Start the Reactor IC
  controller, then pass its scheduler to `cdk_rsx_rechain::ic::start` to publish
  the durable tip and register certification maintenance. Run this path on
  install and restore, with Reactor owning timer wakeups and teardown.
  [Startup](../../../../tests/canisters/rrt-rechain-basic/src/lib.rs#L77) ·
  [Root lifecycle](../../../../tests/canisters/rrt-rechain-basic/src/root/mod.rs#L187)
- The certified tip and most recent persisted award can differ during a burst.
  A valid certificate authenticates the published prefix. Verify the proof
  against that exact index and hash, and handle the interval before the next
  publication.
- The first installed run passed the required signature, witness, KEEP and
  new-award checks. Its extra burst assertion expected index 3, while index 4
  had already published. The publisher adds 250 ms of budget per payment and
  enters deferred mode at 750 ms of remaining budget. Three payments reach
  that threshold only if the commit timestamps are equal. The test now uses
  four close payments for its required deferral. The change affects the host
  runner and test amounts.
- Keep the audit payload codec separate from the certified witness. The
  witness root uses IC's certification algorithms. The award body and parent
  chain keep the Rechain V3 BLAKE3 contract. The standalone award body uses a
  sparse Wire tuple and the header commitment uses its fixed core.
- The standard `DataCertificate` reply triggered the Wire builder's
  `opaque-bytes` lints for its `certificate`, `hash_tree` and tip hash fields.
  The lints identify SDK types in the generated path. The app retained the
  standard contract and converted byte lists at the verifier boundary. A
  future SDK representation change should qualify producer and client
  together.

## Commands

Use the frozen SDK and each app's own Cargo home, target and runtime outputs.
The Cargo home was seeded from round two's registry. Copying the app lock
kept the selected versions. Updating metadata recorded the new SDK paths and
the direct timer dependency.

```sh
lane="$PWD/tmp/ai-app-trials-round3/xx2"
sdk="$PWD/tmp/ai-app-trials-round3/source/cdk-rsx"
export CARGO_HOME="$lane/cargo-home" CARGO_TARGET_DIR="$lane/target" TMPDIR="$lane/temp"
export CARGO_BUILD_JOBS=3
source "$sdk/../tools/env.sh"
manifest="$PWD/playground/xx2-round3/Cargo.toml"
cargo check --manifest-path "$manifest" --offline --locked
output="$(mktemp -d "$lane/certified.XXXXXX")"
python3 "$sdk/tools/build-app.py" --manifest-path "$manifest" \
  --out-dir "$output" --name council --offline --locked
node playground/xx2-round3/qualify.mjs "$output/council" \
  "$PWD/tmp/pr-benchmark-server-download/pocket-ic"
```
