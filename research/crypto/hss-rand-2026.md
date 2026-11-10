# Modified ECDSA batching: 2026/663

The supplied full [paper](https://eprint.iacr.org/2026/663) has SHA-256
`5f08c1c0176fb341b371004e16bb9dfcbeb9f352d84048e8740a1b1d3c82e717`
(724,864 bytes, 20 pages). This review distinguishes the proposed construction
from the independently weighted explicit-R implementation in
[the batch crate](../../cdk-rsx/ver1/crates/crypto/batch/README.md). It is not an independent proof or
an installed-Wasm qualification of HSS.

With group order n, generator G, nonce point R, key Q and hash h, define
`r = x(R) mod n`, `u = h/s mod n`, `v = r/s mod n`. The individual equation is
`R = uG + vQ` (paper p.4, equation1).

NMVR-rand samples independent approximately128-bit coefficients z_i and checks
`sum(z_i*u_i)G + sum(z_i*v_i*Q_i) - sum(z_i*R_i) = 0` (p.5, equation3).
Our classical explicit-R control instead uses the unnormalized residual
`sR-rQ-hG` and independently derived full-field coefficients. The costs and
coefficient distributions differ despite equivalent individual equations.

HSS-rand chooses one shared half-size U. A signed approximate half-EEA finds
c_i,d_i with `c_i*v_i = U*d_i mod n`; verification checks
`sum(c_i*u_i)G + U*sum(d_i*Q_i) - sum(c_i*R_i) = 0`
(pp.5–6, equations4–6). Algorithm1 returns `d = c*a mod n`, with
`a = v_i/U mod n`; signed lengths and pair sign normalization require care.
These coefficients depend on U and v_i; they are not independent randomizers.

The paper's explicit-point signature is96 bytes (`x || y || s`), while its
recovery representation carries r,s and recovery information. Our compressed-R
65-byte format is a separately specified experimental representation. None is
the ordinary64-byte ECDSA signature with a32-byte checked inverse hint.

The author sources inspected are
[Bitcoin-based70a2fa91](https://github.com/iremkp/bitcoin_ecdsa/tree/70a2fa91041bc761e1750489266262ffee51d376)
and [OpenSSL-basedca91f758](https://github.com/iremkp/ossl-ecdsa/tree/ca91f758073572ac22d16e58bc5977781f5945a7).
They identify the implementations as experimental; relevant copied code needs
its file-level MIT/Apache notices. Their repository snapshots do not establish
that every published measurement used exactly those commits.

Before promotion, establish the dependent-coefficient soundness assumptions,
its deterministic full-transcript adaptation for replicated execution, strict
point/scalar/low-S acceptance policy and fail-closed coefficient generation.
The independent-weight justification does not automatically apply to HSS.
Valid-input timing alone cannot settle these questions. The primary ordinary
ECDSA benchmark continues to validate100 incoming public keys and checked
inverses in the same call, without a prior-call cache.
