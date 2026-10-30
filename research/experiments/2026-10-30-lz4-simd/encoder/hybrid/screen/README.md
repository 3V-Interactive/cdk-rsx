# Hybrid encoder SIMD candidate 2 screen, 30 October 2026

Candidate 2 improves compression body instructions for every packed Reactor
fixture by 3.239–3.956%, with exact output bytes, unchanged page instructions and
an unchanged final footprint. It retains the long-repeat improvement and leaves
random-input compression and every decoder control exactly unchanged. This is
a promising microbenchmark candidate. Complete Heavy16 and the separate direct
helper probe remain parent-owned gates before application selection.

The source change is `de0a68403c2ebcc2774d9f83f80d0eb8fedc05b8`: the safe encoder count
wrapper is forced inline and first compares one original native word, eight
bytes on Wasm64. A scalar mismatch returns immediately; a full word advances
both bounded slices before the unchanged SIMD helper. The final END_OFFSET=6
and exact cursor update remain. Only `compress.rs` changes from candidate 1.
The helper's safe prefix API, hash/search policy and output contract stay fixed.
See [source receipt](../source.json), [candidate patch](../candidate.patch) and
[combined patch](../combined.patch).

The benchmark union is factory `52301b18b165b6132acbe77062db748667908aa1` with real SDK
`d0e53afc7b7fdc4b7cf4e2ccbe1e55a386133c4b`, the common lint integration fix and the same three benchmark
commits as baseline. It has no benchmark features. [Frozen union receipt](../bench-source.json)
and [union source archive](../bench-source.tar.gz) preceded compilation.
Source peer review passed without blockers. Four isolated pinned native tests
passed, including the exact extracted production count function and its existing
upstream test. Locked native workspace tests then passed all four tests,
including bidirectional registry interoperability. Those native scopes remain
separate from actual Wasm.

The canonical artifact uses the same pinned compiler, Wasm64 +simd128, opt3,
thin LTO and one codegen unit as control. It is 302,782
bytes, 418 bytes (+0.138%) above the 302,364-byte baseline.
Its SHA-256 is `09ddbe6766522d6278a09772cb9e4bfda71678431f4399804356faa35ce75912`. The Cargo lease was released
immediately after the build and before Node; no source/compiler fix was needed.
[Build receipt](build.json) and [full log](build.log) preserve exact flags.

Actual raw-Wasm inspection confirms that candidate 1's six-parameter safe count
wrapper has disappeared. In both compressor specializations, bounded scalar
loads and comparison precede the xor/ctz mismatch branch, which skips the sole
four-parameter helper call. That helper still contains two alignment-1
`v128.load` instructions, `i8x16.ne`, `i8x16.bitmask` and `i32.ctz`.
[Compiled proof](compiled-simd.json) and the [first](compress-function-0.wat.txt)
and [second](compress-function-1.wat.txt) function texts keep the branch evidence.
This proves the intended code shape, independently of the runtime measurements.

Actual installed-Wasm correctness passes all 8,128 cases and checks every
original byte and destination canary. The upstream oracle independently decodes
all 7,814 Wasm-produced compressed blocks; all of those blocks also exactly match
baseline bytes. The 314 adversarial cases retain the same 313 rejections and one
accepted exact prefix. The 22-row input/output hashes match, all rows perform
32 checked logical operations, all page instructions match, and final footprints
are equal. A separate direct-helper `match-probe` image was not built here.

| Input | Baseline body I | Candidate body I | Body change | Whole update change |
| --- | ---: | ---: | ---: | ---: |
| repeat-128 | 406,971 | 405,691 | -0.315% | -0.130% |
| random-128 | 500,731 | 500,731 | +0.000% | +0.000% |
| repeat-2048 | 763,099 | 673,499 | -11.742% | -2.846% |
| random-2048 | 1,556,059 | 1,556,059 | +0.000% | +0.000% |
| repeat-65536 | 12,496,635 | 9,486,587 | -24.087% | -3.887% |
| random-65536 | 19,747,259 | 19,747,259 | +0.000% | +0.000% |
| rrt-packed-1 | 6,100,571 | 5,903,003 | -3.239% | -1.592% |
| rrt-packed-8 | 11,331,803 | 10,934,171 | -3.509% | -1.677% |
| rrt-packed-32 | 26,219,259 | 25,229,659 | -3.774% | -1.741% |
| rrt-packed-128 | 85,797,659 | 82,403,835 | -3.956% | -1.759% |
| rrt-packed-500 | 315,548,891 | 303,406,459 | -3.848% | -1.687% |

The full [comparison CSV](comparison.csv) and [JSON](comparison.json) retain all
22 rows, raw body/whole/page/cycle values, setup/warmup counters, output hashes,
trace paths and candidate-1 comparisons. Whole compression updates include
post-clock local decoding and output checks. No control/page subtraction,
extrapolation or host elapsed-time performance claim is applied. Packed fixtures
reuse the exact baseline real Reactor producer framing with public synthetic
bodies; they do not claim captured application traffic.

The first host launch hit the existing Unix-socket path-length guard before
server spawn or installation. [Failure evidence](launch-failure.json) is kept.
The same artifact and corpus were rerun into fresh results002 using the helper's
existing `CDK_RSX_BENCH_TMPDIR` setting with a short private /dev/shm root.
No source or IC settings changed. The owned successful server exited with code0
and removed its own temporary state. No shared server was used or stopped.

Original immutable paths remain:

- `/srv/shared/code/newstack/playground/lz4-simd-20261030/encoder-hybrid-screen-artifact-001`
- `/srv/shared/code/newstack/playground/lz4-simd-20261030/encoder-hybrid-screen-results-002`
- `/srv/shared/code/newstack/playground/lz4-simd-20261030/encoder-hybrid-screen-results-001` (host launch failure)

The [raw archive](results.tar.gz), SHA-256 `f52d93e8d16279acf333a3972f042afefe545d9385dfb1d6473fc3009e722651`,
preserves both launches, traces, corpus, oracle, receipts and logs.
[Archive verification](archive-verification.json) checks all 933 files.
Only the frozen 6a9a75ad session executables are excluded. Full canonical debug
and source artifacts remain at their original absolute path; no receipt was
moved and reinterpreted as a new build. Candidate 1's rejected screen remains
separately preserved under [its report](../../screen/README.md).
