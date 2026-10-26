# X25519 explicit-output and narrow-carry review

Independent source/math review on 26 October 2026 of private commit
`2c3f3718d4e57244d319e190214a553c59378ede`, including arithmetic commit
`995cdf03a08e18a30e5dee09b25477fa1b175739`. No introduced correctness or
source-level secret-dependent control-flow defect was found in the reviewed
X-only kernels. This is a bounded implementation review, not a security audit
or formal constant-time proof.

The [frozen review](review.txt) explains the inductive bounds, RFC decoding,
ladder slot reuse, inversion, tails and source control flow. The
[probe receipt](probe-receipt.json) records conservative interval checks,
1,548 modular arithmetic comparisons, 2,051 subtraction cases, 23 limb-model
ladders, all 408 independent C-fixture answers and 76 noncanonical aliases.
[Source identities](source.json) pin all reviewed code, the oracle and the
existing artifact/results. No source snapshot, binary, build cache or large
generated output is duplicated here.

For radix `B_i = 2^26` at even limbs and `2^25` at odd limbs, the inclusive
envelope `R_i = B_i - 1 + 65536` is closed under decoding and every reduced
ladder operation. Additions produce at most `2R`; the exact frozen
multiplication/squaring expressions accept even the conservative `2R × 2R`
envelope without overflow and return below `R`. The largest checked wide sum
is `2248848820973077548 < 2^61`; the largest 32-bit scale is
`2552627162 < 2^32`. The separately checked full subtraction envelope
`0 <= limb < 3.5 B_i` has no underflow, every addition below `2^31`, carries
at most 19 and the top carry times 19 at most 361.

Run from the repository root; these commands use only Python and Git:

```sh
python3 crypto/research/experiments/x25519-u32-kernel-review/verify.py
python3 crypto/research/experiments/x25519-u32-kernel-review/probe.py
```

The [probe](probe.py) parses the pinned Rust product expressions and evaluates
one lane with exact integers or conservative intervals. Carry semantics and
ladder dataflow are independently modeled and reviewed. Its Python ladder and
big-integer oracle are variable-time test code and must never process real
secrets. This review ran no Cargo build, native Rust test, Wasm execution or
PocketIC server. Installed qualification and compiled-code inspection remain
separate evidence owned by the build/measurement agents. In particular, the
216-row installed result is referenced, not independently rerun here.
