# Public SIMD128 finite-mask paths

The current finite-lane point paths leave every Jacobian formula and lazy bound
unchanged. It removes pure work whose selection mask is zero:

- Mixed/full additions compute r==0 only for finite lanes where h==0. Those
  are the only lanes where r distinguishes doubling from opposite points.
- Infinity, unchanged-operand and inactive-lane selects run only when their
  masks can affect an output. Finite double/negate results avoid a zero-mask
  identity selection.
- Affine replacement coordinates are assembled only when an accumulator is
  actually infinity. Full ECDSA SIMD groups return their result directly.

Skipped normalizations and zero-mask selections are pure; no input validation,
coefficient, point operation, equation or error policy is skipped. In particular,
r=0 with h!=0 still runs the normal addition formula. An explicit endomorphism
horizontal-chord test covers that case. Identity/equal/opposite transitions,
all lane masks and sparse groups retain their existing independent oracle
coverage. Internal fields remain bounded X<=6,Y<=3,Z<=2; no signing or CT path
routes through these public-only methods.

Native-stage receipt, 2026-10-26: the secp suite (51 tests) and Schnorr batch
suite (26 tests with the SIMD feature) passed on that composition. Those counts
preserve the native proof stage. The current implementation combines these
paths with indexed gather/scatter, paired-wide carries and the checked
affine-pair scheduler. Installed qualification, branches, copies and actual
whole-call/page costs are recorded in the [current measured choices](../../../../../research/crypto/best.md).
