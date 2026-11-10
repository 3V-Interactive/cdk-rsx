# ExaLogLog provenance and scope

Independent implementation of Otmar Ertl, *ExaLogLog: Space-Efficient and
Practical Approximate Distinct Counting up to the Exa-Scale*,
[arXiv:2402.13726v2](https://arxiv.org/abs/2402.13726v2), 27 February 2025,
accepted at EDBT 2025. This implements the paper's dense `(t=2,d=24)` variant,
with 32-bit aligned registers, Algorithm 2 updates, Algorithm 5 register union,
and Algorithm 3's likelihood coefficients / equation (15) maximum likelihood.
It has no sparse mode, precision reduction, martingale estimator or optional
finite-M bias correction. The root is found by bounded log-rate bisection rather
than the paper's faster recursive root-finder. These are explicit performance
and API scope limits, not substitute register distributions or estimators.

The primary [dynatrace-research/exaloglog-paper](https://github.com/dynatrace-research/exaloglog-paper)
reference was reviewed at `d55cc001d4ba521e06411cd7140475b82ee29949`. Its Java
implementation carries a Dynatrace research-only notice excluding production,
live-data processing, distribution, modification and commercial use. No code
was copied, translated or vendored. Rust code was independently written from
the published algorithms and equations and retains the workspace Apache-2.0
license. The paper's arXiv license is perpetual nonexclusive distribution; no
paper text, figures or source are redistributed.

Canonical FixedKey encodings use the crate's pinned XXH64. The low two hash bits
are the update refinement, the following P bits select the register and the
remaining high bits give the leading-zero count. Each register is a LE u32:
its high eight bits hold the largest observed update and its low 24 bits record
which preceding update values occurred. The initial zero sentinel carried by
Algorithm 2 is retained but has no likelihood contribution. The finite 64-bit
hash distribution, including its final probability mass, is used by inference.
All-saturated registers report positive infinity explicitly. Statistical
accuracy assumes uniform hashes; the maximum-likelihood estimate has finite-M
bias and is not a worst-case guarantee.

P is bounded to 4..=14, so logical payload ranges from 64 bytes to 65536 bytes.
Every allocated sketch owns a full aligned 64 KiB stable block. No payload-space
claim implies cheaper IC operations or fewer charged pages. The retained
descriptor contains only Collection, an immutable seed and PhantomData. Scalar
observations use a four-byte stable span; estimates scan 4 KiB nodes into 65
stack counters plus one u128 accumulator. Config/hash/key/physical and estimator
interpretation are pinned in CONTRACT; merge also validates saved seeds.

Native tests compare registers with independent exact event sets, compare
compressed likelihood coefficients with a direct probability-mass evaluation,
check the finite update distribution, exact overlapping merges and duplicate
insensitivity, run seeded cardinality ensembles, verify no mutation on expected
config/authority rejections, and exercise empty/saturated/corrupt boundaries and
NyxusData admission. These tests do not qualify wasm64 lifecycle or IC cost.
