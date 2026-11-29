# Signed release registry

A controller registers an immutable project maintainer key. A maintainer
publishes an artifact and signed manifest. The canister verifies the signer
and BLAKE3 digest, discards the uploaded bytes, and retains the signed release
in an owner-private Nyxus index. Readers can fetch a release or page through
versions. The signature binds the registry principal, project, version, length,
digest, source URL, and notes.

## Installed rehearsal

The agent installed the bundled creation skill and built the disposable
prototype from 23 staged SDK archives and IC Wire 0.34.0. Independent Node
Ed25519 and Noble BLAKE3 fixtures reproduced the signing preimage and verified
the readback. The canister refused unauthorized caller, wrong key, altered
URL, same-length altered artifact, foreign registry and duplicate publication.
The client checked that rejected writes left the release absent.

The generated client read a 32-row full page and a three-row continuation.
Full rows carried 8,192 UTF-8 note bytes, a 256-byte URL, and populated keys,
digests and signatures. The largest legal request was 336,280 bytes and the
full reply was 275,781 bytes under the default 409,600-byte caps. A 409,601-byte
raw request failed at the installed byte admission check. The generated
controller method paused and manually reopened dispatch with queries still
available and zero outgoing callbacks. Both fresh installed runs passed.

## What the agent changed

- The first stage refused `cdk-rsx-crypto-curves` because its manifest
  disables publishing. `cdk-rsx-crypto-hash` also sets `publish = false`.
  The app completed the same workflow with registry `ed25519-dalek` 2.2.0 and
  `blake3` 1.8.7. The release path for the SDK crypto helpers remains blocked.
  The consumer guide could link to the package availability for those
  advertised SDK components.
- The pinned optimized native descriptor build emitted duplicate drop glue
  for `Map<[u8; 32], Project>` when `ProjectKey` aliased `[u8; PROJECT_MAX]`.
  The same build passed with `[u8; 32]` in the alias. The installed app used
  a transparent, named `NyxusData` key instead. The native comparison
  reproduced the named-length behavior previously reduced with Minima in
  Wave 2. The literal-alias control stopped at native compilation.
  [Prior compiler reduction](../wave-2/codegen-reduction.md)
- The agent rebuilt after adjusting the test to check the raw byte refusal.
  The original test file was part of the build receipt. The app also had to
  adapt the generated constructor tuple and distinguish the byte-array Wire
  principal from the PocketIC transport principal. The packaged Quickstart
  contains the needed pieces. A short indexed host adapter example could
  make them easier to find. [Packaged consumer guide](../../../../cdk-rsx/crates/cdk-rsx/docs/consumer.md#try-the-generated-client-locally)

## Replay inputs

The ignored `playground/xx8-wave5` app contains the signed fixture, archive
selection check, `README.md`, and `NOTES.md`. Its README gives the fresh
canonical build and `tests/installed.mjs` replay commands.
[Common release and tool identities](overview.md#release-inputs)

- Cargo lock SHA-256 `06ea7300914b4df7234f6a4667e53e7cc85927722fe88956f62a3f9cc76c94f7`.
- Prepared Wasm SHA-256 `336f39a8c79a57a08d8a4eefab27ad1d6c32e42e3c884d13df33c8aea37ea149`.
