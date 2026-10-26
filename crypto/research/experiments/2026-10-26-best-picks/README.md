# Best-pick optimization round — 2026-10-26

This round starts from `99efe81337c003031001487dc4b2e5f7f0e7c220` and the
[preferred measured choices](../../../best.md). Candidates are isolated until
native checks and matching IC measurements establish their costs. The SDK,
PocketIC binary, instruction prices, input contracts and acceptance policies
remain unchanged.

| Lane | Candidate direction |
|---|---|
| secp256k1 | Remove public-coordinate conversion/copying and compare mixed-add formulas. |
| Ed25519 | Reduce strict independent SIMD verification work without changing point acceptance. |
| X25519 / HPKE | Use selected DH kernels in complete fresh DHKEM/HPKE compositions. |
| BLAKE3 / AEAD | Reduce transient materialization and use cheaper exact SIMD products. |
| ML-KEM / SABER | Remove polynomial conversion/copying and reuse checked vector arithmetic. |
| RSA | Reuse the existing specialized public-key preparation routine. |

Primary measurements execute 100 operations in one physical update, with
fresh input-specific preparation inside the documented interval. Full ingress
and staged-input contracts stay separate. Whole-message instructions retain
page fees and all wrapper costs; raw body counters and page fees are separate
columns. Failed batches, invalid inputs, output retirement and secret erasure
remain part of their applicable contract. Capacity checks supplement the
primary workload rather than replacing it.

The [IC/Wasm review](ic-review.md) confirms the pinned pricing and identifies
exact SIMD-product and bulk-copy opportunities.

The baseline uses the immutable R7 artifact and unchanged input corpora. Each
candidate must survive the combined build before becoming a preferred choice.
Unsuccessful candidates remain recorded as experiments, without adding unused
production backends. The selected implementations and matching costs are in the
[benchmark report](../../benchmarks/2026-10-26-best-picks.md). The expensive
paths and rejected alternatives remain inspectable here:

- [Pricing and source review](ic-review.md).
- [Emitted-code findings](emitted-code.md): packed Ed25519 doubling removes
  transposition; the proposed Poly1305 widening products did not survive LLVM.
- [Selected secp preparation](secp/R8-PREPARATION.md) and the rejected
  [mixed-add proposal](secp/R8-MIXED-ADD.md) with its [exact patch](secp/mixed-add.patch).
- [Rejected Poly1305 source](poly1305/poly2-candidate.rs),
  [patch](poly1305/candidate.patch) and [native receipt](poly1305/native-candidate.json).
- [Initial hash candidate](hash/native-candidate.json). Final hash initialization
  specializes its fixed protocol flags at build time instead of sharing a
  packed-argument path across the three modes.

Poly1305 and the additional mixed-add formula were removed from production
source after matched IC calls became more expensive. The source-known hash
specialization uses one implementation body and no runtime backend selector.
A later Ed25519 experiment could remove the remaining coordinate copies;
no cost saving from that unimplemented idea is counted in this round.
