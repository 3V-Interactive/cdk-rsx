# Candidate target-code findings

These observations apply to the combined candidate Wasm
`5e5429a216cc26a2fba7e6129b7692cefa7f17c10bc55f814bbec542400ca15b`,
with pinned PocketIC instruction prices. They are static emitted-code facts;
execution costs come from the [benchmark audit](../../../bench/results/r8-best-candidate-audit-20261026/qualification.json).

The proposed paired Poly1305 kernel did **not** preserve its intended cheap
widening products. LLVM and WABT both decode its padded function as zero
`extmul` and 52 `i64x2.mul` instructions, using `i64x2.load32x2_u` for cached
operands. The two static block copies each retain 25 products and one full-width
carry multiplication. Its body hash is
`37feb9aaa784dd4a07a4abd079fcabaf31b59512c29c90f6ba6e1ad71eed2ef2`.
The actual complete openings became slightly more expensive, so the experiment
was rejected and the original implementation restored. Intrinsic spelling
alone cannot establish an IC instruction saving.

The dense Ed25519 multiplication bulk loop advances by 640 bytes per group.
It has four contiguous 160-byte coordinate copies, 40 `v128.load` and 40
`v128.store` instructions, with no scalar `i32.load`/`i32.store`, shuffle or
`gather_point` call in that loop. The source layout removes per-record
transposition; sparse jobs and output retain their required gathers. Its body
hash is `811e0a7ee301909834934066a1d4e09e46627527bd495f1cc40159931bcba88f`.
Avoiding the remaining coordinate copies is a possible later experiment;
no saving from that unimplemented change is claimed here.

Raw and prepared selected bodies match their origin-map hashes. The raw Wasm
hash is `99be7938b525bd44934161d8c6dbb2cde4170beb6048f8e90d776bf01074a98f`.
See the [pricing/source review](ic-review.md) for the confirmed instruction and
bulk-copy rules, and the retained [Poly1305 source](poly1305/poly2-candidate.rs)
for the rejected implementation. This review made no SDK, compiler or runtime
changes.
