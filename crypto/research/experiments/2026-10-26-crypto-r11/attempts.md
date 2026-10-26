# Initial planning and nomination notes

Historical notes before final qualification; current selection is in the
[round report](../../benchmarks/2026-10-26-crypto-r11.md).

# Crypto R11: independent interoperability and optimization

Baseline source: `f6d0b9ae25d4e7949636621399c9f5b791d33e56`.
Baseline artifact: `7456922377c8903d25dc81838dfc1292ff19aa85d1d4f147a9a0aa1ca2be0cb0`.

This round adds live bidirectional Schnorr/ECDSA/Ed25519 and mixed-party
X25519 tests against pinned Noble/OpenSSL. A baseline with the same new test
endpoints is built before importing optimization candidates, so new Wire
metadata cannot masquerade as a performance change.

Targets are individual hinted Schnorr (actual N1 and independent N100),
aggregate Schnorr, X25519 and dependent controls. Keep full validation,
transcripts/coefficients, complete fallback and secret-erasure contracts.
No prior-call key/result cache, SDK/compiler/runtime/pricing change or reduced
work is eligible. Native/source evidence nominates candidates; actual compiled
Wasm checks and complete endpoint instructions select them.

Initial current-build measurement: N1 individual P/R-hinted Schnorr costs
2,526,014 whole / 2,156,457 body / 480,000 page instructions, three identical
calls. N100 individual averages 2,000,694.55 whole instructions per record;
that is a distinct scope. Body/page counters overlap and must not be added.

Candidate sources add an exact fixed32 challenge path, fresh individual
Jacobian equations (G8/G12 comparison), three public MSM inline hints, and X-only
field inlining/guarded PerFour inversion. Native suites and source receipts are
archived alongside this note. Results and final selections are pending.

The initial G8 candidate measures 2,161,754 whole instructions for the one
N1 fixture (three identical physical calls), versus 2,526,014 on the matched
baseline. N100 independent singles cost 165,961,312. G12 costs 2,262,104 at
N1 and 158,643,077 at N100: its extra 160,000 page instructions hurt the
unbatched target, so select G8 for the public single-verification path. A
100-distinct-request N1 comparison is still pending. These builds remain
experimental until the X inlining erasure finding is repaired or removed: new
320-byte return staging escaped the ladder's existing guarded wipe region.
