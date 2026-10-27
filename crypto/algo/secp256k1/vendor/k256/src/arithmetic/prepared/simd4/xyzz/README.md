# Experimental public MSM XYZZ coordinates

The [radix qualification](../../../../../../../../../research/benchmarks/2026-10-27-schnorr-radix-r3.md)
compares complete native/Wasm workloads against Jacobian controls.
`cdk-rsx-crypto-batch/wasm-msm-xyzz` explicitly selects these coordinates for MSM
bucket storage and accumulators; without that feature the MSM uses Jacobian.
Both the independent Schnorr ladder and checkpoint
construction/reconstruction keep their existing Jacobian types. Signatures,
scalars, hints, coefficient bounds, transcript hashes and proof bytes are fixed.

The implementation independently expresses the public formulas documented in
the [Explicit-Formulas Database](https://www.hyperelliptic.org/EFD/g1p/auto-shortw-xyzz.html)
(accessed 27 October 2026). It represents affine coordinates by `x=X/ZZ`,
`y=Y/ZZZ`, with `ZZ^3=ZZZ^2`. Every finite external point enters through the
existing checked `AffinePoint` and `PublicSimdAffine` boundary. No unchecked
point constructor, allocation, randomness or IC API is added. These are
variable-time public-verification operations only.

| Operation | Existing Jacobian | Candidate XYZZ |
| --- | --- | --- |
| Mixed affine addition | 8M + 3S | 8M + 2S |
| General addition | 12M + 4S | 12M + 2S |
| Checked affine-pair leaf | 4M + 2S | 4M + 2S |
| Doubling, a=0 | 2M + 5S | 4M + 5S |
| Shared doubling/tripling | 7M + 7S | 10M + 7S |

Counts describe normal finite lanes and omit packing, masks, small multiples,
weak normalization and memory costs. They do not predict whole-call savings.
The fourth cached field coordinate also enlarges buckets and SIMD temporaries;
all added page and copying costs belong in the complete-call comparison.

The new doubling is derived from the established A/B/C/D/E/F core: `B=Y^2`,
`C=B^2`, `D=4XB`, `E=3X^2`, `X2=E^2-2D`, `Y2=E(D-X2)-8C`, followed by
`ZZ2=4B*ZZ` and `ZZZ2=8YB*ZZZ`. The shared tripling represents the original
point as `(D,8C)` at the doubled denominator, then applies a common-denominator
addition. A finite H=0 would imply order one or three, impossible in this
validated prime-order group. Identity lanes are restored explicitly.

All multiplication and square operands stay within the existing magnitude-eight
field contract. The persisted scratch invariant is `X<=6, Y<=3, ZZ<=1, ZZZ<=1`.
For general addition, reduced U/S values give H/R<=3; for mixed addition H<=8
and R<=6. Products/squares yield magnitude one, so result X<=6 and Y<=3;
both denominator caches are field products of magnitude one. In doubling,
`X+B<=7`, weakly reduced D<=1, E<=3, X2<=4 and reduced Y2<=1. `4B<=4` and
`8YB<=8` enter the denominator multiplications. For tripling, reduced 8C<=1
gives H<=6 and R<=3; the largest Y product operand is `V-X3<=8`. Negation
weakly reduces Y. Unit-denominator specialization checks both raw caches and
falls back if either finite lane is not exactly one.

Finite normalization batch-inverts ZZZ; `(ZZ/ZZZ)^2=1/ZZ` supplies X scaling.
Identity factors are skipped. Native tests cover all identity masks, equal and
opposite points, endomorphism images, mixed-add fallback, indexed masks/tails,
lazy long chains, maximal X/Y representatives and magnitude-one p+1 denominator
representatives. A wrapper test also enters the normal secp crate test gate.
Vendor-private tests require an explicit vendor-k256 test command; ordinary
workspace tests do not execute dependency unit tests.
