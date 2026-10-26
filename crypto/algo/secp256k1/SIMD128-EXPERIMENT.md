This public-verification experiment packs four independent secp256k1 fields
across ten radix-26 limb vectors. Wasm uses only existing SIMD128 instructions:
`i32x4.add/sub/mul`, `i64x2.extmul_low/high_i32x4_u`, `i64x2.add/mul`, shifts,
bitwise operations, comparisons, lane extraction and shuffles. No IC, runtime,
SDK, PocketIC, proposal or secret-arithmetic change is involved. The native
implementation is a checked scalar-array model of those lane operations; it is
not an AVX implementation or evidence of Wasm cost.

The multiplication and reduction sequence is mechanically widened from the
already pinned RustCrypto k256 0.13.4 `field_10x26.rs` under its existing
Apache-2.0 OR MIT licenses. The original scalar file remains unchanged.
Each scalar 32-by-32 product becomes two unsigned widening SIMD products. The
interleaved carry schedule is retained: high convolution coefficients are
carried before the 15,632/1,024 reduction factors are applied. Multiplication
inputs retain the existing magnitude-at-most-eight bound, outputs magnitude
one, and every native u64 addition and reduction product checks for overflow.
Lazy point-formula bounds remain a caller obligation, as in the pinned scalar
backend. This experiment does not claim a new proof or an audit.

`PublicField1` is opaque single-lane scratch. `PublicField4::from_lanes` and
`to_lanes` pack/unpack limbs without canonical byte conversion, preserving lazy
magnitudes. External byte constructors require canonical integers below p.
No point constructor accepts arbitrary unchecked external coordinates.

The first primitive tests compare multiplication, squaring, addition, negation,
weak/full normalization and all lane-select masks against k256's native 5x52
field. They cover 1,024 deterministic full-range four-lane pairs, all input
magnitudes 1 through 8, zero/p-1/p/noncanonical boundaries, every single-bit
coordinate and exact cancellation. This is native validation only; full curve,
input-contract and actual fresh-call qualification are separate gates.

Primary references consulted for the design:

- [RustCrypto k256 0.13.4 source](https://github.com/RustCrypto/elliptic-curves/tree/k256/v0.13.4/k256/src/arithmetic/field): pinned local source and reduction schedule.
- [libsecp256k1 field representation tutorial](https://wuille.net/posts/secp256k1-tutorial/): 10x26 representation and magnitude discipline.
- [High-Throughput Elliptic Curve Cryptography, SAC 2020](https://orbilu.uni.lu/bitstream/10993/48810/1/SAC2020.pdf): independent fields arranged by limb across SIMD lanes. Its AVX2 radix-29 design targets a different prime and instruction set; no code or claimed speedup is transferred.
- [WebAssembly SIMD specification](https://github.com/WebAssembly/spec/blob/main/proposals/simd/SIMD.md) and [Rust unsigned widening multiply](https://doc.rust-lang.org/core/arch/wasm/fn.u64x2_extmul_low_u32x4.html): existing v128 lane semantics and widening products.

A field multiply has 100 four-lane limb products, implemented with 200 widening
SIMD products instead of 400 scalar products across four independent fields.
Each wide carry/accumulator spans two v128 values. Packing/gathers, masks,
normalization, unused lanes from sparse recoding and Wasm stack spills may erase
the arithmetic savings. Actual IC whole/body/page totals must decide whether
this backend wins; native throughput cannot establish that result.

The compiled IC computation catalog captured by the root BLAKE3 round3 run
charges each unsigned low/high widening multiply one instruction unit, each
`i64x2.add` one, `i32x4.mul` two and `i64x2.mul` four. Therefore limb times small
reduction factors also use widening products; powers of two in wide products
use shifts. Only the final wide accumulator times 977 needs genuine 64-bit
lane multiplication. Catalog SHA256:
`bc0db6fdf63d0a2e237f57f7505f845d83e23f203eaaffbcb498be3142b34229`;
matching IC source `rs/embedders/src/wasm_utils/instrumentation.rs` SHA256:
`da5f8f0637fe34d611755b5d89d6497458846aa15f8f9f148fa28318592c02da`.
These costs guide implementation; they are not a measurement of this kernel.

The complete ECDSA leaf now has two public schedules. `FixedQuartets` keeps
four records in each group. `DenseMixedAdds` doubles all current accumulators
in groups of four at every bit, then queues each public G0/G1/Q0/Q1 term across
all records. Each term visits a record once, so queued accumulator indices are
distinct; flushing before the next term preserves every record's original
addition sequence. Four independent outputs are retained. This is SIMD batching
of independent equations, not a probabilistic combined ECDSA batch relation.

Both schedules use the original packed fresh-Q5 factory and one field inverse
for its current cohort. Strict SEC1 parsing, canonical nonzero scalars, s*w=1
and explicit low-S checks run inside every invocation. The factory and scalar
admission remain scalar and are counted. Only public curve coordinates use the
new vector field. A private read-only limb view avoids serializing already
admitted 10x26 affine coordinates on release wasm64. The existing public G12
table is borrowed directly; no generator table is duplicated.

The exact saved N100 corpus has 2,042 G12 and 4,364 Q5 nonzero digits. Fixed
quartets dispatch 5,053 mixed additions at 31.69% lane occupancy. Dense queues
dispatch 1,784 at 89.77% occupancy, a 64.69% dispatch reduction. Both make 3,225
four-lane doubling calls, including identity fast paths. These are static
recoding/scheduling counts, not instructions or a speed claim; the reproducible
script and corpus hash are in `SIMD128-SCHEDULE-100.json`.

The SIMD row/digit workspace has 89,800 bytes for N100. The qualified release
wasm64 enclosing factory/equation/SIMD object is 263,056 bytes; actual Wire
reports this compiled `size_of`, with inputs, descriptors, outputs and temporary
point/field frames separately covered by whole-call page charges. Constructor,
preparation, allocation, all 100 equations and drop remain inside the fresh
Wire body timer. The typed Box constructor is explicitly not inlined.

Native integration validation passes the full 46-test secp suite, including
all 306 saved independent vectors, both SEC1 encodings, both low-S policies,
hint/length/range/error ordering, 800 independently computed complete equations,
zero/negative/identity lanes, all 100 valid/invalid/mixed verdicts, reused
workspace recovery, capacity errors and 1/8/32/100/128/500 tiled diagnostics.
Explicit x=n+2 fixtures exercise r+n acceptance with both z=0,r=s=2 and a
nonzero z,s=1,derived-Q equation. A mixed-lane false fixture
r=G.x+(p-n) catches erroneous modular reduction of an ineligible r+n.

An independent frozen primitive review at ffe6a334 checked the entire loose
30/26-bit input envelope and all 27 narrow points. Its conservative accumulator
maximum is below 2^64 and its 5,577 four-lane oracle groups passed. It covers the
field primitive, not this point integration or actual SIMD execution. Review
receipts are pinned in `SIMD128-PROVENANCE.json`. Native review and actual Wasm
execution remain distinct evidence; the canonical IC qualification follows below.

Fresh Wire backends 20 (`packed-simd4-fixed-g12`) and 21
(`packed-simd4-dense-g12`) preserve the existing request/reply schema. One
capacity-100 typed Box is constructed and dropped inside the body interval;
500-record diagnostics use five tiles. Malformed admission triggers a fully
counted per-row fallback, including rows from earlier completed tiles. Wrong
hints build zero normalized tables, rather than claiming skipped point work as
100 complete verifications. Native adapter tests check all outputs for both
encodings/patterns, controls, 500 tiling, later bad hints and recovery.

Validation at handoff: 46 full native secp tests, two SIMD case-adapter tests,
four actual-Wire adapter tests and eight host packet/oracle tests pass. The
private target is 237 MiB with j4 and no incremental/debug symbols for the
larger adapter builds. No local Wasm build, server or runtime edit was made.

Actual IC qualification on 26 October 2026 uses the same artifact and exact
saved corpus for every candidate. All 100 unrelated SEC1 keys, compact
signatures and client inverse hints arrive in the measured update. Every
validation, fresh table, allocation and drop is included; no earlier key
preparation or key/result cache contributes. The SEC1-65 valid result is:

| Backend | Whole instructions | Raw body | Heap-page charges | Caller workspace |
| --- | ---: | ---: | ---: | ---: |
| Scalar G12 control (14) | 143,930,513 | 139,360,905 | 2,400,000 | 173,256 B |
| Fixed SIMD quartets (20) | 176,712,225 | 172,142,617 | 3,040,000 | 263,056 B |
| Dense SIMD additions (21) | **121,429,442** | **116,859,834** | 3,040,000 | 263,056 B |

Dense scheduling saves 22,501,071 whole-call instructions (**15.6333%**) despite
640,000 more page charges. Fixed quartets regress. No control or page fees are
subtracted. Dense also wins the compressed-key result (136,457,418 versus
158,958,489 whole) and every matched valid/changed-digest-invalid/mixed row.
All three samples per row are identical, every expected 100/0/50 verdict is
checked, and every primary call reports 100 fresh tables, one tile and no
reuse/fallback. See the [full matrix and costs](../../bench/results/ecdsa-simd-firstwave100-matrix-20261026/comparison.csv)
and [pinned qualification/closure receipts](../../bench/results/ecdsa-simd-firstwave100-matrix-20261026/qualification-summary.json).

The [actual 500-record matrix](../../bench/results/ecdsa-simd-firstwave500-matrix-20261026/results.json)
uses a separate archived 500-person corpus and five capacity-100 tiles. Dense
SEC1-65 costs 590,950,109 whole / 570,692,214 body / 3,680,000 page instructions;
the same-artifact scalar control costs 706,377,842 / 686,119,947 / 3,040,000.
This is measured directly. [Partial-group diagnostics](../../bench/results/ecdsa-simd-firstwave-tails-20261026/results.json)
pass counts 1/2/3/5/8/32/99/101/128 with both encodings and all three patterns.

[Actual malformed-input and recovery checks](../../bench/results/ecdsa-simd-firstwave-fallback-20261026/results.json)
cover SEC1 identity, zero r, nonzero wrong inverse, missing hint, inverse checking
before high-S rejection, valid high-S false, and healthy recovery. A late bad
hint at row 137 of 500 returns all 499 other successes and reports 599 complete
tables (100 from the earlier tile plus 499 fallback successes). Its SEC1-65
whole cost is 2,176,615,205: full fallback is explicitly timed and expensive.
A second malformed row 270 reports 598 complete tables and both exact errors.
These single-sample error/tail checks are coverage evidence, not cheap full-point
throughput. Across all checks, 235 actual updates pass; all five owned servers
exit cleanly and their temporary directories/executable copies are removed.

The [emitted-code preflight](../../bench/results/ecdsa-simd-firstwave-preflight-20261026/preflight.json)
confirms actual unsigned SIMD widening products: field multiply has 100 low and
100 high products; square has 55 and 55. LLVM also emits 22 `i64x2.mul` operations
in each kernel, including constant reductions; the earlier source-level intent
is not the emitted opcode count. The isolated constructor frame is 583,488 B,
entry 3,392 B and SIMD driver 3,600 B. Covered calls have no traps. Profiles are
disabled; no new source-attribution profile claim is made. Signing/secret paths,
SDK and IC runtime are unchanged.

The immutable artifact manifest is preserved in the
[verified archive](../../research/experiments/2026-10-26-schnorr-independent-r13/qualification/inactive-artifacts/r4-ec-simd-firstwave-r2-20261025.json).
Its SHA256 is `3ac08d9fa84ef09d24aa0c4935a523d5009bfe6865e1bfc8af8dc7b296bcd1c7`;
canonical Wasm SHA256 is
`5d408bc0280fe4bba1ae9b3b0052b31a42b46c1855369cd45a089a301a91dfa4`.
The verified source archive captures working changes over factory base
`9e0481d2930381d9888da50e76264aa315b3ad21`; SDK stays clean at
`33f54b62b46a6693ff6e193a752e052eaa124884`. Primary N100 corpus SHA256 is
`1c45787181aafb28e97643aef43160037bc791e8f124416e754ad11661d1f177`;
capacity/tail corpus SHA256 is
`58a576a3f306bfec415961981d52bd07c46b35eed74ed24ce8b5fe88f65c8ac4`.
Compiler, source, host, server and catalog identities remain in the linked
receipts; this measured public verifier is not a security-audit claim.
