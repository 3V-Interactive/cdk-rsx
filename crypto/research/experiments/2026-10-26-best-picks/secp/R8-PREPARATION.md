# Public preparation and first bucket assignment, R8

This candidate changes only opaque public SIMD scratch used by the existing
Schnorr MSM. The protocol, full-width weights, window/density selection and
fallback policy are unchanged. It adds no backend or request format.

`PublicSimdAffine::from_affine` previously normalized both coordinates,
serialized them (which normalized again), and decoded them into ten radix-26
limbs. On release wasm64, it now fully normalizes once and uses the existing
read-only limb view. It does not assume all typed affine coordinates are
canonical: direct affine negation may retain a lazy Y. Full normalization makes
the copied limbs identical to canonical byte decoding. Native/debug targets
retain the portable byte conversion, with its duplicate normalization removed.

Negative first bucket assignment previously packed four copies of Y, called a
four-lane negate and unpacked the first lane. It now subtracts the ten limbs
from exactly the same `4*p` bias directly. Its input is an opaque affine Y of
magnitude one; its output retains the former magnitude-two representative.
Every limb operation fits u32 by the existing field magnitude contract. SIMD
endomorphism images alter only X, so their Y retains that input bound as well.

The standalone `PublicField1::negate_unit` helper is private to the public SIMD
module. No existing secret arithmetic, parser, scalar, point or hint validation
changes. Native checks compare first assignments against the complete scalar
group for 100 unrelated keys, signs, endomorphism images, direct affine
negations and identity; the existing full secp/batch suites also pass.

Relevant actual Wire controls remain `fresh-schnorr/simd-jacobian-glv-w7`
(backend6, N100), `fresh-schnorr/simd-jacobian-glv-w8` (backend7, N500), and
`fresh-ecdsa/packed-simd4-dense-g12` (backend21, shared-code control).
This source change has no IC cost claim before root's matching artifact tests.
The native tests do not execute the release-Wasm-only direct limb-copy branch.
Its normalization precondition is explicit above and already supported by the
existing release-Wasm field getter used by the independent ECDSA kernel.
