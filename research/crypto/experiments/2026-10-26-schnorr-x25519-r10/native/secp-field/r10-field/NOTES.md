# R10 field round

One candidate: preserve the shared carry schedule and 75-product multiplication.
Square uses 55 explicit symmetric products, moving each cross factor two into
one of nine cached u32 input limbs. Every doubled limb is at most 0x7ffffffe.
The proof checks rhs=self at the fixed square wrapper and recovers all 19
original coefficients. No point, MSM, API, secret, SDK, manifest or runtime edits.

Native 32 batch +55 secp tests, five proof tests, 9,673 raw four-lane integer
oracle groups and independent polynomial/carry bounds for both modes pass. The
old carry maximum, all 17 retained u32 values and ten output bounds are unchanged.
Native wall speed is not evidence of IC improvement.

Second idea considered but not implemented: narrowing proven-u32 carries before
constant widening multiplication could ideally replace paired full 64-bit
multiplication (cost8) with shuffle3 + two extmuls (cost2). Earlier exact
experiments showed LLVM canonicalizing these constant extmuls back to full
64-bit multiplication, losing the benefit and sometimes retaining extra
conversions. Repeating that source spelling supplies no new candidate. A
materially different representation/reduction exceeds this bounded round.

Root must inspect actual M/S opcodes, ensure unused input doubles disappear
from multiplication, and measure matched N100 Schnorr6/ECDSA21 and N500
Schnorr7 with scalar4/14 controls, unchanged validation and complete fallback.
