# Post-quantum signatures and proof crossover on the IC

13 December 2026. **For leanSPHINCS on wasm64, a prepared leanVM proof
first saved request bytes at 33 signatures, instructions at 93 and dirty
heap pages at 360** among the measured cohorts. The proof wins different
resources at different sizes. At 100 signatures it saved 51,487,368
instructions per verification and 367,951 request bytes, while dirtying
37 more heap regions. The prover took 15.673 seconds at the median with
two workers. For low reuse or low latency, prefer direct verification.

A proof has a substantial fixed cost. The first wasm64 guest preparation
alone consumed 23,045,799,226 instructions, 1,506,121 request bytes and
3,297 dirty regions. Preparation plus the first N100 proof cost
23,638,570,591 instructions over two updates. None of the matched cohorts
repaid preparation in a single verification. No break-even point over
multiple updates was measured.

Use the [reproduction guide](../../../benches/crypto/pq/README.md) and
[build and profile notes](../experiments/2026-12-13-pq-ic/README.md) for
source identities, exclusions and controls. All figures below are from
local PocketIC with normal instruction limits and deterministic time slicing.

## Matched proof and direct updates

Each direct request supplied every 36-byte public key, 36-byte message and
5,646-byte signature. Each proof request supplied the complete independently
expected set and the proof. Only the authenticated program was prepared
earlier. The [comparison tool](../../../benches/crypto/pq/compare.mjs)
required the identical raw prefix SHA-256, canonical sorted claim bytes,
exact count, all positive verdicts, a single committed attempt, complete
memory details and zero dirty stable pages. The comparison uses one
distinct key per claim. Input order and multiplicity require separate
binding in any application that needs them.

The table reports full wasm64 instructions, request bytes and dirty 64 KiB
heap regions. Each cell gives **paired direct / proof**. Each size used two
unprofiled direct samples and one unprofiled proof observation. We use the first
direct sample. Only wasm64 N32 varied on repetition, by two instructions.
Proof length varies with the transcript.

| Claims | Instructions | Request bytes | Dirty heap |
| ---: | ---: | ---: | ---: |
| 1 | 6,900,218 / 522,896,033 | 5,723 / 163,614 | 3 / 55 |
| 8 | 52,231,062 / 545,736,174 | 45,750 / 158,743 | 6 / 56 |
| 16 | 103,809,180 / 547,206,691 | 91,494 / 181,839 | 8 / 57 |
| 32 | 206,644,054 / 558,576,350 | 182,982 / 183,735 | 10 / 57 |
| 33 | 213,052,140 / 558,030,886 | 188,700 / 183,391 | 10 / 57 |
| 36 | 232,593,200 / 558,616,535 | 205,854 / 184,895 | 12 / 57 |
| 64 | 412,638,245 / 582,186,065 | 365,958 / 203,047 | 16 / 58 |
| 85 | 547,832,165 / 594,595,580 | 486,036 / 202,615 | 20 / 58 |
| 91 | 586,273,435 / 594,919,886 | 520,344 / 203,271 | 20 / 58 |
| 92 | 593,000,711 / 593,527,735 | 526,062 / 203,887 | 22 / 59 |
| 93 | 599,408,209 / 595,246,568 | 531,780 / 205,271 | 22 / 59 |
| 100 | 644,258,733 / 592,771,365 | 571,806 / 203,855 | 22 / 59 |
| 128 | 824,625,552 / 592,684,425 | 731,910 / 207,455 | 28 / 59 |
| 256 | 1,648,276,701 / 606,461,010 | 1,463,814 / 223,720 | 50 / 61 |
| 320 | 2,059,942,653 / 619,525,026 | 1,829,766 / 233,000 | 60 / 60 |
| 360 | 2,317,510,261 / 622,107,283 | 2,058,486 / 238,384 | 68 / 61 |

The last tie at 320 leaves a gap through 359. These are first observed
savings, specific to the corpus, code and layout. The proof for 500 verified
at 623,487,203 instructions and 251,384 request bytes. The 2,859,000 raw
direct bytes exceed 2 MiB before framing, so there is no matched 500 row.

The same 16 sizes on **wasm32** first saved bytes at 33, instructions at
91 and dirty pages at 320. At 85, direct used 543,581,403 instructions and
the proof used 555,285,916. At 91 the respective numbers were 581,722,743
and 555,664,897. At 100 they were 639,258,115 and 553,768,820, with
22 and 55 dirty regions. Preparation cost 20,555,159,470 instructions.

Key reuse preserved the instruction result at N100 on wasm64. With one
key and 100 distinct messages the counts were 644,259,281 / 593,592,784.
With ten keys rotating across the cohort they were 644,255,755 /
593,699,711. Proof request sizes were 204,463 and 204,527 bytes. Identical
repetitions have only one distinct claim and cannot substitute for either.

The [proof study](../experiments/2026-12-13-pq-leanvm/README.md) covers the
pinned guest, false final evaluation, recursion, full protocol checks, proving
cost and memory. N100 requires 571,800 original bytes at the prover and
196,632 proof bytes plus 7,217 expected bytes before Wire framing. A warm
two-worker proof took 15,672.612 ms median, 15,820.053 ms p95 over five
processes. The traced local update took 137.2 ms in the sweep. The paired
direct call took 84.7 ms median over three local runs. Do not combine those
independent measurements into a network latency percentile. Guest compilation,
preparation, uplink and finality have separate costs.

One end-to-end local trial started a new two-worker fixture process with
the guest already prepared on the IC. It took **19.126 s** from launching
the prover through recording successful Wire verification. That includes
18.882 s in the native tool, of which 15.607 s was proving. The rest of
the tool time includes direct signature checks, building and compressing
the guest, native verification and local I/O. The fresh statement and
proof matched the reference bytes. This trial excludes public networking,
finality and the earlier IC guest preparation.

## Direct signature comparison

**ML-DSA-44 was the least expensive direct verifier in this screen.** The
paired expansion and opt-in SIMD128 transforms saved 47.5% against its own
upstream control. Paired leanSPHINCS saved 39.8% and paired SLH-DSA saved
68.2% against their respective controls. The schemes differ in parameters,
trust assumptions and security analysis. A speed ranking cannot select
an application security policy.

The tuned build used the same 36-byte message width and empty
context for the standard schemes. Inputs were independently signed by
OpenSSL or the pinned leanVM generator. Each full update checked 100
distinct keys and messages. The body includes the verdict vector, key
decoding, any sorting, matrix expansion and verification. Page charges
are already reflected in whole instructions. All rows here have zero dirty
stable pages. Elapsed times include local tracing and are diagnostic only.

| Scheme and path | wasm64 body | Whole | Page charge | Dirty | wasm32 whole | wasm64 median ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| ML-DSA-44 upstream | 341,207,931 | 344,217,608 | 2,720,000 | 17 | 330,918,626 | 75.7 |
| ML-DSA-44 stream | 217,543,697 | 220,553,309 | 2,560,000 | 16 | 212,809,523 | 58.2 |
| ML-DSA-44 prepared | 220,675,180 | 223,684,792 | 2,560,000 | 16 | 215,929,995 | 56.1 |
| ML-DSA-44 paired SHAKE | 177,749,080 | 180,758,692 | 2,560,000 | 16 | 173,647,495 | 51.2 |
| leanSPHINCS reference | 1,066,377,816 | 1,070,737,493 | 3,520,000 | 22 | 1,052,158,975 | 151.4 |
| leanSPHINCS fixed | 888,208,216 | 892,567,893 | 3,520,000 | 22 | 880,507,175 | 110.7 |
| leanSPHINCS paired | 639,899,056 | 644,258,733 | 3,520,000 | 22 | 639,258,115 | 84.7 |
| SLH-DSA-SHAKE-128s upstream | 5,209,156,220 | 5,215,237,095 | 4,800,000 | 30 | 5,131,333,323 | 577.3 |
| SLH-DSA fixed | 2,392,192,657 | 2,398,273,532 | 4,800,000 | 30 | 2,384,136,491 | 256.3 |
| SLH-DSA paired FORS and WOTS+ | 1,649,998,992 | 1,656,079,867 | 4,800,000 | 30 | 1,646,145,879 | 158.1 |

Wire requests were 376,806, 571,806 and 792,406 bytes respectively.
Replies were 109–110 bytes, including one verdict per input. The tuned
screen used three observations per matrix cell on wasm64 and one on wasm32.
The distinct sweeps covered 1, 8, 16, 32, 64, 85, 100, 128 and 256 on both.
Only ML-DSA fit N500 directly. Paired wasm64 verification took 900,947,812
instructions at 500. SLH paired N256 required three slices of the same
update and 4,225,438,203 instructions.

The prepared ML-DSA path sorted by the entire encoded key. Paired SHAKE
took 73,649,213 instructions with one key and 89,784,272 with ten
interleaved keys. Streaming took 220,540,664 and 220,554,271. Ordinary
preparation without paired SHAKE lost to streaming on fresh keys. The
identical-input control took 73,635,039 with paired preparation and one
distinct claim. Each row still checked all 100 records.

The mixed and all-invalid cohorts changed a commitment or last path node.
The paired wasm64 late failures cost 180,758,956 for ML-DSA,
644,258,733 for leanSPHINCS and 1,656,079,867 for SLH. Early malformed
hints and first WOTS+C counters cost 119,010,010 and 142,719,084.
Preparation is still charged for early ML-DSA rejection. SLH has no
analogous short-circuit encoding here. A truncated record was rejected
before each scheme's valid calls. All expected decisions matched. One
repeated, invalid SLH reference update had an aborted attempt before
commit. Its committed count was 5,183,008,860 and the all-attempt round
total was 9,183,009,049. No retry occurred in the paired crossover rows.

## Implementation choices

- **A · Keccak and SHAKE.** Use the paired short-input and fixed-output
  APIs for independent public hashes on SIMD128. Keep Ethereum Keccak and
  ML-KEM on their established paths. The [hash study](../experiments/2026-12-13-pq-hash/README.md)
  covers padding, streaming, mismatched lengths and vectors.
- **B · ML-DSA-44.** Pair matrix expansion, use the public transform feature
  and prepare once per active key when checking cohorts. Retain the scalar,
  streaming and upstream controls. The [native study](../experiments/2026-12-13-pq-mldsa/README.md)
  covers signing distributions and cross-verification. Secret operations
  remain on the pinned backend.
- **C · Hash-based signatures.** Use independent FORS and chain pairs for
  verification. The [client study](../experiments/2026-12-13-pq-sphincs/README.md)
  covers cold and prepared signing. leanSPHINCS remains experimental with
  variable-time searches and a 340,000-distinct-message key limit shared
  across every copy. The [standard control](../../../cdk-rsx/crates/crypto/slhdsa/README.md)
  verifies pure SLH-DSA-SHAKE-128s and has no SDK signing API.
- **D · leanVM.** Keep proof aggregation experimental and isolated. The
  pinned guest here covers leanSPHINCS only. The upstream proof target of
  62-bit QROM soundness, allocator bounds and independent review remain open
  issues. Browser proving, a stateful leanXMSS signer and hybrid exchange
  remain outside these measurements.
