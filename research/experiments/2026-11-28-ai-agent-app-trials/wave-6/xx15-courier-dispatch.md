# Wave 6 · xx15 Courier dispatch network

A delivery operator queues pickup jobs by depot and reads the receipt ordinal
once the depot has recorded each pickup. The prototype uses standalone Reactor
with Nyxus on a dispatcher, a busy depot and a quiet depot, all running the
same prepared wasm64 app on distinct local PocketIC application subnets.

## Application and fault fixture

The typed root attaches versioned Reactor runtime, Reactor transport and
private courier memory. Reactor owns sequencing, retained frames, peer
scheduling and callback permits. Courier owns the install-time peer allowlist,
retained selections and receipts. The dispatcher saves each returned address
with a job before attaching its watch. The depot checks the authenticated peer,
operator, issuer and operation ID before recording the pickup. Its ledger
returns the original ordinal for a repeated matching operation. The watch
consumes the typed receipt using its supplied Store scope and updates the
dispatcher's status. [Reactor request recipe](../../../../cdk-rsx/crates/cdk-rsx-reactor/README.md#send-a-standalone-request) · [Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md)

The app admits up to eight pickups per update and 64 jobs per canister, with
addresses up to 96 UTF-8 bytes and parcel counts from one to 64. The largest
accepted request in the fixture has eight rows, maximum-length addresses and
wide job IDs. The operator reads a full eight-row page and the same records
over two four-row pages, using the populated cursor.

The busy role is an explicit local fault fixture. On the first valid dispatcher
exchange, it gives Reactor a budget reading below the cap for the first new
frame and an exhausted reading for the next. The SDK admits the prefix through
its normal receive path. On the second exchange, the fixture runs the same
bounded receive path and records the real accepted prefix before sending a
malformed physical reply. It compares the complete original and retry Wire
envelopes byte for byte. Whole-envelope equality here follows from an
unchanged queue and matching batch geometry. The SDK's more general retry
contract covers each saved frame even when exchanges regroup work.
[Wire guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) · [Physical delivery and acknowledgements](../../../../docs/orchestration.md#physical-delivery-and-acknowledgements)

## Installed result

The original generated client returned the fresh dispatcher's missing-job
status at 20:42:09 UTC. The runner verified the installed module hashes on all
three canisters against the prepared Wasm. It checked refusal for addresses
over the UTF-8 byte limit, wrong-role submissions, unknown depots, duplicate
jobs and unauthorized status reads and submissions. An outsider received
Reactor's `Unauthorized` ACK. The private continuation also rejected that
caller.

- The first exchange admitted sequence 1. The next exchange started at 2
  and admitted through 5, establishing that the first ACK advanced the
  sender. The busy depot sent a physical reply with a malformed ACK. The next
  exchange was byte-identical to the second, the depot ACK still covered 5, and Reactor
  counted four duplicate frames. A final exchange completed the busy route.
- The quiet depot's receipt reached the dispatcher on the fourth tick,
  200 ms of simulated time after resume. Its busy tail remained queued and
  the dispatcher still had seven outgoing frames and one held permit.
- The busy depot stored eight distinct pickups in FIFO order. The dispatcher
  reported their ordinals 1 through 8 and the quiet depot's ordinal 1. All
  three canisters drained outgoing and incoming queues, pending completions,
  active calls, callback units and scheduler permits. The dispatcher recorded
  a peak of two concurrent exchanges and one call failure for the malformed
  ACK.

The run covers fresh local installs and a physically delivered but malformed
ACK. The fault fixture controls the receiver's budget signal and the returned
ACK so both conditions occur deterministically.

## Package-consumer guidance

The bundled consumer guide and installed app creation skill led to the
Quickstart typed root, Chat's shared scheduler integration, and the Reactor
README. Reactor's standalone prose covers startup order, the borrowed
`ic::Host` scope, the raw peer exports and the request/watch/take-result
sequence. It links the complete callback probe and its malformed-ACK rehearsal
at the pinned repository commit. Those fixture files are outside the tools
bundle and resolved Reactor archive. The shipped Chat app itself includes
Rechain and Takt. The courier root uses the generated Quickstart root and
the packaged Chat's transport hooks with the standalone APIs from the
resolved Reactor source. The host runner reuses the shipped artifact
verifier, generated client loader, strict tick, session helper and npm lock.
[Consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md) · [Reactor README](../../../../cdk-rsx/crates/cdk-rsx-reactor/README.md#send-a-standalone-request)

The first failure was app dependency selection. The guessed Serde
`=1.0.228` pin was absent from the staged directory, which supplies
`1.0.229`. The first native check imported the derive from
`cdk_rsx::wire::WireType`, which selected the standalone derive and
required a direct `cdk-rsx-wire` dependency. Adding it passed the native
check, then the canonical wasm64 build rejected the same host-only import.
The fix was the app facade's `#[cdk_rsx::dto]`, which kept DTO reflection
native and encoded values on both targets. The same native check also
refused `repr(C, u8)` on a fieldless enum. The role now uses `repr(u8)`;
the state enum, which carries a request address or receipt ordinal, uses
`repr(C, u8)`. The SDK, tools bundle and staged archives were held fixed.
[Wire DTO authoring](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md) · [Store retained enums](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md#retain-a-tagged-enum)

A small package example can reuse the existing callback fixture's Host and
the packaged Quickstart's typed root and npm runner. It can expose the
complete startup, typed business reply and partial/malformed ACK cases
using Reactor alone. The existing README can link to that bundled example.

## Reproduction and identities

Unified commit `a24fde63b53d13ac3ce2fa940504b330c0c2b5d6`, SDK tree
`325fc94eacb63dd97b37b53434d4c4e546ba176f`. A Git-free app resolved 75
dependencies with `cargo metadata --locked --offline --format-version 1`.
Its active closure includes 25 staged SDK packages, all 0.1.0, and
`ic-wire` plus `ic-wire-derive` at 0.34.0. The package identities and
checksums match the staged archive receipt, selected vendor manifests and
Cargo lock. The pinned `nightly-2026-10-15` compiler uses rustc
`7df81381d027710708209f36b98d11b1c88f8d2e`, Cargo `3960fa69b`
and LLVM 23.1.3. The consumer used a private Cargo home and target,
sourced `tools/env.sh` and built with `tools/build-app.py --offline --locked`.
The first prepared wasm64 build finished at 20:41:30 UTC on 2026-11-29.

The ignored `playground/xx15-wave6/` directory holds the app, lock,
installed skill, runner and working notes. The original build and verification
paths are under `/tmp/rsx-wave6-courier.65eN5J`, including `app/`,
`final/courier`, `selected-packages.json`, `build-retry.log` and
`pocketic-initial.json`. The bundled verifier checked 1,642 input and output
hashes before starting PocketIC. A second fresh run from the same verified
artifacts repeated the result at 20:43 UTC and wrote `pocketic-replay.json`.
Keep these original artifact paths for receipt verification.

```sh
./playground/xx15-wave6/replay.sh \
  /tmp/rsx-wave6-release.mySqCt/release/cdk-rsx-0.1.0 \
  /tmp/rsx-wave6-courier.65eN5J/final/courier \
  /srv/shared/code/newstack/playground/private-frozen-binaries/sha256/6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6/pocket-ic \
  "/tmp/courier-replay-$(date +%s%N).json"
```

| Evidence | SHA-256 |
| --- | --- |
| Exact SDK bundle source manifest | `5f78ca0c7e9d005749949af4aee31b74d72c39874e0782012717507ec1b27607` |
| Staged archive receipt | `73fb5e6569c352617eebdd27fddfaca52f5f3f3323f80de09bcc130c0431b5ef` |
| Selected package closure | `f71e4aa3fbcd3e23375e948d97f8a29a90000a67656e1072fc2285acf74d5f9c` |
| App lock | `c2cb4da0385a23795b11a6ccfcc7b92df4d11c7a030d7c73aa1db460af375538` |
| Prepared wasm64 | `4a1448ecd023eb6bdb651fb0183935492aad8faaf8c62e2926d3db184b998b3d` |
| Original build manifest | `8e236e8a99b7f912df8b4540a7b4bb0cbae53b029b7f421d83917acd5a11e52b` |
| Generated Wire schema | `c3f191d6cdab3e7b24ccac54b7accaf24bfafd0cd50270a28aee35666e4d0d79` |
| Generated TypeScript | `e4ca72651e03842cc13fe02316ed10d19e7c1b27117e72e097c25ab6a4cf1d2b` |
| Generated runtime | `f655001c04c6bdfc3060851994fd24f45c78cf072340798c78fb4b3eaa5d30e3` |
| Generated codec | `a2b46dfb80c97347f131c25634f449ed215224c11b033622ce15baf379bb490a` |
| PocketIC executable | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |
| Runner | `79e5c6db172ebf7fe90af65c540cc99fcbc74a80822b717ebf464d951c28150b` |
| Installed result | `6e985c63a3b3fab8fcb42e19ea600e4a4588fe276e69f6ddc742cc1bae2988e9` |
| Fresh replay result | `bc0b1239e02bb6bda92d86eeeee4025f18a5ce6b2c10d4f2082a01b54a320bfe` |
