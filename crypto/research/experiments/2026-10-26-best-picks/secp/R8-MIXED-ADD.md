# Public mixed addition: 7M+4S candidate, R8

This candidate replaces the arithmetic body of the existing public SIMD mixed
addition in both independent ECDSA equations and the Schnorr MSM. It uses the
`madd-2007-bl` formula from the
[Explicit-Formulas Database](https://www.hyperelliptic.org/EFD/g1p/auto-shortw-jacobian-0.html#addition-madd-2007-bl).
It is independently expressed using the existing local field operations; no
upstream source code or new dependency was copied. The existing 4M+2S checked
unit-Z specialization, full Jacobian addition and doubling are unchanged.

Let `ZZ=Z²`, `U=qx*ZZ`, `S=qy*ZZ*Z`, `H=U-X`, `HH=H²`,
`I=4HH`, `J=H*I`, `R=2(S-Y)` and `V=X*I`. Then:

```
X' = R² - J - 2V
Y' = R*(V-X') - (2Y)*J
Z' = (Z+H)² - ZZ - HH
```

The generic body uses 7M+4S instead of 8M+3S. Compared with the old formula,
the nonexceptional result is rescaled by `(X',Y',Z')=(4Xold,8Yold,2Zold)`.
This preserves the same affine point and the existing projective ECDSA final
comparison, including its separately tested rare `x=r+n` branch. Equal points,
opposites, identity, signed affine inputs and inactive ECDSA lanes retain their
existing explicit mask handling. Scalar/point/hint validation, low-S policy,
full-field coefficients, scheduling, windows and complete all-record fallback
do not change. Secret arithmetic has no route to these modules.

## Lazy field bounds

Magnitude means the existing radix-26 contract, not a canonical representative.
Every boundary still satisfies `X<=6,Y<=3,Z<=2`; signed affine Y may be two.

| Value | Bound before reduction | Used bound |
|---|---:|---:|
| `ZZ`, `U`, `S` | one from square/product | 1 |
| `H=U-X` | `1+(6+1)=8` | weak-normalized to 1 |
| `R=2(S-Y)` | `2*(1+(3+1))=10` | weak-normalized to 1 |
| `HH`, `J`, `V` | one from square/product | 1 |
| `I=4HH` | 4 | 4 |
| `X'=R²-J-2V` | `1+2+3=6` | 6 |
| `V-X'` | `1+(6+1)=8` | 8 |
| `2Y` | 6 | 6 |
| `Y'` | product one + negated product two | 3 |
| `Z+H` | `2+1=3` | 3 before square |
| `Z'` | square one + two negated unit values | weak-normalized from 5 to 1 |

All multiply/square inputs are at most eight. The temporary R magnitude ten
never enters a product before weak normalization; its limb arithmetic fits u32.
The existing weak-normalization bound is 31. The H reduction was already paid
by the exceptional-point zero check: a private fused helper now returns both
the weak-normalized value and the same zero mask from that carry pass. Thus the
new body adds two weak reductions, for R and Z, relative to the previous generic
body. Their cost and changed temporary layout may offset the saved multiply;
field-operation counts alone do not establish an IC improvement.

## Qualification boundary

Native checked-array SIMD tests pass 31 batch tests and 54 secp tests, including
the 306 saved ECDSA oracles, both SEC1 formats and low-S policies, canonical/range
and hint error order, explicit rare `r+n`, all exceptional masks, signed points,
horizontal chords, long mixed/full-add chains, full-width Schnorr weights,
fresh100 unrelated signers and capacities1/8/32/100/128/500. Native validation
does not qualify emitted Wasm speed or page costs.

Root should compare existing FULL backend21
`fresh-ecdsa/packed-simd4-dense-g12`, backend6
`fresh-schnorr/simd-jacobian-glv-w7` at N100, and backend7
`fresh-schnorr/simd-jacobian-glv-w8` at N500, preserving controls14/4 and the
saved corpus. There are no new cases or Wire backends. Preparation candidate A
is a separate preceding commit and can be accepted without this formula change.

The exact-source independent Python integer replay passes 9,673 four-lane
groups, including 34,532 lane multiplications and squares each, full conservative
magnitude-eight limb inputs and magnitude-31 normalization. Its input/output
SHA-256 values remain `f2107136e78191a260ba4a9fa27ed9e4c91db1722e600aeb9b4c48aa820f9fee`
and `512abdf59a99f3daa58de509d29a820229deaf84b142b5c33e59db1c0bb2ed5f`.
Exact-source interval analysis still bounds every product/addition below u64 and
all ten output narrows below u32. Private receipts are preserved under
`crypto/tmp/r8-secp/field-oracle/receipt.json` and `field-bounds.json`.

Frozen source SHA-256 values:

| SIMD source | SHA-256 |
|---|---|
| `field.rs` | `6f023ded2138ac95902a296b3e1f65e04abd8f4ec34ee073d3ae224d74fbd4ef` |
| `msm_points.rs` | `28abe54c0e97709f1256a2d21e2d5095780213acbbc2fdcff7c7976f4d034f94` |
| `point.rs` | `edc168b7b38bb1e72c52ee6dffda769e12fd309cec988abd48f70cf5280f76a7` |
