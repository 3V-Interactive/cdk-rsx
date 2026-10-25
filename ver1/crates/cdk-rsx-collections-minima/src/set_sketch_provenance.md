# SetSketch provenance and scope

The Rust implementation is an independent implementation of Otmar Ertl,
*SetSketch: Filling the Gap between MinHash and HyperLogLog*, arXiv
[2101.00314v3](https://arxiv.org/abs/2101.00314v3), 11 August 2021.
The implementation uses equation (6)'s independent exponential-hash state,
Appendix B's finite-range corrected cardinality estimator, and Section 3.2's
register-comparison likelihood. It deliberately does not yet implement ordered
exponential spacings, lower-bound tracking, or SetSketch2's correlated update.
Observe is O(m), estimates scan O(m), and merge is O(m). It does not claim the
paper's optimized recording cost.

The primary reference repository was reviewed at
[dynatrace-research/set-sketch-paper](https://github.com/dynatrace-research/set-sketch-paper),
commit `0341b8217388ba048dfcbcc0fa5799c19ad6c3bd`. Its implementation files carry
a Dynatrace research-only license notice restricting live-data processing,
distribution, sublicensing and commercial use. No reference implementation code
was copied, translated or vendored. The paper's mathematical definitions were
implemented independently; the Rust code retains this workspace's license.
The paper is distributed under arXiv's perpetual nonexclusive distribution
license; no paper text, figures or source are redistributed here.

Physical contract: one LE u16 per register, zero initialization, max merge,
bounded register count 16..=32768, base in thousandths 1.001..=2, rate 20,
configurable maximum rank, and one exclusive aligned 64 KiB block on first
observation. Retained fields are Collection, immutable seed and PhantomData.
Canonical FixedKey bytes first pass through the crate's pinned XXH64. Register
variates hash a LE key-hash/register pair, using a fixed domain seed, then map a
52-bit midpoint uniform through `-ln(1-u)/20`. This finite hash source and u16
censoring limit extreme-cardinality information. Nominal error is statistical,
not a worst-case or adversarial guarantee. Joint estimates reject any censored
upper endpoint. Contracts pin encoding, hash implementation, all compile-time
configuration, estimator source and Minima policy; merge also checks seeds.

Native verification includes a separate equation-(6) maximum calculation,
direct infinite-sum correction checks, constructed multinomial likelihoods,
seeded cardinality/similarity ensembles, exact merge/duplicates, empty and
saturated ranges, contract mismatch, foreign authority rejection, and NyxusData
compile admission. These checks do not qualify wasm64 lifecycle or IC cost.
