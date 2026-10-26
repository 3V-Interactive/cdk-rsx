# R10 bounded source and emitted-code review

No introduced correctness defect was found in the frozen R10 source changes.
This is targeted review, not a formal constant-time proof or security audit.
No source changes, Cargo builds or PocketIC servers were made by this reviewer.
Only matched complete-call measurements select a candidate.

Reviewed artifact: `r10-combined-candidate-20261026`, prepared Wasm SHA-256
`5dbc25852452c51f84f111c9ddd6261098853326ba6d6557c3ae476587747c47`.
Baseline: qualified `r9-selected-final2-20261026`, SHA-256
`f998b04946c7ba0a12804ae2f875fddc41f025197cb12b72880c0745553ef4cc`.
The candidate [origin map](../../../bench/artifacts/r10-combined-candidate-20261026/crypto-bench.origin.json)
has SHA-256 `f322892adfe5479f60d8bf875f258f1a4b4ce4ffb3d2a564caf7e530ad3fd3a6`.
All listed candidate bodies were checked byte-for-byte between raw and prepared
Wasm against that map. Build/native evidence is
`crypto/tmp/r10-20261026/combined-build.json`; native execution is separate
from emitted-code inspection and actual IC measurements.

The other owners' source changes were reviewed independently. Secp square
(`9edaf2df`) keeps its fixed `rhs=self` wrapper and all 19 exact convolution
coefficients; nine doubled u32 operands are bounded by `0x7ffffffe`.
Multiplication and its established carry schedule remain unchanged. The source
polynomial proof was replayed for both modes. X forward carries (`d64a9540`)
preserve field values modulo p and the closed output R/input 2R envelope,
R_i=radix_i-1+65536. Split-15 a24 (`cf33c24e`) reconstructs exact radix25/26
quotients and remainders; its largest partial sum is 4,053,916,956 <2^32.
The actual-source probes were replayed without file writes: parsed report data
equal the frozen `r10-final-proof.json` and `r10-a24-proof.json`, including 8,195
a24 bigint cases. No proof assumption or advertised input bound was loosened.

Changed X representations remain compatible with shared Fe operations.
Serial32 `fields()` imports limbs directly, but `is_zero()` uses canonical
`as_bytes()` reduction. Prefix products, inversion and final multiplication
accept the same R envelope. Other serial backends normalize during conversion.
Thus extra normalization in the new carry order does not change zero detection,
RFC aliases, twist/low-order handling or per-record output rejection.

LLVM objdump of optimized raw Wasm gives these static original-operator weights
under pinned IC 16.1 pricing. Add the unchanged function-entry minimum of 1:

| Four-lane field body | Baseline | Candidate | Candidate function |
| --- | ---: | ---: | ---: |
| Secp multiply | 1,437 | 1,437 | 2090 |
| Secp square | 1,212 | 1,145 | 2092 |
| X multiply | 1,077 | 1,061 | 1409 |
| X square | 794 | 778 | 1408 |

All four remain straight-line, without calls, branches, bulk copies or linear
stack frames. Secp square retains 55 unsigned widening products per half, zero
signed products, 22 full i64x2 multiplies and adds nine i32x4 shifts. Secp multiply
retains 50 unsigned plus 25 signed widening products per half. X multiplication
and square retain 75 and 55 unsigned widening products per half respectively.
A24 is inlined: the ladder has zero full i64x2 multiplies, versus 66 static sites
in the baseline. These are opcode facts, not complete-call savings.

The packed-mask change (`a71a755d`, authored by this reviewer) emits a public
indexed vector load followed by i32x4 left and signed-right shifts in its
251-step loop. Its three conditional backedges depend on public decode/bit/tail
loop counters; no `if` or `br_table` occurs. The ladder frame changes from
2,256 to 2,368 bytes. After the two existing 160-byte result copies, 148 explicit
zero-vector stores clear 140 field-state vectors and all eight transition
vectors; the latter stores cover frame offsets 0 through 112. This establishes
the guarded buffer stores, not erasure of every JIT register or compiler spill.

Schnorr chains (`611e2497`) insert each collision once. Descriptors are at most
4,003, distinct from the u16 sentinel; reachable links belong to the current
window. Monotone bucket selection keeps four live destinations distinct, each
chain is fully consumed, and finished lanes become identity before refill.
Inactive affine indices are ignored. The first-update unit-Z leaf still checks
Z and falls back to generic addition. Full weights, transcript, hints, format
validation and the complete single-verifier failure path are unchanged.

The emitted MSM wrapper frame grows from 2,704 to 7,120 bytes; this is one frame,
not a cumulative stack bound. Its 20 static copy sites comprise eighteen
496-byte Point4 copies and two 124-byte copies, versus 14 baseline sites.
Two compiled density branches each initialize 4,004-byte links and 256-byte
heads. `add_affine_masked_indexed` (2110, 32-byte frame), `add_affine_refs`
(2099, 2,416-byte frame), gather/select/scatter remain outlined. Each chain
step calls 2110 then copies 496 bytes (`0x1eac13` or `0x1ebc55`); refill and
finish selection also retain copies. These specific sites were sent to the
owner for the separately authorized attribute-only follow-up. This review
qualifies only the pinned artifact above, not that unbuilt follow-up.

Candidate body SHA-256 pins: secp multiply `7e9650dced2a0a4135b778f5c1a6c2f53f8bd214ff0f16758aee0fa8bcc94910`;
secp square `4c04b6cfe43dce08de16fa257c069c4e8dac4d09762ff721b4d12c3c2b56d40b`;
X multiply `d36c46f60a4f4846e71bb457b1d0efd858d50ee28d9971fbf44cf7a351b4c2b6`;
X square `5649e29cc46d964ca1726d58591ae6621cac1134e1048a15b343ae1eebe8afc7`;
ladder `e5bd7a25a7b2e2d4966b192e8dffd05dcc60e2266ff708a33f71de45662539e4`;
MSM wrapper `4d14535e05d5d778bd1bbb154c1ac32086002fe1f2716d86feb08993b092fe1b`.

Pricing uses PocketIC 16.1.0 binary `6a9a75ad...` and matching complete
`instruction_to_cost` source SHA-256 `da5f8f0637fe34d611755b5d89d6497458846aa15f8f9f148fa28318592c02da`.
Wasm64 loads/stores cost 2; widening extmul 1; full i64x2 multiply 4;
i32x4 multiply and shifts 2; copy/fill 100 plus actual byte length.
Page populations and dynamic copy counts require the complete captured calls.

The bounded five-attribute follow-up was also inspected:
`r10-inline-candidate-20261026`, prepared SHA-256
`7456922377c8903d25dc81838dfc1292ff19aa85d1d4f147a9a0aa1ca2be0cb0`.
Secp multiply/square, X multiply/square and the ladder have exactly the same
body hashes as above, including local declarations. Their weights, mask loop,
2,368-byte ladder frame and all 148 post-output erasure stores therefore remain
unchanged. Each inspected raw body again equals its prepared origin-map body.

The MSM now emits two `weighted_msm_bucket_chains` monomorphizations, functions
1746/1749, rather than combining both density paths in the previous wrapper.
Each has six static 496-byte copies and one 124-byte copy, compared with nine
and one per density path before. Each initializes links/heads once at the same
4,004/256-byte lengths. The frame grows to 8,624 bytes from 7,120; fewer copy
sites do not imply a smaller frame or fewer admitted pages. Masked addition,
gather/select/scatter symbols are no longer separately outlined, while the
affine-reference helper remains outlined. Body hashes are
`60abd3bd4fc7723084dc3c94899ebffe2602caf632d809e556dd0c65912be074`
and `5bb80f1a8815202fddbc1cd681cb69d0861d0b472ada3af388203a8a5e2cdf3e`.
Dynamic invocation counts and complete calls still decide selection; no further
algorithm experiment was performed in this review.
