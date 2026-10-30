# Encoder SIMD candidate 1 screen, 30 October 2026

Candidate 1 passes correctness but regresses compression of all five packed
Reactor fixtures. It is rejected for integration on this screen. Heavy16 was not
run in this lane; this result establishes no complete-application improvement.

The frozen source is factory `dfd9718a41682d956a85fd181c24c7dd41ab6365` and real SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`, with no benchmark features. This is encoder source `972adb00`
plus the common SDK-injected `unused_features` lint allowance and the same three
benchmark commits used by the scalar control. The original encoder worktree
remains frozen. [Source receipt](source.json), [patch](candidate.patch) and
[source archive](source.tar.gz) were saved before gates.

Locked offline native workspace tests passed all four tests, including
bidirectional registry interoperability. The three host matrix tests passed.
The canonical featureless Wasm build used the pinned nightly-2026-10-15 compiler,
Wasm64 +simd128, opt3, thin LTO and one codegen unit, matching the baseline.
No additional compiler or algorithm fix was needed. The Cargo target was
explicitly released before the Node run. [Build receipt](build.json) and
[full build log](build.log) preserve the exact configuration.

The installed canonical module is 302,678 bytes,
314 bytes (+0.104%) larger than the 302,364-byte control.
Its SHA-256 is `e7f9f27aeb32232124f03e6f431497c43270e0b7855739f92e1c80d8d7607dbb`. The named raw-Wasm
`lz4_flex::block::compress::count_same_bytes` function contains two alignment-1
`v128.load` instructions, `i8x16.ne`, `i8x16.bitmask` and `i32.ctz`; see
[compiled SIMD receipt](compiled-simd.json) and [function text](simd-function-0.wat.txt).

The actual-Wasm correctness gate passed 8,128 cases, including 314 adversarial
inputs classified by the immutable upstream oracle. All 7,814 actual Wasm
compressed blocks independently decode upstream and are also byte-identical to
the scalar baseline's blocks. All 22 screen input/output hashes match exactly.
All measured rows retain 32 logical operations and check every cohort output.
Page instructions and the final footprint match in every row. Decoder control
body and whole-call counts are exactly unchanged. A separate direct-helper
`match-probe` image was not built in this lane; the parent retains that gate.

Compression results follow. Raw Counter 0 body and the complete validated
physical update are separate observations. Whole compression calls include
local post-clock decoding and checks of every output; no control/page
subtraction or extrapolation is applied.

| Input | Baseline body I | Candidate body I | Body change | Whole update change |
| --- | ---: | ---: | ---: | ---: |
| repeat-128 | 406,971 | 406,363 | -0.149% | -0.062% |
| random-128 | 500,731 | 500,955 | +0.045% | +0.020% |
| repeat-2048 | 763,099 | 674,171 | -11.654% | -2.825% |
| random-2048 | 1,556,059 | 1,556,283 | +0.014% | +0.004% |
| repeat-65536 | 12,496,635 | 9,487,259 | -24.081% | -3.886% |
| random-65536 | 19,747,259 | 19,747,483 | +0.001% | +0.000% |
| rrt-packed-1 | 6,100,571 | 6,392,795 | +4.790% | +2.355% |
| rrt-packed-8 | 11,331,803 | 11,913,019 | +5.129% | +2.451% |
| rrt-packed-32 | 26,219,259 | 27,651,579 | +5.463% | +2.520% |
| rrt-packed-128 | 85,797,659 | 90,720,347 | +5.738% | +2.551% |
| rrt-packed-500 | 315,548,891 | 333,254,683 | +5.611% | +2.461% |

The 22-row [CSV](comparison.csv) and [full comparison](comparison.json) retain
body, whole-call, page and cycle values, setup/warmup counts, exact hashes and
trace paths. Host elapsed time is not used as a performance claim. The packed
inputs are the unchanged real Reactor producer's framing with public synthetic
bodies, not captured application traffic. The corpus and oracle hashes are
recorded in the source receipt.

Original immutable paths remain:

- `/srv/shared/code/newstack/playground/lz4-simd-20261030/encoder-screen-artifact-001`
- `/srv/shared/code/newstack/playground/lz4-simd-20261030/encoder-screen-results-001`
- `/srv/shared/code/newstack/playground/lz4-simd-20261030/bench-evidence/rrt-corpus/manifest.json`

The [raw results archive](results.tar.gz) preserves traces, bytes, receipts,
corpus, oracle and logs; SHA-256 `538986e3fc4b9c36960ba558849bd071526f7bb7b5ac1a75cd752d5e7570d54b`.
[Verification](archive-verification.json) checked all 927 archived files.
It excludes only the session executable, whose frozen 6a9a75ad binary identity
is recorded. The full canonical debug/source bundle remains at its original
absolute path. The owned server exited successfully and removed only its own
temporary state; its shutdown receipt is archived. No shared server was stopped.

The next authorized candidate tests the original scalar first-eight-byte fast
return before vector extension, with call/inlining costs inspected separately.
The current screen is retained unchanged as rejected evidence.
