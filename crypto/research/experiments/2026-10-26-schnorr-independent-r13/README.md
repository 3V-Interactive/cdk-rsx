# Independent Schnorr optimization — R13

Base: `f9892f33`; baseline Wasm
`4c5fe56cefa64a2a58582f2b20b065508e99b038648cf870a194338334b80295`.
The [selected report](../../benchmarks/2026-10-26-schnorr-independent-r13.md)
and [JSON costs](../../benchmarks/2026-10-26-schnorr-independent-r13.json) own
current results; the [R12 report](../../benchmarks/2026-10-26-schnorr-independent-r12.md)
retains the previous qualification.

Selected changes: G10 for actual singles, shared public radix32 GLV, transposed
SIMD accumulator blocks, and bounded private G/Q table import after one public-key
normalization. Full per-record checks and exact verdicts remain. No prior-call
signer/result cache, randomized aggregate substitution, SDK change or secret
arithmetic change belongs to this round.

- [Build](qualification/build.json), [native tests](qualification/native.json),
  [compiled inputs](qualification/compiled-inputs.json) and
  [target workspace](qualification/workspace-target.json) pin the artifact.
- [Final audit](qualification/qualification.json) and
  [frozen handoff](qualification/handoff.json) own the complete call/trace,
  error, interop, controls and server-closure evidence.
- [Source/research review](source/review-notes.md),
  [exact cost decomposition](source/combined-cost-decomposition.json),
  [unit bounds](source/unit-source-review.md) and
  [emitted review](source/unit-emitted-review.md) separate proofs from measurement.
- [Frozen inputs](../2026-10-26-schnorr-independent-r12/qualification/corpora/index.json)
  are reused byte-for-byte: primary7ea, capacityad504 and random interopc9.
- [Future intra-point SIMD](source/future-intra-point-simd.md) is an unimplemented
  research opportunity, with packing/codegen costs still unmeasured.

Other receipts retain intermediate G10/combined screens, native/raw-limb oracles,
lossless inactive-artifact archives and completed-worktree/cache cleanup.
Historical absolute paths remain evidence identities. Archived `.rs.txt` and
standalone oracle sources are noncompiled research, not runtime compatibility
paths. For copied coordinator files, the qualification copy index maps frozen
original locations to their committed locations.
