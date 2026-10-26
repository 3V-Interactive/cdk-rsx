# X-only field candidate checks

Starting point: harness `128860ace8349c6cbd1ab489f4d2c317e96308cb`.
This local experiment changes only `montgomery/simd128/field.rs`; the shared
Ed field, ladder, caller buffers and public API are unchanged.

Candidate 1 uses 75 exact widening products for multiplication. With t=2^51,
f=E(t)+2^26 O(t) and g=G(t)+2^26 H(t), compute A=EG, B=OH and
C=(E+O)(G+H), each cyclic modulo t^5=19. Even coefficients are A+2tB,
including 38B4 at index zero; odd coefficients are C−A−B. These reconstructed
coefficients equal the original 100-term formula exactly. Carry, subtraction,
square and a24 routines remain unchanged in this first candidate.

The input envelope stays ≤2R, R_i=radix_i−1+65536. Every reconstructed
coefficient is nonnegative. Maximum new pre-scaled sum is 3,830,185,908 <2^32;
maximum u64 intermediate is 3,129,127,298,941,322,448 <2^62. Fixed reduction
returns the same old limbs, including the possible small excess at limbs1/5.
No branch, memory address or arithmetic schedule depends on secret data.
This source analysis is not a formal or compiled constant-time proof.

`generate.py --check` reproduces the multiplication expressions independently
of formatting/comments. `probe.py` parses the actual Rust expressions, proves
polynomial identity and nonnegative subtractions, checks exact u32/u64 bounds,
propagates conservative carry intervals and compares 4,099 inputs per operation
against Python arbitrary-precision modulo 2^255−19. `mul75-proof.json` freezes
its field source hash and complete output. It is not a Wasm execution receipt.

`crypto/algo/curves/tests/x25519_field.rs` includes the actual selected kernel
and actual native checked lane helpers. Its independent direct 100-term u128
convolution checks 8,224 lane inputs per operation, including reachable extrema;
a separate test checks 8,224 subtraction cases across the advertised <3.5-radix
input envelope. No new dependency or external code is introduced.

Native validation uses the pinned SDK compiler, serial32 and optimized tests
with overflow/debug assertions. The curves and HPKE suites pass: field checks,
RFC7748 vectors/1000 iterations, all408 OpenSSL C answers, N100/N500/tails,
zero/noncanonical/twist/clamp cases, RFC9180 exact outputs and fresh upstream
HPKE context comparisons. No installed-Wasm cost or speedup is claimed here.
Root owns emitted-code inspection and matched whole-call IC measurements;
source product count alone does not establish a performance gain.

Candidate 2 is a separate square-only follow-up. It retains55 products, moving
all off-diagonal factors2 into u32 input limbs (at most4x for odd limbs, from
their alternating-radix coefficient). The largest new doubled limb is
268,959,736 <2^29; the largest square intermediate is
2,248,848,820,973,077,548 <2^61. It removes45 wide-result doublings without
the extra reconstruction costs of a proposed45-product Karatsuba square.
Only the selected55-product square is implemented. Every raw z coefficient
still matches the original square exactly; carry/sub/a24/add remain unchanged.

`generate.py --square --check` checks this selected square. Its source-pinned
`square32-proof.json` includes both final operations and unchanged helper hashes.
Both candidates pass the same34 native tests and independent probe; the private
native target is64 MiB. Compiled opcodes, memory copies, cost and constant-time
control flow still require root's actual-target review. No speedup is inferred
from the native timings or multiplication count.
