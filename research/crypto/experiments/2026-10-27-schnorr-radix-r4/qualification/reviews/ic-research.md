# R4 IC cost and optimization review

Reviewed 27 October 2026. Read-only source/artifact investigation; no builds,
runtime changes, source edits, new benchmarks or new performance qualification.
Base Newstack `bcac71eaf0a8e82dffa3b1db8c4c2882e9fa02a8`, SDK
`33f54b62b46a6693ff6e193a752e052eaa124884`. Root/crypto instructions, latest
R3 report, protocol assumptions, measurement contract and relevant kernels read.

## Evidence and cost-model boundary

Both retained profiles use PocketIC 16.1.0 SHA256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Selected prepared Wasm is
`3cae0da013c4d6638b16731ab1583a390a6709f02a18a7e98be93a8862918103`.
Its profile reconciles 41,122,086 complete instructions with zero adjustment,
unexplained instructions or observer delta. Previous checkpoint is 46,316,453.
Attribution is physical Wasm functions from names, with no DWARF; stack details
are partial. Complete block/dynamic/API/page ledgers are preserved.

| Selected physical self charge | Instructions | Full-call share |
| --- | ---: | ---: |
| F4 multiply: 14,372 calls × 1,438 | 20,666,936 | 50.26% |
| F4 square: 4,564 calls × 1,146 | 5,230,344 | 12.72% |
| Bounded MSM driver, including its inlined work and bulk charges | 3,979,718 | 9.68% |
| SHA2 compress256, 341 calls with varying block counts | 2,246,885 | 5.46% |
| Heap access/dirty charges | 1,200,000 | 2.92% |

Primary pricing evidence is the **frozen binary's own**
`selected-profile/session/computation-catalog.json`: underlying catalog ID
`593a25a7fca34ea95347c764ae7d87034c3ae7267796490c3daef528cfe9d8f8`,
serialized receipt/catalog hash `bc0db6fd…`. These are distinct identities.
The local IC checkout is `49a94778d9aff90139cadc4f9c14b98b2aae42a4` with
uncommitted changes, not the measured executable's source identity.

The catalog's complete `instruction_to_cost` body occurs **verbatim** in local
`/srv/shared/ic/rs/embedders/src/wasm_utils/instrumentation.rs:287`. Full-file
hashes differ: catalog `da5f8f06…`, local `a3cffc8f…`; no inference of entire
binary/source equality is made. Relevant matching operator prices:

| Wasm operation | Instructions |
| --- | ---: |
| Scalar i32/i64 add, multiply, rotate | 1 |
| i32x4 add, v128 bit operations | 1 |
| i32x4 shifts / multiply | 2 |
| Signed/unsigned 32-to-64 SIMD extmul, low or high | 1 |
| i64x2 multiply | 4 |
| i8x16 shuffle | 3 |
| Scalar or vector load/store in Wasm64 | 2 |
| memory.copy/fill | 100 static, plus actual byte length |

The catalog and local `rs/memory_tracker/src/deterministic.rs:341,366` agree:
first access and first dirty each debit 16 × 5,000 = 80,000 per aligned 64 KiB
region per physical execution. Tracker SHA256 `e9377f7f…`, subnet config
`e168eb92…`, linker `503c1924…`, and replacements `bcd14591…` still match the
frozen measurement note. Ordinary queries use access-only tracking; a fresh
update write incurs both. Prior-call warming cannot eliminate these charges.

## Three priorities

1. **Optimize bounded constant reduction products in the SIMD field kernel.**
   The exact prepared multiply and square bodies each still contain 22
   `i64x2.mul` instructions: 11 pairs for reduction constants `rr0` or
   `rr0 >> 4`. They also contain 150 / 110 widening products respectively.
   For a `Wide` value mathematically below 2^32 in every lane, narrow once and
   use two cheap 32-to-64 extmuls for a non-power-of-two constant. A shuffle plus
   two extmuls costs 5 versus 8 for two wide multiplies, before operand/local
   changes. All nine masked `u0..u8` values are explicitly below 2^26; `d32`
   and final `c` require their existing interval proofs to justify narrowing.
   If all 11 sites retained a three-unit saving, the baseline call counts give
   624,888 fewer operator units (1.52% of full update), an estimate rather than
   a measured result. Start with proved sites and inspect emitted bodies: extra
   conversions, locals or stores can erase this gain. Preserve exact reduction,
   magnitude-eight input bounds and checked native arithmetic. Further field
   algebra work has the largest target: a real 10% reduction in F4 self work
   would be 2.59M at these fixed counts, before surrounding effects.

2. **Remove the whole-XYZZ return copy from the chain loop; then measure layout.**
   MSM f1871 bulk site body offset 46966 / ordinal 17261 executes 951 times ×
   656B = 623,856 dynamic instructions. Exact Wasm disassembly shows a 656B
   `memory.copy` immediately after this point-update result; the profile has
   exactly 951 `add_affine_masked_indexed` calls. An in-place public method or
   caller-supplied output placement should remove that copy while retaining
   the arithmetic, active-lane masks, identity/opposite-point handling and
   refill rules. Dynamic plus 100-per-copy static headroom is 718,956 (1.75%),
   before surrounding instructions. Another driver site performs 787 × 164B
   copies (129,068); avoid assuming both disappear with one change.
   The update page ledger is eight access regions and seven dirty regions.
   Only eliminating an entire writable region can save its full 160,000;
   relocating the first fault cannot. Current explicit backing is 80,797B and
   excludes frames, decoded buffers and allocator overhead. Use the complete
   trace to establish any region saving. All page fees together cap this
   baseline opportunity at 1.20M, not an arithmetic-scale gain.

3. **Use the existing independent-message SIMD SHA path for BIP340 challenges.**
   `batch/src/lib.rs::challenge_hash32` currently invokes scalar RustCrypto
   compression once per record, from the already fixed BIP340 midstate. The
   exact job is two blocks per record: `R || P`, then the 32B message, padding
   and 1280-bit total length. Group four records with distinct chaining states
   through existing `hash/src/sha256_simd4.rs::compress256_4_blocks`, preserving
   every original digest and scalar reduction. N100 has no four-lane tail;
   query105 must retain its genuine tail and all independent verdicts. Arbitrary
   public message lengths can retain their established scalar handling.
   The whole scalar compression target is 2.247M, not all exclusively challenge
   work; no 4× speedup is promised. Prior standalone SHA evidence reports
   1,924,869 → 1,036,740 full instructions for N100 128B messages, but this
   two-block/midstate integration requires its own matched measurement. Do not
   SIMD-combine sequential blocks of one transcript as independent messages,
   replace SHA, alter domain tags, share per-record challenges or cache keys.

All three retain the exact 1,924B proof (well below 10 KiB), b16/t128,
original signatures, independent query105 filtering/rejection of five false
equations, and a fresh update100 without prior queries. They require no
protocol relaxation or extra hints. Keep complete-call costs inclusive of
ingress, validation, preparation, replies, cleanup and actual pages. Fixed
parameters and multiple seeds must expose regressions rather than selecting
per-batch winners.

## Retained files and bounded validation requests

- Inputs: `/dev/shm/newstack-schnorr-radix-r3-20261027/selected-profile` and
  `previous-checkpoint-profile`; `summary.json`, `functions.json`, `profile.json`
  and exact session/catalog/artifact receipts.
- `baseline-wasm-audit.json` beside this note records read-only disassembly of
  the hash-checked selected prepared artifact: operator counts and surrounding
  bulk sites for physical f1871/f2196/f2197/f2303/f2365.
- Source references: F4 `simd4/field.rs`, `simd4/lanes.rs`; MSM `simd_msm.rs`;
  standard challenge `batch/src/lib.rs`; reusable `sha256_simd4.rs`; historical
  `crypto/research/benchmarks/2026-10-26-sha256-simd.md` and R3 report.

Independent candidate review should check changed arithmetic bounds, native
overflow behavior, finite/identity masks and compiled copy/product changes.
Root remains the only build/PocketIC owner. Matched fresh packets, existing
known-answer/differential/rejection gates and a fresh zero-query ingress check
provide the relevant behavioral evidence; no need to repeat unrelated giant
historical matrices for this read-only prioritization.

## Root-authorized SHA source candidate

After the read-only pass, root explicitly authorized a fourth source lane in
the review worktree, confined to batch `src/lib.rs` and new
`src/challenge_tests.rs`. Commit
`4f7952f7c3f67b6d640c4a6d487df5ae2ae79bff` adds private
`challenge_scalars4([Item; 4], &Sha256)` and
`store_prepared_item_with_challenge(..., e)` helpers. Complete batch shape
validation precedes grouping; each row's original point lifts and canonical s
check remain. The scalar store retains its existing check-before-hash order;
the supplied-challenge store checks s before writing either term. Ragged four
rows use the original scalar helper; one-to-three trailing rows use the
original store. The protocol owner separately binds full radix groups to this
API, without transferring ownership of protocol files.

The existing compression API owns and wipes packed state and schedule backing.
The new caller-owned 512B block array and 128B chaining-state array contain
only public verification data; no new wiping guarantee is claimed for them or
compiler temporaries. No ambient randomness, allocation or key/result cache is
introduced. Root must add the `cdk-rsx-crypto-hash` path dependency with default
`wasm-simd` enabled, then compile and qualify it. Scoped rustfmt and
`git diff --check` passed; seven native tests were authored but **not executed**
by this lane. Eight literal digest vectors were generated independently with
Python hashlib; test coverage also includes standard streaming differentials,
N100/N105, counts one through seven, ragged padding boundaries, malformed
indexed input/point/scalar cases and admission bounds. There is no measured
instruction claim for this source candidate.
