# Sealed procurement inbox

Sol 6.2 Max built the prototype from the app-create skill, the packaged
Nyxus Quickstart, and the owning Store, Collections, Wire, and HPKE guides.
The standalone app resolved 30 SDK packages and IC Wire 0.34.0 from the
staged Cargo source replacement. The agent verified all 685 recorded file
checksums across those packages. Source, runnable instructions, the generated
client runner, and detailed notes are in `playground/xx7-wave7/`.
[Release inputs](overview.md#release-inputs-and-control)

Invited suppliers sealed synthetic quotes on their hosts. The canister
stored ciphertext in Nyxus `SharedBytes` with idempotent receipt metadata.
Only the designated reviewer could list receipts and retrieve ciphertext.
Base HPKE from the packaged crate interoperated in both directions with
`hpke-js` 1.8.1. The reviewer refused to open altered envelopes and envelopes
for another recipient, even though their authorized uploads received storage
receipts. The fixture uses one tender, fixed participants, and disposable keys.

Two fresh local installs ran the same prepared wasm64 and generated client.
Both read 32 stored envelopes byte for byte and checked authorization,
pagination, exact retry, conflicting duplicate, and capacity refusal. The
largest 393,216-byte quote produced 393,294 request bytes and 393,269 reply
bytes within the 409,600-byte frame cap. Truncated and over-limit frames
were refused. The lane covered a fresh-install prototype.

| Input or artifact | SHA-256 |
| --- | --- |
| App Cargo lock | `6513096441748a6b0eae06ebe00899b5295c4069cf4b387cdaf4bdecc1924968` |
| Prepared and installed wasm64 | `5f6a1e04af058ce843f288f43be36fb96a3a671658819cdb77ff6b85ab8714c0` |
| Generated TypeScript client | `7232e30fc762507fec9bb7e7da9ef8ae4c4b803c2e65c0d051d79baba05602a6` |

## Authoring findings

- The first app compile needed an explicit `Bound<(Principal, u64)>` on
  the pagination cursor. The app-side correction restored standard range
  iteration. The prepared release build and installed runner completed
  about 12 minutes after discovery, including the shared staging wait.
- The packaged guide runs `npm ci` in the bundle's host directory. A shared
  read-only bundle works better when the recipe copies host tools into each
  app's run directory before installing dependencies. The fixture copied its
  lock and installed its own host packages there. [Consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#try-the-generated-client-locally)
- The agent found the exact `raw request exceeds endpoint byte allowance`
  message in the resolved facade source while writing the frame-cap check.
  Showing it alongside the visitor-budget diagnostics would make it easier
  to distinguish a frame-size refusal from a decode budget. [Wire limits guide](../../../../cdk-rsx/crates/cdk-rsx-wire/docs/guide.md#limits-and-owned-values)
