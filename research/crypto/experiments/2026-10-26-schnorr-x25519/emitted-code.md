# R9 source and emitted-code review

Targeted review found no introduced defect in the frozen scheduling, field or
clamped-ladder changes. This is bounded source/compiled-code evidence, not a
formal constant-time proof, independent security audit or performance result.
No Cargo builds, servers, runtime changes or new variants were made in this lane.
The user PDF and original proof/source receipts were left untouched.

The candidate is [r9-combined-candidate-20261026](../../../bench/artifacts/r9-combined-candidate-20261026/crypto-bench.manifest.json):
prepared Wasm `45bdc7a0471b484306ca415c57bb40ecc5171a911e411769ddf4bc113e1e8dd9`,
raw Wasm `072bbceafefa18f347124dc973ea00ccf69943914c0df24539d6cfb63dc8c8ba`.
The [origin map](../../../bench/artifacts/r9-combined-candidate-20261026/crypto-bench.origin.json)
has SHA-256 `62b39fe476268d7498c2ee3e13bd508f7463299ef27e51fe7d54712b99791937`;
the source archive has SHA-256
`f685a48ad8479f39bc2dc1f7e5691108833aaf3d098b04ad59513859c0f77ce6`.
Source freshness is true, with 10,394 archived files. SDK remains
`33f54b62b46a6693ff6e193a752e052eaa124884`.
Static comparisons use the qualified R8 selected artifact, prepared SHA-256
`cdfc3d38fb5e59322b0fb3ef5b1db28c385bc2ea510adcdf68303c40f1641fbf`.

Source review covered `24db3014` + `cfd6ac6e`, `a6a59d2e`, `9c5f2916`,
`5f872fbf`, `e1b9c2a7` and `f617aa17`:

- Borrowed affine indices preserve the active prefix; inactive indices are
  never dereferenced. Affine scratch stays opaque and validated. The bitmap
  sets eligibility only on first assignment, clears it after any update, and
  still enters the checked Z=1 leaf. Later accidental Z=1/identity values may
  miss that specialization; correctness uses the unchanged generic formula.
  Public bucket/sign scheduling does not change transcripts, coefficients,
  term populations or complete single-verifier fallback.
- Secp paired limbs reconstruct all 19 original nonnegative convolution
  coefficients, retaining the interleaved carry order. Differences fit signed
  i32; at most five signed products sum below i64's limit. The source-pinned
  proof bounds signed magnitude by `0x4ffffffd80000005`, wide unsigned values
  by `0x9000011fc0000609`, and all output narrows below 2^32. Two's-complement
  subtraction therefore recovers the exact nonnegative unsigned coefficient.
  This private SIMD field remains public-verification arithmetic.
- X multiplication uses E/O cyclic products modulo t^5=19, t=2^51, with
  even coefficients A+2tB and odd coefficients C-A-B. Both intermediate
  subtractions are nonnegative. The final square pre-scales symmetry factors
  in u32 without changing its 55 products. The final source-pinned proof
  establishes exact raw coefficients, u32 operands and u64 intermediates,
  and the same closed input/output envelope: inputs <=2R and outputs <=R,
  R_i=radix_i-1+65536. Maximum new u32 sum is 3,830,185,908; maximum u64
  intermediate is 3,129,127,298,941,322,448. Reduction/subtraction/a24 are unchanged.
- The forced top bit starts at the original post-swap pair (u:1),(1:0),
  normalizes A and reuses B instead of multiplying by field one. After bits
  253..3, the original mask swap establishes bit2=0 state; three pure doubles
  finish the clamped suffix. The doubling half never reads the omitted
  companion updates. The argument uses field identities, including degenerate
  u inputs, and preserves RFC input acceptance and per-record zero rejection.
  Guarded q/t state, caller-owned byte buffers and explicit erasure remain.

The secp proof receipt is retained at
`playground/crypto-r9-20261026/secp-field/crypto/tmp/r9-field/receipt.json`;
its checked native oracle covers 9,673 groups, separately from actual Wasm.
The final X proof and native receipts are retained in
[tools/x25519-field](../../../../cdk-rsx/ver1/crates/crypto/vendor/curve25519-dalek/tools/x25519-field/README.md).
Artifact source hashes match those receipts: secp field `d993df75...`, lanes
`aa9f23b0...`; X field `aa860e3f...`, ladder `f85ea6a3...`.

LLVM objdump inspected the actual optimized raw function bodies; their bytes
and hashes equal the prepared bodies at the origin-map addresses. These are
static opcode counts across four logical lanes, including both low/high halves:

| Kernel | Unsigned extmul R8 -> R9 | Signed extmul R8 -> R9 | Full i64x2.mul R8 -> R9 |
| --- | ---: | ---: | ---: |
| Secp multiply | 200 -> 100 | 0 -> 50 | 22 -> 22 |
| Secp square | 110 -> 60 | 0 -> 30 | 22 -> 22 |
| X multiply | 200 -> 150 | 0 -> 0 | 2 -> 4 |
| X square | 110 -> 110 | 0 -> 0 | 2 -> 2 |

Thus the intended widening products survive compilation. X multiplication's
extra full-width products implement the 38-fold; source counts alone would miss
their cost. X square moves from 22 i64x2.shl sites to zero while i32x4.shl rises
from 5 to 14. Secp square adds signed differences/subtractions and shifts despite
fewer products. All four changed field kernels are straight-line, without calls,
conditional branches, bulk-memory operations or a linear-memory stack frame.
Their loads/stores use fixed offsets from their input/output pointers.

Including locals/constants, the straight-line secp multiply's original-operator
weight is 1,499 -> 1,437, while square is 1,212 -> 1,278; each also has the same
one-instruction function-entry minimum. This explains a possible workload
tradeoff: the existing 2M+5S double's field-body component rises by 206, whereas
the 8M+3S mixed add's falls by 298. Actual invocation counts, identity paths,
marshalling and page fees must come from matched calls; these figures do not
attribute a whole-call change or select the shared field implementation.

The ladder's three conditional backedges are driven by the public four-record
decode loop, 251 remaining scalar-bit iterations and three suffix doubles.
There are no `if` or `br_table` instructions. Scalar byte addresses derive from
the loop counter; scalar values feed vector bitselect masks. The frame remains
2,256 bytes. Two 160-byte output copies precede 140 explicit zero-vector stores,
clearing the 2,240-byte q/t state; previous-bit bytes are separately cleared.
This does not establish erasure of every native compiler/JIT register or spill,
nor re-audit unchanged inversion, transport or host code.

The public AFFINITY=true deferred flush changes from nine static 84-byte
`memory.copy` sites to none, and its frame drops from 1,360 to 1,056 bytes.
The bitmap/descriptor implementation also adds public branches and locals.
Static sites are not dynamic invocation counts or an endpoint saving.

Candidate body SHA-256 receipts, including local declarations:

| Function index | Function | Body SHA-256 |
| ---: | --- | --- |
| 2091 | Secp multiply | `7e9650dced2a0a4135b778f5c1a6c2f53f8bd214ff0f16758aee0fa8bcc94910` |
| 2093 | Secp square | `1e95dc06684186f045146e55a9086a66e53eb67480c6826add2714f947cbae05` |
| 1409 | X multiply | `ab8a14cc833719dd04faf4f523b488c31583da51e55e4be3e59c725f1a4fbec0` |
| 1408 | X square | `baf9e32f516c12d6ae48d57db1ba8f2f012aeaa044833359dee713e54e28ebbc` |
| 1404 | X ladder | `431c1f5407a2048ac4f8f440520f4f1328d4e674abe34a8f00bcb8dd67dc8ca9` |
| 1745 | Deferred flush, AFFINITY=true | `c6abcd43e48f5431c1b170a7d6095cb1819b99599aa6660e60feb9712440b7ce` |

Pricing was checked against pinned PocketIC 16.1.0, binary SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Its embedded instruction model matches local IC `instrumentation.rs`, SHA-256
`da5f8f0637fe34d611755b5d89d6497458846aa15f8f9f148fa28318592c02da`.
Signed/unsigned widening extmul cost 1; full i64x2.mul costs 4; Wasm64 loads and
stores cost 2. Original memory.copy/fill charge 100 plus byte length. The
embedded catalog identity is `593a25a7...`; `bc0db6fd...` in the secp proof tool
is correctly the serialized `explain --compact` stdout digest, including its
final newline (694,423 bytes), rather than that embedded identity.

First access and first dirty each still charge 80,000 per aligned 64 KiB region
under the captured configuration. Locals, frame size and source products do not
establish the actual region population. Only matched successful whole-message
IC captures, with body/page costs retained separately, can select a winner.

Follow-up: the actual measurement baseline is the qualified R8 artifact
`372c7a198a8f623ba7712e439b5de2cdd05738b686d1d0e6de2516cd0a4c58fe`.
Its secp multiply/square and X multiply/square/ladder bodies are byte-identical
to the earlier `cdfc3d38...` static reference used above. Its deferred flush has
the same 923-opcode sequence, nine 84-byte copy sites and 1,360-byte frame;
the body differs only in relocated data constants (-32) and call indices (-1).
This confirms the kernel comparison's exact scope without equating entire
artifacts or their page placement.

The bounded square correction `561b9c101226750d1e68617c80886c6d704652e4`
preserves paired-limb multiplication and selects ordinary square coefficients
through a const generic, sharing the same carry schedule. Both source proof
modes preserve all 19 coefficients and the prior bounds. Its frozen field SHA
is `5321bc877862df353d0fbaeb4dc5cb6b15e08751ce774b1b40e67e241edd2b28`.
The initial combined-candidate facts above remain the tradeoff experiment.

The corrected [final2 artifact](../../../bench/artifacts/r9-selected-final2-20261026/crypto-bench.manifest.json)
has prepared SHA-256 `f998b04946c7ba0a12804ae2f875fddc41f025197cb12b72880c0745553ef4cc`,
raw SHA-256 `1802d7e2c43d3b4e2c391274ed9f9db20d6caecc57868ed75503c22fe61c5935`
and source-archive SHA-256
`424b2246e4948fd82c762d2901e693bfbb5e879384b2c7e5054a6319b1c246e0`.
Its completed source-freshness verification is true. Rechecked emitted bodies
match raw/prepared bytes and the origin map: multiply (function 2091) retains
body `7e9650dc...` and original-operator weight 1,437; square (2093) is
byte-identical to the actual baseline body
`466cdc00b71e4b37bece46a6c5d077d6c8874a28f850779338b2969fca7a1ba2`
and restores weight 1,212. Multiply has 50 unsigned +25 signed extmuls per half;
square has 55 unsigned and zero signed extmuls per half. Each retains the same
one-instruction entry minimum. Both bodies contain no branch, runtime selector,
call or bulk-memory operation. This verifies compile-time selection, separately
from root's final successful-call qualification.
