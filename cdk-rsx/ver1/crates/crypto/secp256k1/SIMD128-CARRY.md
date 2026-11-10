# Public SIMD128 paired-wide carries

The current public Fp4 multiplication/squaring implementation preserves the
pinned radix-26 convolution, interleaved carry order, constants and final
representation. Signing and the existing scalar/CT
field and point paths remain unchanged.

The earlier R4 compiled field functions each contained 27 narrowing shuffles
followed by 17 low and 17 high unsigned re-extensions. Seventeen narrowed values are
only reduction intermediates: u0..u8, t9, t0..t2 and four carry aliases. This
implementation retains those values as paired u64x2 vectors, narrowing only the
ten actual output limbs. Public field/point APIs, storage, signature formats,
validation and schedulers do not change.

Thirteen retained values are explicitly masked to at most 2^26-1. The four
unmasked carry upper bounds are 0x800000fe, 0x400001e, 0xf4400c and 0x100001.
Each is below 2^32, so retaining its old unsigned value is exactly equivalent
to the former truncate-then-zero-extend. Nonnegative interval evaluation of the
exact new source keeps every wide product/add below 2^64, with maximum bound
0x9000011fc0000609; all ten output limbs retain magnitude-one bounds. The proof
uses independent full mask ranges and the conservative input envelope
low limbs <=2^30-1, top <=2^26-1. It assumes no lucky correlations.

Native-stage receipt, 2026-10-26: the
[reproducible interval checker](tools/bound_public_fp4.py) and
[independent native integer oracle](tools/check_public_fp4.py) retain their
[receipts](audit/fp4-wide-carry-native.json). The checked native model passes
9,673 four-lane groups, including 34,532 lane multiplications and the same
number of squares, full loose limb bounds, magnitude-31 normalization, all
selection masks and exact zero representatives through 62*p. The full 48-test
secp suite and 26-test Schnorr batch suite also pass, including meaningful fresh
100-signer APIs, malformed inputs, all 306 saved ECDSA vectors, exceptional
points and both SIMD schedules. These are correctness checks, not native speed
claims. The exclusive native target is 32 MiB, with j4 and no new dependencies.

The historical profile motivated removing repeated narrow/re-extension pairs;
the exact widening-product count and constant reductions are unchanged.
Retaining wide values can also change local moves and live vectors, so source
counts alone do not establish a saving. Current installed qualification and
whole/body/page results belong in the [measured choices](../../../../../research/crypto/best.md), which
link their exact artifacts. The native counts above identify that proof stage,
not the current combined regression suite.

Primary mathematical/reference inputs remain the pinned RustCrypto
[field schedule](../vendor/k256/src/arithmetic/field/field_10x26.rs),
[libsecp256k1 magnitude contract](https://github.com/bitcoin-core/secp256k1/blob/master/src/field_10x26.h)
and existing [Wasm SIMD128 lane semantics](https://github.com/WebAssembly/spec/blob/main/proposals/simd/SIMD.md).
The new field adaptation keeps Apache-2.0 OR MIT licensing. Checkers and these
notes are local Apache-2.0 code. No runtime, IC pricing, SDK or unsupported ISA
change is involved.
