# Actual decoder screens

A, B and C passed their actual installed-Wasm correctness and screen gates, but
all three regress on the production-packed Reactor corpus. They remain frozen
and rejected in their current forms. The final, separately authorized D
threshold experiment restores short-copy lowering but supplies no meaningful
packed-input gain, so it is also rejected for this round.

[`preparation.json`](preparation.json) records the isolated screen worktrees,
candidate heads, three shared benchmark commits, real SDK checkouts and allowed
cache links. Each canonical artifact is featureless and uses the SDK's pinned
Wasm64 SIMD128 typed-root runtime. The original candidate worktrees were left
unchanged. The exact shared corpus and independent registry oracle come from
`playground/lz4-simd-20261030/bench-evidence`.

| Screen | Head | Wasm bytes | Difference from baseline |
| --- | --- | ---: | ---: |
| Baseline | `314fea66` | 302,364 | 0 |
| A | `aeef123b` | 302,261 | -103 |
| B | `fa702c7f` | 303,916 | +1,552 |
| C | `7da49102` | 304,261 | +1,897 |
| D | `92ff0956` | 305,866 | +3,502 |

All candidates passed four pinned native wrapper integration tests before
their canonical builds. Every actual Wasm run then passed 8,128 correctness
cases, including 314 malformed/adversarial/short-output cases; the independent
upstream decoder verified all 7,814 Wasm-produced valid blocks. Each featureless
image completed all 22 screen rows with exactly 32 codec operations per update
and checked every output in the cohort. Direct-helper probe features were not
enabled on these performance images.

The five production-packed rows in each direction use 1/8/32/128/500 source
frames. These percentages sum only that exact measured screen population;
they are not a Heavy16 forecast.

| Candidate | Packed compression body | Packed compression whole update | Packed decoder body | Packed decoder whole update |
| --- | ---: | ---: | ---: | ---: |
| A | +11.6844% | +12.2458% | +34.1120% | +14.8739% |
| B | +11.6844% | +11.8898% | +32.3957% | +14.1256% |
| C | +11.6844% | +11.8633% | +32.2679% | +14.0698% |
| D | -0.000072% | +0.002072% | +0.010144% | +0.004423% |

Body Counter 0 and whole physical-update instructions have different scopes.
The compression whole update also includes decoding its output for verification
after the ending body counter. Shared `fastcpy` changes compression itself, so
the compression body regression is real; the additional whole-update change
also includes decoder effects. No loop, setup, page or control subtraction is
used. Raw latency remains available, but candidate Node execution overlapped
later builds, so these screens establish no isolated latency improvement.

[`comparison.json`](comparison.json) and [`comparison.csv`](comparison.csv)
preserve every row and the raw result/artifact paths. Checks confirm identical
plans, input/output hashes, returned lengths, logical work, output validation,
page charges and all staged/after/cleared footprints. Every measured update has
complete memory details and no discarded instructions. Candidate-minus-baseline
cycles equal twice the corresponding instruction difference with zero residual
for every row. The owned shutdown receipts report exit code zero and removed
temporary directories for all three sessions. The continuous Cargo lease was
released after C's build and before C's Node run.

The initial A host attempt stopped before creating an output directory or
server because the inherited sparse patterns omitted the tracked host helper
`crypto/bench/profile.mjs`. Its
[failure receipt](a-import-failure.json) and
[log](a-run-initial-import-failure.log.txt) are preserved. Adding that exact
tracked file to each screen's sparse checkout fixed the imports without
changing source bytes or the compiled algorithm.

The source reviewer independently audited A and suggested that variable exact
short copies may lose the compiler's existing constant-size SIMD lowering.
That is a hypothesis for D, not a per-function attribution claim from these
unprofiled screens. See the
[independent A comparison](../../review/decoder-a-micro-comparison.json).

D preserves the upstream fixed short copies, gates all explicit helpers at
64 bytes and forces helper/wrapper inlining. Its exact frozen source is recorded
in [`d-source.json`](d-source.json). It passes four native wrapper integration
tests and the same actual 8,128-case/22-row gate. Its
[paired comparison](d-comparison.json) and [CSV](d-comparison.csv) verify the same
source/input/output/page/footprint parity and zero cycle residual. Its owned
server also exits zero and removes its temporary directory.

The actual [WAT proof](d-wat-proof.json) and
[selected fragments](d-wat-fragments.txt) confirm restored short fastcpy guards
at 4/8/17/33 bytes, the constant18-byte copy as a vector plus a 16-bit tail, and
zero outlined Sink calls. A had six such calls. Long vector loops and a periodic
swizzle remain in the decoder. These static observations explain the intended
isolation; no per-function dynamic attribution is inferred. D helps synthetic
repeat inputs but its packed decoder body is 0.0101% higher, with an image
3,502 bytes larger. Retain the upstream decoder for this round.
