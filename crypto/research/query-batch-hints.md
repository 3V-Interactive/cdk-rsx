# Query-produced Schnorr batch hints

Design and implementation experiment, 26 October 2026. The
[allocator-free protocol](../algo/batch/src/radix_certificate.rs) and
[query/update benchmark](../bench/radix.md) implement the radix certificate.
Four reviewers examined the algorithms, mathematics, papers and IC trust
boundary. This remains a derived experimental protocol, not a published or
audited signature protocol.

## Workload and baseline

A query independently checks 105 ordinary BIP340 signatures with checked P/R
Y-coordinate hints, removes five invalid records, and returns the selected 100
for an update. The update must independently establish validity. Query filtering
does not certify its result: the IC explicitly permits a dishonest node to
return dishonest query replies. A certificate authenticates previously committed
certified data, not a fresh calculation performed by the query. See the
[IC query trust model](https://docs.internetcomputer.org/references/ic-interface-spec/https-interface/#synchronicity-across-nodes)
and [certified data](https://docs.internetcomputer.org/references/ic-interface-spec/canister-interface/#certified-data).

The [qualified R13 baseline](benchmarks/2026-10-26-schnorr-independent-r13.md)
costs **57,221,619 complete-call instructions** for 100 distinct signers,
32-byte messages and P/R hints; page fees are 1,120,000, included in that total.
Exact independent verification of 100 costs 100,700,230. These are measured
costs; none of the proposed certificates has a measured IC cost.

The current [SIMD aggregate](../algo/batch/src/simd_msm.rs) constructs 201
weighted curve terms, then GLV produces 402 signed components of at most
128-bit magnitude. Its W7 recoder uses 129 bits including carry, 19 windows and
64 buckets. The implementation already avoids square-root lifts through the
checked input hints and uses no coordinate inversion in the aggregate MSM.

## First experiment: radix-column MSM certificate

Represent the existing complete weighted batch equation as

\[
T=\sum_{i=0}^{200} k_iP_i=O.
\]

The 201 terms include the generator with its computed scalar. The verifier
recomputes all ordinary BIP340 challenges, batch weights and canonical
\(0\le k_i<n\) from the final ordered 100-record input. No signature or
challenge format changes.

Choose \(\beta=2^b\), \(m=\lceil256/b\rceil\), and decompose the scalars into
digits \(k_i=\sum_j\beta^jd_{ij}\). The query supplies one curve point per
column:

\[
W_j=\sum_i d_{ij}P_i.
\]

The update performs **both** checks:

1. Reconstruct \(\sum_j\beta^jW_j\) with a Horner sequence and require identity.
2. Derive independent-looking \(t\)-bit coefficients \(r_j\) from a
   domain-separated Fiat–Shamir transcript committing to the complete original
   statement, protocol parameters and **all** canonical column points. Compute
   the bounded integers \(c_i=\sum_jr_jd_{ij}\) and check
   \(\sum_i c_iP_i-\sum_jr_jW_j=O\).

Negate the W point bases rather than representing negative r as n-r: the
latter restores full-width scalar work. A specialized bounded-scalar MSM is
needed; the current non-GLV path always recodes 257 bits. There must be no
unchecked truncation of externally supplied scalars.

Derive a distinct challenge per column using a specified CSPRNG expansion or
hashing its column index. Reusing one coefficient for every column is unsound;
powers of one challenge have a different polynomial soundness bound.

For t=128, engineering parameters are:

| Digit width b | Column points m | Raw hint bytes | Maximum c bits | MSM terms | Extra reconstruction |
| ---: | ---: | ---: | ---: | ---: | --- |
| 4 | 64 | 4,104 | 138 | 265 | 252 doublings + 63 additions |
| 8 | 32 | 2,052 | 141 | 233 | 248 doublings + 31 additions |
| 16 | 16 | 1,026 | 148 | 217 | 240 doublings + 15 additions |
| 32 | 8 | 513 | 163 | 209 | 224 doublings + 7 additions |
| 64 | 4 | 257 | 194 | 205 | 192 doublings + 3 additions |

The implementation supports b=8/16/32; b=4/64 remain theoretical comparison
rows. Raw bytes mean 64 bytes per finite point slot plus an identity bitmap; protocol
framing is additional. Use canonical zero-filled identity slots. Finite points
need canonical x/y and curve checks, with either Y parity allowed. Supplying full
coordinates avoids introducing square-root decompression for the proof points.
The r terms are at most 128 bits, although the shared MSM loop may use the c
bound. The current baseline is **402 streams of 129 bits**, so the proposed
streams are fewer but individually longer. No instruction reduction follows
from this table alone. The new bounded signed recoder reserves two leading zero
bits: one zero can still lose a final carry when window rounding ends on that
bit. For example, the 148-bit coefficient bound uses a 150-bit schedule, which
still occupies 22 W7 windows. Maximal-scalar tests cover every width/window
alignment; the unchanged original GLV path keeps its qualified schedule.

This generalizes the bit-column protocol in
[Pinkas's primary article](https://decentralizedthoughts.github.io/2025-02-14-verifiable-MSM/)
to larger digits. The article's 3.5–5x figures use other curves, populations and
security parameters; they do not predict our IC results. The radix choice and
its use with our signature equation are our proposed adaptation.

### Soundness conditions

Let \(\Delta_j=W_j-\sum_i d_{ij}P_i\). If reconstruction is identity but the
real T is not, some \(\Delta_j\ne O\). For a fixed statement and fixed W,
independent uniform t-bit verifier challenges catch that discrepancy except
with probability at most \(2^{-t}\): fixing the other challenges leaves at
most one accepting value of the remaining coefficient, since \(2^t<n\).

That is an interactive statistical argument. Making challenges deterministic
requires a complete Fiat–Shamir/random-oracle analysis, including the PRG and
adversarial grinding; it is not an unconditional t-bit-security claim. Test
t=128 and 160 rather than weakening challenge sizes to reproduce published
interactive benchmarks. Increasing t adds the same number of bits to c.
The outer Schnorr batch retains its separate acceptance assumptions.

Hash the final batch, parameter version, digit width, challenge width, point
count, curve, fixed base/scalar ordering, identity flags and every coordinate
before generating proof challenges. Here "statement" always means the final
ordered 100 records, not the original 105. Every replica derives the same
challenges; there is no independent-challenge amplification from replication.
Keep the two checks separate. Checking only the randomized relation would
accept correctly computed columns for invalid signatures. Merely returning
identity, a hash, an aggregate key or aggregate scalar proves nothing.

### Query cost and reuse

The original 105 checks can retain decoded P/R points and standard challenges.
However, removing five records changes the final transcript, all batch weights
and the weighted scalars. The column witness therefore needs a **post-filter
pass of m small-scalar MSMs**. Existing independent P tables may help, but the
current joint verifier does not materialize separately reusable sG/eP results,
and it builds no corresponding R table. Proof production is extra work, not
free reuse of a verdict. Measure query latency and instructions alongside the
replicated saving.

### SIMD128 implementation priority

The design favors existing Wasm SIMD128. The main
certificate check is an MSM, so retain the current four-lane radix-26 field
arithmetic, Jacobian mixed-add kernels, bucket-local chains and transposed
accumulators. Change only the proven scalar-width schedule and its parameters;
do not replace these kernels with generic big integers or a new proof-system
interpreter. Compare W5/W6/W7 because the reduced term count can change the best
bucket count. The new verifier also avoids the original 201 GLV splits and
endomorphism images.

Proof generation can test four column MSMs concurrently, one independent column
per SIMD lane. Each original base can be broadcast while its digit selects a
different column's bucket. This avoids cross-lane bucket collisions; zero
digits and identity lanes still need the existing exact masks. Compare against
running each column with the current within-MSM SIMD scheduler rather than
assuming the new packing wins. Normalize the final column points together,
amortizing inversions, and include normalization/encoding in query costs.

Four-wide proof-point curve checks and bounded-integer digit accumulation are
secondary opportunities. The Horner reconstruction has a genuine dependency
chain. The implementation uses the existing scalar public Jacobian mixed-add
kernel for this serial tail; both bulk computations retain SIMD. Do not multiply
the amount of arithmetic merely to fill SIMD lanes. The objective is lower
complete-call IC instructions, not the largest number of vector instructions.

## Small arithmetic witness and its zero-byte control

The current public GLV split rounds two 256-by-256-bit products. A checked
correction to a truncated high product can avoid most of their u32 limb
multiplications. The reviewer-derived fixed-factor bounds permit four bits per
weighted term, or **101 bytes for 201 terms**. The verifier reconstructs signed
residuals and enforces both 128-bit magnitude bounds; correctness follows from
the fixed lattice identities, not trust in supplied quotients. Production
checks must enforce upper limbs and signs explicitly: a debug assertion is
insufficient.

A particularly important control needs **no transported hint**: retaining one
more product diagonal gives only two possible rounded quotients per factor.
An interval-certified result with exact fallback, or testing four correction
pairs, may give nearly the same saving locally. In the arithmetic model this
reduces 128 quotient limb products to 30 per term on the fast path; it is not a
measured Wasm instruction count. The compact hint saves only ten additional
products per term before its own checking/decoding costs. Measure the zero-byte
control first. Neither approach replaces the MSM, so expect a narrower target
than the radix certificate.

The existing independent N100 profile records 269,568 self instructions for
200 calls to this scalar-split helper. That is a scale indicator, not a profile
of the current aggregate: it suggests the tiny witness is not a route to a
large fraction of the 57.22M batch cost. The
[frozen function ledger](experiments/2026-10-26-schnorr-independent-r13/qualification/profile-entry-calls.csv)
retains its exact scope.

## Other researched directions

| Direction | Assessment for this workload |
| --- | --- |
| Binary-column delegated MSM | At 201 bases, 256 proof points and their verification undo the short-scalar advantage. Larger digits address that engineering problem; the author's original large-N benchmarks do not. |
| ECIP/divisor witnesses | A real way to replace curve work with polynomial/field checks. Historical rational-function carriers suggest about 26 KiB for 201 terms, not a qualified proof-size or soundness result. A carrier's coefficient/degree bounds alone do not establish that it is a genuine logarithmic derivative of a principal divisor. Degree bounds, multiplicities, poles and noninteractive composition need specialist review; not the first small-hint experiment. |
| Fake-GLV/rational reconstruction | Can shorten independent scalar equations, but needs result points and decomposition witnesses. Current per-term Garaga machinery would add roughly 21 KiB for 201 terms in one candidate layout, and weighted result points need new computation after filtering. Useful as a separate query/singles experiment. |
| Ordinary Bulletproof/IPA/Halo proof | A small proof can leave the verifier with another large MSM. Inspect the full verifier before claiming savings. |
| General SNARK/GKR/STARK | Can provide an actual compact proof, but arithmetic traces and proving machinery are substantial additional work. No evidence yet that an IC query can produce our full N100 proof cheaply. |
| Fixed-base outsourced-MSM setup | Protocols relying on a verifier's private preprocessing or earlier fixed bases do not fit fresh unrelated signers and a self-contained query response. |
| Schnorr half-aggregation | Primarily saves signature bytes; it does not remove the ordinary R,s verification MSM. |

Relevant primary sources:

- [BIP340 batch verification](https://github.com/bitcoin/bips/blob/master/bip-0340.mediawiki#batch-verification).
- [Eagen, ECIP/divisor technique, 2022/596](https://eprint.iacr.org/2022/596).
- [Hall-Andersen and Aranha, 2026 divisor-technique clarification](https://blog.zksecurity.xyz/posts/divisor-notes/divisor-techniques.pdf).
- [Fast scalar multiplications in SN(T)ARK circuits, 2025/933](https://eprint.iacr.org/2025/933)
  and [author slides](https://yelhousni.github.io/latincrypt25.pdf).
- [Garaga source reviewed at e5479c40](https://github.com/keep-starknet-strange/garaga/blob/e5479c40d7e523cc276286489050e25f1fd73d38/src/src/ec/ec_ops.cairo):
  current msm_g1 routes through fake GLV; older documentation describing ECIP
  must not be mistaken for this source version.
- [Half-aggregation analysis, Chen and Zhao](https://yanbo-chen.github.io/pdfs/2022_agg.pdf).
- [2G2T outsourcing protocol](https://arxiv.org/abs/2602.23464): fixed-base secret
  preprocessing is part of its qualification boundary.

## Experiment order and acceptance

1. Prototype radix certificates at b=8/16/32 and t=128/160. Include proof-point
   validation, bounded short-scalar MSM, reconstruction and transcript work.
2. Compare within-MSM versus four-column SIMD proof generation. If scalar
   preparation remains significant, screen the zero-hint GLV control before
   adding the tiny transported correction witness.
3. Compare exact query105-to-update100 workflows against the unchanged R13
   baseline. Report query instructions/latency, proof bytes, complete update
   instructions, body/page costs and temporary memory. Use distinct signers,
   final-subset/order changes, repeated keys and real invalid records.
4. Adversarial checks must cover altered columns/digits, missing or duplicate
   columns, changed signatures/messages/order, identity columns, noncanonical
   encodings, mixed protocol parameters, wrong reconstruction with a correct
   randomized relation, and a claimed identity for a nonzero real MSM.

Do not promote any new proof based only on cost-model or honest-input tests.
Keep the ordinary verifier as an experiment control; no legacy wire reader or
compatibility layer is required. Current authorization, replay and application
state checks remain the update's responsibility, outside the signature proof.
