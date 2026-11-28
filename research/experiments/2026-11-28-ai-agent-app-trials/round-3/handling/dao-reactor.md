# DAO certification with the maintained Reactor controller

28 November 2026. The app is in `playground/xx2-round4/`.
[Round-three DAO](../xx2-grants-dao.md)

## What changed

The DAO uses the Reactor IC controller in the maintained Basic Rechain
canister. It has one retained Reactor runtime and transport beneath the
versioned Store root, with a single transient scheduler shared by the Reactor
controller and Rechain publisher. The small host delegates the controller's
callbacks to normal Reactor views in the provided actor scopes. The DAO has
no peer routes or public peer-receive endpoint. Its private `reactor_turn`
is bounded by `MAX_TURN_WIRE_BYTES` and authorizes only the canister itself.
[Basic Rechain canister](../../../../../tests/canisters/rrt-rechain-basic/README.md) ·
[Reactor IC controller](../../../../../cdk-rsx/crates/cdk-rsx-reactor/src/ic.rs)

The old program checks `ReactorView::assert_drained`. Controller shutdown
releases the wake path, timers and transport drivers. Rechain then drops its
publisher lease, the shared scheduler shuts down, and the generated root
teardown releases the app bindings. On restore the admitted root binds the
same retained owners and restarts both controllers. The app no longer owns a
timer adapter. [Store lifecycle rules](../../../../../cdk-rsx/crates/cdk-rsx-store/docs/upgrades.md#lifecycle-and-pending-work)

Council, ballot, award history and the standard `get_tip_certificate` reply
are carried over from the previous DAO. The qualification verifies an installed
same-artifact KEEP, with the new runtime and transport already present in the
V1 root. The separate round-three artifact predates those attachments.

## Reusable host

The runner authenticates the installed canister's actual PocketIC BLS
certificate using its serving subnet key, reconstructs the CBOR witness,
and checks the signed index and hash against the independently validated
BLAKE3 award chain. It runs the same pre/post-KEEP, invalid-proof and adaptive
deadline cases as round three. It also submits an unrelated caller's request
to `reactor_turn` and checks for authorization refusal.

The optional client stem after the PocketIC path selects another
generated client. The runner submits one query, decodes the exact same
raw reply with both generated clients, independently verifies both proofs,
and compares the normalized tip data. Normalization converts the certificate,
witness, and tip hash to `Uint8Array`. The runner also requires equal bytes
from the two request encoders. With a second client it reports the number of
dual decodes and signature checks completed.
[Heavy16 witness oracle](../../../../../benches/rrt/support/rechain-client.mjs)

```sh
node playground/xx2-round4/qualify.mjs "$artifact_stem" \
  "$PWD/tmp/pr-benchmark-server-download/pocket-ic" "$other_client_stem"
```

Omit the last argument for a one-client run. The runner verifies both artifact
manifests when supplied, so preserve their exact source closures, descriptor,
bindings and runtime modules.

## Installed results

Native checking and the first canonical wasm64 build passed. One-client
qualification passed all business checks, seven positive certificate and
witness cases, and both mismatched-proof refusals. An external caller was
refused on the private continuation. Populated KEEP reproduced the exact
signed tip, and the next award certified correctly. The last rapid award
left a valid signed prefix at index 4. After advancing simulation time
1,100 ms, the standard controller drove publication of the committed index 5.

A second installed run used the preserved round-three client as the optional
decoder. Both generated clients matched the request bytes and verified the
same seven exact replies. Their normalized certificate, witness, and tip
fields matched. The two generations have the same public Wire descriptor
hash, so this run tests the dual-client harness against a prior artifact
with a matching schema.

| Identity | Value |
| --- | --- |
| Unified commit and SDK tree | `596b948f650616eb6d84cb03a4ed9ec4d0be8386` and `5806afa790fd483c89e95bfda4b924c821860b27` |
| Build target | Canonical wasm64, no app features, `nightly-2026-10-15` at rustc commit `7df81381d027710708209f36b98d11b1c88f8d2e` |
| Exact source list | 1,601 entries in `council.source-before.json`, SHA-256 `9bf686bc888aa6f822055098648ca36d7310c8a37ba05688e367aa6fa4b58b24` |
| Prepared Wasm SHA-256 | `a9a3f044059a2fb6d7ad3e1768928d7f236951e879bfe776918dfc18429ad8c4` |
| Public Wire descriptor SHA-256 | `2f18f11148ebab1650d6d07d9eb71801e479c708049ef95aac061791d365ea5b` |
| PocketIC 16.1.0 SHA-256 | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

The canonical build took 284.36 seconds after native checking on a cold
private target and seeded registry. The runner verified 1,621 artifact and
input files. The one-client host run took 13.080 seconds including startup.
The dual-client run took 13.257 seconds. These are descriptive observations
from the local trial.

## Skill input

- The maintained controller supports this local-history case through a small
  delegating host over a real Reactor binding. The DAO declares the runtime
  and transport owners, supplies a self-only continuation, and installs no
  peer routes. The concrete host occupies 50 formatted lines.
- Reactor owns physical wake and drain. Use the same scheduler for Rechain and
  Reactor, then shut down the controller, the publisher lease and the scheduler
  in that order while the old app is still installed. This run checks the
  ordinary deadline and drained KEEP path.
- The baseline still reports the three `opaque-bytes` lints in the standard
  certificate reply. The host comparison can now distinguish generated
  JavaScript arrays from byte views while independently verifying the
  signed results of both decoders.

## Reproduce the build

The lane was seeded from the preceding app's registry. Use an exclusive Cargo
home and target with both manifest locks present.

```sh
lane="$PWD/tmp/round3-handling/dao"
sdk="$PWD/tmp/round3-handling/source/cdk-rsx"
export CARGO_HOME="$lane/cargo-home" CARGO_TARGET_DIR="$lane/target" TMPDIR="$lane/temp"
export CARGO_BUILD_JOBS=3
source "$sdk/../tools/env.sh"
manifest="$PWD/playground/xx2-round4/Cargo.toml"
cargo check --manifest-path "$manifest" --offline --locked
output="$(mktemp -d "$lane/baseline.XXXXXX")"
python3 "$sdk/tools/build-app.py" --manifest-path "$manifest" \
  --out-dir "$output" --name council --offline --locked
node playground/xx2-round4/qualify.mjs "$output/council" \
  "$PWD/tmp/pr-benchmark-server-download/pocket-ic"
```
