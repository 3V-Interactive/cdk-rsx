# Frozen adversarial mathematical/source review — 27 October 2026

No concrete acceptance bypass or omitted binding was found in the inspected
hinted BIP340 radix-certificate paths. The fixed-commitment interactive argument
is valid under the conditions below. This review and its exhaustive small-group
tests do **not** establish production readiness, an audited cryptographic
protocol, a security proof for the SHA256/ChaCha20 construction, or correctness
of every curve/SIMD arithmetic kernel. No runtime, source, SDK, persistence,
native compilation or PocketIC changes/runs were made.

Reviewed source: `/dev/shm/newstack-schnorr-soundness-20261027/math`, clean before
and after; factory commit `fd38719c79d0456f7b378d065be6bc369dbfe80c`, SDK gitlink
`33f54b62b46a6693ff6e193a752e052eaa124884`. Read the root/crypto instructions,
query-batch design, R4 report, actual outer batch, input-hint validation, radix
proof, repeated-key grouping, checkpoints, bounded-MSM entry point and update
bindings. The R4 historical measured artifact is separate evidence; this is a
source review of the stated commit, not fresh artifact qualification.

Let the ordinary signature errors be
`E_i = s_i G - R_i - e_i P_i`, and `T = sum_i a_i E_i`. The outer layer hashes
the complete **final ordered** input, with a u32 record count, fixed public-key
and signature sizes, and a u64 length for each message. That framing is
unambiguous within the admitted bounds. `a_0=1`; other weights use ChaCha20
seeded by that hash and rejection sample canonical `1..n-1`, rather than
reducing biased short values or reusing a weight. Sixteen unsuccessful samples
return an error. The prepared R/P/G scalars have the same signs and order as
the ordinary aggregate. This follows the deterministic transcript-seeded CSPRNG
pattern specified by [BIP340 batch verification](https://github.com/bitcoin/bips/blob/master/bip-0340.mediawiki#batch-verification);
the local framed seed hash is not a new signature encoding.

For **fresh independent uniform** nonzero weights, fixing all but a weight
whose error is nonidentity gives at most one accepting choice, hence a bound
`1/(n-1)`. If only `E_0` is nonidentity, rejection is certain. This does not
make the actual publicly seeded deterministic weights independent of a batch
chosen adaptively after hash/ChaCha evaluations. Repeated or attacker-chosen
keys do not invalidate the fixed-error-vector argument; the actual deterministic
batch still needs its usual computational/adaptive-input assumptions. Full
input commitment and the public-key-prefixed ordinary Schnorr challenge prevent
the simple unweighted-cancellation and omitted-key transcript attacks checked
here. No proof of the entire deterministic outer construction is claimed.

For the inner layer, define the canonical scalar digits by
`k_i = sum_j beta^j d_ij`, the actual columns `V_j = sum_i d_ij P_i`, and errors
`Delta_j = W_j - V_j`. The verifier requires both

```
sum_j beta^j W_j = O                     (exact Horner reconstruction)
sum_j r_j Delta_j = O                    (randomized linear relation)
```

If `T != O` but reconstruction passes, at least one `Delta_j != O`. With the
statement and **all W fixed before** independent uniform challenges in
`0..2^t-1`, fix all challenges except one such index. A nonidentity point has
prime order n and `2^t<n`, so at most one remaining challenge can satisfy the
relation. The conditional acceptance probability is at most `2^-t`. Zero
challenges are allowed and included in this bound. Larger unsigned radix digits
do not change the proof: linearity still gives exactly the displayed relation.
This is the applicable argument from [Pinkas's primary MSM article](https://decentralizedthoughts.github.io/2025-02-14-verifiable-MSM/),
whose Fiat–Shamir caveat explicitly warns about prover grinding. Its interactive
small-parameter performance/security discussion does not justify a deterministic
128/160-bit security claim for this adaptation.

`radix_certificate.rs:410` commits the curve/version and base/digit/encoding
contracts through the domain, then b, t, m, the **original** term count, the
complete final-batch transcript and every canonical W byte including identity
flags. `:434` uses a separate column domain and fixed-width column index for
each hash; exactly t output bits become a scalar without reduction. Execution
window, SIMD schedule and grouping are not mathematical parameters and need
not alter those bytes. Original scalar digits and individual c coefficients
are formed before grouping. No statement/column/parameter/order/count binding
omission was found.

An adversary may adaptively search statements and reconstruction-preserving W
vectors, observing these deterministic challenges. In a simplified classical
idealization providing a fresh independent challenge vector for every fully
committed candidate, Q trials give the union bound `min(1,Q*2^-t)`. That sentence
is **not** a proof for this implementation: its compressed 256-bit proof seed,
seed collisions, prequeries to indexed hashes, adaptive statements, query budget
and composition with the outer transcript must be accounted for explicitly.
Increasing t to 160 does not increase SHA256's digest size or the curve's
discrete-log hardness. All replicas derive the same challenges, so replication
gives no independent-challenge amplification. General Fiat–Shamir results are
model-dependent, as discussed by [Bitansky, Garg and Wichs](https://eprint.iacr.org/2012/705);
they are not a ready-made proof of this nested construction. For an invalid
signature batch, an accepted outer cancellation and a false inner proof are
alternative failure routes; their security errors must not be multiplied.

The adversarial source checks found the following necessary conditions intact:

| Condition | Source finding |
|---|---|
| Standard input validity | Shapes and bounds are checked again on every update. Original P and R hints must be canonical finite on-curve **even** lifts. `s=0` is admitted, as required by `0<=s<n`; `s>=n` is rejected. The signature r coordinate is checked against field p, not scalar n. |
| Hint omission from transcript | Accepted P/R Y values are uniquely determined by the original x and even-lift rule. Excluding them from the transcript leaves no alternate valid input interpretation. The direct-field helper checks both field encodings and the curve equation. |
| Arbitrary proof points | Finite W and checkpoint coordinates use checked uncompressed decoding with **either** Y parity; identity requires its flag and zero-filled coordinate slot. Spare bitmap bits and noncanonical/off-curve values are rejected. secp256k1's cofactor-one group leaves no accepted small-order point. |
| Repeated/rogue keys | Every input is prepared before grouping. Only equal validated P slots merge; hash-table collisions compare full canonical x bytes and cannot merge unequal keys. R, G and W retain their bases, even when equal to a P. No key-population assumption enters the inner proof. |
| Exact integers | `c_i=sum_j r_j*d_ij` is accumulated without reduction/truncation. Across b=8..32 and t=128/160, c needs at most 195 bits; group sums need at most 204 bits and remain below n. For b<=28 the maximal digit sum is below 2^32, proving u64 lazy diagonals/carry sums fit; b>=29 uses checked propagation. |
| Bounded MSM | High scalar bits are checked before shorter scheduling. Negative r uses a negated W point, not the full-width residue n-r. Two leading zero bits preserve recoding carry. This entry-point review is not a full SIMD arithmetic audit. |
| Optional checkpoint suffix | Every recurrence `C_j=beta*C_(j+1)+W_j` is checked, with last state W_(m-1) and terminal state O. Backward induction fixes every saved point uniquely and implies the same Horner check. Thus omitting this suffix from the seed is sound here; it cannot provide another accepted suffix for fixed W or bypass the unchanged relation. |
| IC trust boundary | Both ordinary and packed updates allocate fresh scratch and call the full verifier on submitted bytes. No prior query verdict, key cache or saved proof is an acceptance premise. The benchmark report's `verified` field carries the verdict; signature validity does not establish application authorization/replay policy. |

The independent [toy script](../temp/math-toy-proof.py) exhaustively enumerated
720,728 nonzero-error/challenge pairs over ten small prime-group parameter
sets with `2^t<p`. Every fixed error vector meets the `2^-t` bound, including
vectors restricted by false-statement identity reconstruction. Separate
exhaustive checks cover ideal outer nonzero weights with `a_0=1`, all 18,651
small checkpoint/column combinations (accepted suffixes are unique), and all
50 actual b/t integer-bound combinations. This is exhaustive evidence for
those finite models, not a test of the real cryptographic security parameter.

The script also verifies concrete **modified-design** counterexamples. Over
Z/11Z with beta=2, actual columns `(1,0)` give false `T=1`: dropping
reconstruction accepts the actual columns for every r; dropping the relation
accepts `(0,0)`; reusing one challenge accepts supplied `(2,10)` for every reused
r. If r is disclosed first, r=`(1,3)` permits supplied `(9,1)` to pass both
equations. These do not break the actual implementation because it retains
both equations, independent indexed hashes and commitment-before-challenge
binding. Powers of one challenge have a different root bound, also demonstrated.
A deliberately tiny t=2 hashed toy search finds an accepting false witness
after 12 candidates, illustrating grinding without representing a real-curve
attack or asserting an empirical sample equals a theoretical bound.

Reproduce without compiling:

```sh
python3 /dev/shm/newstack-schnorr-soundness-20261027/temp/math-toy-proof.py \
  > /dev/shm/newstack-schnorr-soundness-20261027/reviews/math-toy-receipt.json
```

[The PASS receipt](math-toy-receipt.json) includes all source-file SHA256s,
Python version, exact populations and counterexamples. Script SHA256:
`9fa17be9ceb85ec525951dd172d4b98ac93039a7a8437727f7d7220a7dff467a`.
Receipt SHA256:
`0fc8826cccc39048a1651d55564d166b7b4a7d30a709275b34aa3f37aca74f08`.
Core source SHA256s: `lib.rs`
`4c4456688d4ed536dc1e8ed5f519286f4ab73c57ae9093b3780e14c116422cf6`;
`radix_certificate.rs`
`ae4f28a2c79acea72f283642be525941b0cb3c9337c3753f38efb3461aca62ae`.
