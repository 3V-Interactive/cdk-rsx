# Rental maintenance desk

Tenants file and track repair jobs for their own properties. Managers assign
contractors and move jobs through resolution. One Hylix owner stores Ashroot
properties, contractors, jobs, and a compound queue index. A continuation
includes both the due day and job ID so it can pass a tie. The property
relationship uses `Restrict` and the contractor assignment uses `SetNull`.

## Installed rehearsal

The Git-free build used 24 SDK archives, IC Wire 0.34.0, and both packaged
application skills. A fresh V1 prototype passed before the agent froze V1 and
its generated client. The populated simulated production rehearsal seeded
35 jobs with 3,072-byte descriptions and wide integer IDs. A full page and
three-row continuation passed through a tied due date. The canister rejected
cross-tenant reads and writes and a 409,601-byte raw request. Deleting one
contractor cleared seven assignments. The referenced property stayed protected.

The same-path V2 build passed compiler preflight and Running KEEP with an
unchanged memory definition. V1's generated client read the same 100,048-byte
V2 reply that exposed 32 present tagged labels to the V2 client. V2 saw no
labels on V1's 99,244-byte full reply. After KEEP the original client submitted,
assigned, advanced, and retrieved a fresh job. It also retested the compound
index and relationship behavior. The controller switch held dispatch with no
callbacks and the app remained available for local updates. The lane observed
the switch through local reads and writes. An independent replay from the
original prepared images passed.

## What the agent changed

- A named const in `Text<MAX_DETAILS>` passed native checking but caused a
  pinned wasm64 compiler ICE during Ashroot `DeclaredMemory::__CDK_RSX_ABI`.
  The error reported `expected a computed const, got AliasConst`. The same
  declaration with `Text<3072>` built and installed. The app's
  `trial/named-const-ice.patch` reproduces the one-field change.
- Rust `pub(in crate::desk)` marker types leaked through the database's public
  associated types and caused E0446. Declaring those markers `pub` inside the
  private memory module fixed the compilation and kept owner access scoped.
- The packaged Treasury and Quickstart examples supplied useful separate
  pieces. The agent read macro source to combine a Hylix provider, an opaque
  Ashroot database, the typed root, and `error = cdk_rsx_ashroot::Error` on the
  root and actor service. A local Hylix typed-root recipe could show that path
  and keep expected business refusals distinct from storage errors.
  [Ashroot conventions](../../../../cdk-rsx/crates/cdk-rsx-ashroot/docs/convention.md) ·
  [Store authoring](../../../../cdk-rsx/crates/cdk-rsx-store/docs/authoring.md)

## Replay inputs

The ignored `playground/xx4-wave5` app includes `NOTES.md` and
`trial/rehearse.sh`. The script copies V1 to a Git-free path, builds and
verifies it, applies the V2 DTO patch at the same path, then replays the
original client through KEEP. It preserves the original artifact checksums
when the source path changes from V1 to V2.
[Common release and tool identities](overview.md#release-inputs)

- Cargo lock SHA-256 `32ce02c6b098a4d233faac0e3c2aaabb62366bf510d736a3b8728dd024596d23`.
- V1 Wasm SHA-256 `1075f46ef087f52d2920c586d73c1b6486493be86eff313f3536eb49d3111221`.
- V2 Wasm SHA-256 `808176d4074990a1ad7e3de0e270be342a78b2a0fb890e35e4118d862d82bf62`.
