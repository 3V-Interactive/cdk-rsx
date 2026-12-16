# Downstream proof boundaries, 16 December 2026

The integrated implementation at `2103903fa80988727cf0051ff3f46243bc05cb31`
has SDK tree `6f9a4e3e685e2d4b905eca70c12040eb1cb19933`. The installed
Chat fixture originated at `ae7d4b76effd5c23b279b17f132f211092fa5aa0`
and landed as `39195bc79`. These identities locate the reviewed code.
Every qualification run records its own source and compiler closure.

- The [installed pilot](../../../tests/pocketic/rrt-chat/delivery-pilot.mjs)
  reached an uncertain result after peer commit. Manual retry was refused.
  A second sender used the same nonce. Explicit resolution and a populated
  KEEP preserved the first result. With 300 receipts the original key still
  deduplicated. After the next eviction a new execution produced sequence
  302. A sender's separate copy history retained the original key.
- [Replay](../../../verification/docs/workstreams/delivery-replay.md) matched
  29 committed checkpoints. It cannot order cleanup against peer dispatch
  within the same round. The blind-retry control reduced to four actions.
- A short Kani budget expired on the reconciliation path. The completed
  isolated run used the full runner budget and required 19 positive covers
  and both designated failures. It does not attest to peer receipt retention.
- The [registry rehearsal](../../../tests/tools/rehearse-packaged-sdk.py)
  found that the workspace's local certification and compression dependencies
  differ from the upstream crates selected downstream. The
  [manifest](../../../verification/contracts/sdk.json) pins those upstream
  inputs separately. Neither upstream variant receives the workspace proof.
- Altering a tracked input during an application build correctly invalidated
  the build. Reruns need a frozen source tree and fresh output paths.
  The proof consumer also checks real Cargo workflow registrations because
  removed workflows can leave files in the generator output directory.

See the [checklist and reproduction commands](../../../verification/docs/downstream-app-proofs.md).
The [inductive result](../../../verification/docs/workstreams/delivery-induction.md)
concerns the single-operation model. The implementation and installed checks
retain separate assumptions and bounds.
