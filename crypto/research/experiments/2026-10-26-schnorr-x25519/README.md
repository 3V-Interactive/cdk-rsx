# Schnorr and X25519 optimization round — 2026-10-26

This round starts at `128860ace8349c6cbd1ab489f4d2c317e96308cb`, using the
[qualified best-pick round](../../benchmarks/2026-10-26-best-picks.md) as baseline.
The primary populations remain 100 different incoming Schnorr signers and
100 independent X25519 agreements in one physical call. N500, error/tail and
dependent ECDSA/HPKE controls supplement them. SDK, instruction pricing, Wire
contracts, full-field weights, validation, all-record fallback and owned secret
erasure are unchanged.

## Frozen candidate evidence

The seven initial commit patches and bounded follow-up below are gzip archives. Native/source checks
qualify candidates for the IC screen. **The corrected combined version is selected and qualified**; see the [final report](../../benchmarks/2026-10-26-schnorr-x25519.md). The [evidence map](evidence.json) records every full commit/parent,
compressed and uncompressed patch hash, original receipt path and archived hash.
Later root integration/provenance changes are separate from these commit diffs.

| Candidate area | Source patches | Native/proof entry points |
|---|---|---|
| Borrowed affine inputs and first-affine eligibility bitmap | [24db3014](source/schnorr-msm-24db3014.patch.gz), [cfd6ac6e](source/schnorr-msm-cfd6ac6e.patch.gz) | [source/native review](native/schnorr-msm/r9-source-native-review.json), [schedule parity](native/schnorr-msm/r9-schedule-parity.txt) |
| Signed paired-limb Karatsuba for public secp256k1 SIMD convolution | [a6a59d2e](source/secp-field-a6a59d2e.patch.gz) | [receipt](native/secp-field/r9-field/receipt.json), [final bounds](native/secp-field/r9-field/karatsuba-bounds-final.json), [final integer oracle](native/secp-field/r9-field/karatsuba-final-oracle/receipt.json) |
| X25519-only even/odd field multiplication and bounded square pre-doubling | [9c5f2916](source/x-field-9c5f2916.patch.gz), [5f872fbf](source/x-field-5f872fbf.patch.gz) | [multiplication bounds](native/x-field/r9-field-mul75-proof.json), [square bounds](native/x-field/r9-field-square32-proof.json) |
| Clamped low-bit suffix doublings and fixed top-bit ladder specialization | [e1b9c2a7](source/x-ladder-e1b9c2a7.patch.gz), [f617aa17](source/x-ladder-f617aa17.patch.gz) | [suffix full native tests](native/x-ladder/x-r9-tail-full-tests.log.txt), [top/suffix full native tests](native/x-ladder/x-r9-top-tail-full-tests.log.txt) |

The bounded [561b9c10 correction](source/secp-field-561b9c10.patch.gz) follows
`a6a59d2e`: retain the 75-product multiplication proposal, restore the fast
55-product square through compile-time carry specialization. Its separate
[receipt](native/secp-field/561b9c10/receipt.json),
[multiplication bounds](native/secp-field/561b9c10/mul-bounds.json),
[square bounds](native/secp-field/561b9c10/square-bounds.json) and
[oracle](native/secp-field/561b9c10/oracle/receipt.json) preserve the new source
hashes without overwriting the original candidate evidence. Native checks pass
31 batch/55 secp and four proof checks; installed savings are recorded separately in the final report.

The public-field final oracle records 34,532 multiplication/square lane checks
plus 1,040 normalization groups. These are checked native lane models and exact
integer/interval proofs, not actual Wasm timing. Initial and final source-hash
receipts remain distinguishable; same-byte JSON/stdout duplicates share one
archive file, with every original path retained in the map. Logs preserve their
original workspace context; use the map's local paths after playground cleanup.
No targets, compiler caches, executables or generated oracle output corpora were
copied. Existing assets and PDFs were not removed.

## Combined integration and selection

The separately archived [integrated native receipt](native/integration/integrated-native.json)
and [log](native/integration/integrated-native.log.txt) report **315 passed / one
existing ignored / 39 suites**, with 488 source/Cargo/bin/patch inputs unchanged.
The [canonical build receipt](native/integration/combined-build.json) identifies
combined Wasm `45bdc7a0471b484306ca415c57bb40ecc5171a911e411769ddf4bc113e1e8dd9`.
This initial build is retained separately from the final selected artifact.

Complete endpoint/body/page counters and emitted Wasm decide acceptance or
rejection. Reduced source multiplication counts and native wall time are not IC
cost estimates. The earlier [failed SIMD substitution](../2026-10-26-best-picks/emitted-code.md)
illustrates why those distinctions matter. The initial combined screen improved the primary Schnorr/X25519 workloads but
regressed dense N100 ECDSA from 115,914,363 to 116,039,747 whole instructions
(+0.108%). The bounded 75M/55S correction is selected after final qualification alongside
the other candidate changes; the original generic square-carry tradeoff is
rejected. No standalone per-commit speed attribution follows.
Combined results do not isolate every per-commit gain. The scheduler-only control and final selected costs are pinned in the final report.


The verified [final2 build](native/integration/final2/final2-build.json) uses
Wasm `f998b04946c7ba0a12804ae2f875fddc41f025197cb12b72880c0745553ef4cc`;
315 native passes/one existing ignored are pinned in the separate
[final native receipt](native/integration/final2/final-native.json) and
[log](native/integration/final2/final-native.log.txt). A README edit during the first
final build correctly tripped its source guard; [failure receipt](native/integration/failed-README-guard/final-build-attempt1-sourceguard.json)
and [log](native/integration/failed-README-guard/final-build-attempt1-sourceguard.log.txt)
are retained. No artifact was published from that attempt. The clean retry
verified 344 runtime source records and all 10,394 archived sources. Final N100 signature, X25519 and HPKE triplicates passed. The [qualification](qualification/qualification.json), [handoff](qualification/handoff.json) and [comparison](qualification/comparison.csv) retain exact coverage, including inherited X edge evidence. [Preferred choices](../../../best.md) now use the selected measured paths.
