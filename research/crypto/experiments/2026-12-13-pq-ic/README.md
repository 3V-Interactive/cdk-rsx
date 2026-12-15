# Post-quantum IC builds and profiles

13 December 2026. See the [complete update results](../../benchmarks/2026-12-13-post-quantum.md)
for the matched proof crossover. This note records the intermediate controls,
what changed between builds and where to reproduce each measurement. All
results are local. Production suitability, audited constant-time behavior
and FIPS validation are outside this experiment.

## Source and artifacts

Unified base `d120b1bb73b371f18d64f4fc6f6ead2dde46ef7a`, SDK tree
`bf328ab7e8c2c8fe3d76a529d7f674570a717f6f`. The two integrated rounds were

| Build | Unified commit | SDK Git tree |
| --- | --- | --- |
| First | `5cdc4e66cf5a62ee65dbd7fb9437383be57a40f8` | `ca85331f33211bcc6eba4f405fa9aebd2556a476` |
| Tuned | `d9b8ee90ee6a586431213c0e13760b66bac0b32c` | `4f1fe96270a7235084b97af10c87f68783a64608` |

The [hash](../2026-12-13-pq-hash/README.md), [ML-DSA](../2026-12-13-pq-mldsa/README.md)
and [leanSPHINCS](../2026-12-13-pq-sphincs/README.md) studies preserve the
original independent implementation identities. First-round additions
included paired matrix expansion `2861e516c868964f0cd459bbd160f443e5118b57`
and paired leanSPHINCS `3450eb19e4773eb54951de22342cb9d211df1f53`.
The [proof study](../2026-12-13-pq-leanvm/README.md) records its own
independently built verifier and prover at
`c9b351488ad2073209b655366d7164b797351f8f`. The proof SDK tree was the
base above. The separate proof workspace avoids making a guest compiler,
prover and large git checkout dependencies of ordinary SDK builds.

Rust 1.101.0 nightly `7df81381d027710708209f36b98d11b1c88f8d2e`,
nightly-2026-10-15, thin LTO, one codegen unit, abort on panic, SIMD128 and
optimized DWARF. Node 24.22.3, OpenSSL 3.6.5, Clang 19.1.7 for the shared
build, @dfinity/pic 0.16.1 and profiling PocketIC 16.1.0. AMD Ryzen
Threadripper PRO 3975WX, Linux x86-64, shared host. Every direct and shared
build checked its canonical outputs and exact source archive. Source list
hashes refer to the unmodified absolute-path receipts from that run.

| Artifact | Wasm bytes | Installed uncompressed SHA-256 |
| --- | ---: | --- |
| Original shared wasm64 | 3,810,644 | `88001606314414d3fc7c939735291056983f76ce67d742d24df643e890244ae4` |
| First shared wasm64 | 4,632,051 | `2fed22bb2963cb4f8cd4a2903f40bab02a6895bd6b473c6f7c783df3250c1629` |
| First direct wasm64 | 325,063 | `6d03aa010a89cf5aed2c7eccf87ca41e4c4b40d96d4cd0611b44dd9aa1dec090` |
| First direct wasm32 | 305,221 | `d7cd5fa372ec2821a24ce271cf2f01b62fcb46f736a264c990d7fb4901bc10cf` |
| Tuned direct wasm64 | 335,274 | `9fc163e41ac49de0946a822a7f1a18cf2021c8cc76d2abe7f9260006f91fc52b` |
| Tuned direct wasm32 | 315,952 | `2fb252b870dc67b831d8e5ccec6dfb9e61a6ad910eff5b42a8b5a16af8dbe32f` |

| Sources | Files | Source list SHA-256 | Gzipped source archive SHA-256 |
| --- | ---: | --- | --- |
| Original shared | 22115 | `e54e71e598f0a21f8f350bb8fd62d5976b9dd478a1ad1365d5954b3af0e0bab0` | `c3a8f5f8ccce67844596bcf02c21ec4a21e7fbd867b59b84604c881d49f8aa34` |
| First shared | 22350 | `8f929efc96e67e660e877a6f616baa9990d86261b971101d5653d76067c1d6bb` | `331ef7b1fc4dc025a837e6545b4719961a3ab84bb4acc5f2dda1377a1cc19928` |
| First direct, both widths | 22349 | `57ecb39d9af543c4200cb062ee541bc38e90272c0f49aaea02ef1638b546dc13` | `acb9192d909dd5c25c7ef08d19a0427286ed840dce4f73b63e86203bbd22f925` |
| Tuned direct, both widths | 22356 | `5ecdd34302505726ff6959b896524760f58be56a6fce52fb6133f2f1d3e4b62a` | `536b38c9c3c28ba233737a07f386fedf9c0af5a8902e50a97de2b221b7768ce6` |

The original source JSON exceeded V8's single-string limit. The crypto
loader now reads each compact file record independently and checks every
entry with the existing archive verifier. The initial loader failure yielded
no rows. An early direct build rejected a changed generator during compile.
Only a fresh build after freezing the sources entered the comparisons.

## Staged wasm64 results

Run the [shared harness](../../../../benches/crypto/README.md) at the first
integrated commit. Each row has distinct inputs, two fresh-message samples,
one 100-operation cohort and independent output checks after the body
counter. No control subtraction. The hash screen covered all 20 variants
at 32, 34, 36, 64, 66 and 72 bytes. Every one of the 120 cases completed.
Selected cells below give **body / whole** instructions. Matrix expansion
in ML-DSA uses 34 input bytes and takes 840 bytes over five SHAKE128 rate
blocks before any refill. SLH-DSA chains use 64 input bytes. The 64-byte
Keccak row is a microbenchmark. Paired leanSPHINCS uses 58 and 76 bytes.

| Hash and input bytes | Baseline | Scalar | Fixed | SIMD pair | Fixed SIMD pair |
| --- | ---: | ---: | ---: | ---: | ---: |
| Keccak-256, 64 | 1287939 / 1710094 | 1301339 / 1723494 | 1193339 / 1615494 | 916746 / 1338901 | 826946 / 1249101 |
| SHAKE128 → 840, 34 | 7152039 / 10177062 | 6599139 / 9624162 | 6538339 / 9563362 | 4494046 / 7519069 | 4449396 / 7474419 |
| SHAKE256 → 64, 64 | 2466639 / 2894720 | 1356839 / 1784778 | 1192939 / 1620878 | 958246 / 1386185 | 828646 / 1256585 |
| SHAKE256 → 16, 64 | 2461839 / 2880436 | 1313639 / 1732094 | 1191139 / 1609594 | 931846 / 1350301 | 824946 / 1243401 |

The generic scalar Keccak path regressed at 64 bytes. Keep the existing
Ethereum default. Fixed SIMD setup for the four rows cost 2,460,108,
8,773,160, 3,641,817 and 3,634,562 instructions respectively. Corresponding
page charges were 480,000, 960,000, 480,000 and 480,000. Empty loop controls
cost 414,323 except SHAKE256 → 64 at 414,305.

Original and integrated SHA-256 scalar and SIMD4 controls at 32 bytes
matched at 899,039 and 637,335 whole instructions respectively. ML-KEM-512
keygen changed from 112,323,284 to 112,403,284 and from 114,117,684 to
114,197,684 across the two matched iterations. The 80,000 increase in each
matches the increase from 1,600,000 to 1,680,000 in page charges. The
backend is unchanged. The shared module grew by 821,407 bytes including
the 571,800-byte upstream fixture.

All 23 staged signature cases passed at size 36. These ML-DSA cases use
the nonempty context `rsx/mldsa44` and stage deterministic laboratory
inputs. The fresh-input experiment separately charges all Wire handling.
Keygen and signing use public test seeds only.

| Operation | Setup | Body | Whole | Page charge | Loop control |
| --- | ---: | ---: | ---: | ---: | ---: |
| ML-DSA-44 keygen | 627531965 | 459105149 | 641496501 | 5200000 | 414323 |
| ML-DSA-44 sign hedged | 2186898657 | 1387349747 | 1394798696 | 5200000 | 414323 |
| ML-DSA-44 sign deterministic | 2011359328 | 1211811045 | 1219259994 | 5200000 | 414323 |
| leanSPHINCS paired | 3734336 | 640459993 | 640878135 | 1280000 | 414556 |

## Profile and optimization decisions

Every profile used a separate unprofiled twin. Body counters and whole
updates have different boundaries. Function weights below are physical
function charges from RSX Profiler, including dynamic sites where resolved.
Prepaid block cost cannot be assigned to one source line. All ten N1 first
direct profiles, two tuned profiles and seven selected staged profiles
reconciled with zero unexplained instructions and no top-level truncation.
Some stack details were truncated. Use the function totals and archived
boundary locations only. The staged SHAKE128 fixed pair observer added
226 instructions. Other selected pairs had zero delta. No diagnostic
counts were substituted for primary measurements.

- The first ML-DSA paired path charged 819,288 instructions to forward NTT
  on a single fresh key. The tuned path uses four public butterflies and
  Shoup quotients with independently bounded forward and inverse transforms.
  See [arithmetic and tests](../../../../cdk-rsx/crates/crypto/mldsa/README.md).
  The NTT function fell to 146,925 and paired Keccak became the largest
  function at 565,760. Archived source covered 436 of 454 queried boundaries
  before and 440 of 454 after. N100 whole verification fell from 266,006,976
  to 180,758,692, or 32.0%. The scalar control stays available by omitting
  `simd128-ntt`. The transform feature affects only public verification.
- Signing under the upstream backend showed a different cost distribution.
  The selected hedged N1 sample spent 6,349,192 in inverse transforms,
  4,218,930 in the signing function and 3,137,584 in Keccak. The deterministic
  sample charged 1,336,672 to inverse transforms. Different rejection
  sampling counts prevent a general speed conclusion from that pair.
- The leanSPHINCS control charged 8,556,109 to scalar Keccak at N1. Pairing
  FORS paths and 200 WOTS+C steps per layer reduced this to 547,013 plus
  5,487,872 in paired permutations. The first direct build resolved 400 of
  425 queried boundaries for this candidate.
- SLH initially paired only equal-length chains. Its N1 scalar permutation
  charge was 6,380,216. The tuned path pairs FORS openings and schedules
  independent WOTS+ steps half the remaining work apart. At most one odd
  step remains per layer. The scalar permutation charge fell to 690,040
  and paired permutations rose from 10,636,288 to 14,426,880. N100 whole
  cost fell from 1,865,292,460 to 1,656,079,867, or 11.2%. Coverage moved
  from 406 of 429 to 411 of 432 boundaries. All 481 possible checksums
  passed a separate scalar comparison.

The tuned wasm64 module added 10,211 bytes. All 744 admitted samples across
the two widths' initial sweeps and distribution matrices had identical
encoded request hashes, claim counts, key counts, preparation counts and
ordered verdicts on replay against the tuned build. This count excludes
the no-op, truncation checks, profiles and the additional crossover sweep.

## IC source review

The profiling binary SHA-256 was
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
Its embedded catalog was
`593a25a7fca34ea95347c764ae7d87034c3ae7267796490c3daef528cfe9d8f8`.
The independent source review matched the embedded static cost function
`ic.wasm.static.v1` to
[IC instrumentation](https://github.com/dfinity/ic/blob/49a94778d9aff90139cadc4f9c14b98b2aae42a4/rs/embedders/src/wasm_utils/instrumentation.rs#L287)
at revision `49a94778d9aff90139cadc4f9c14b98b2aae42a4`. Its text hash was
`f38dcb6f1882d16faeefd79034c2e13266518dcdb36deadc1e0e3fc7bde08188`.
The full instrumentation files differed. The checkout informs interpretation.
All billed figures came from the pinned running binary.

In this schedule scalar i64 rotate costs one unit. Two vector shifts and OR
cost five, an i8x16 shuffle costs three, and XOR and AND-NOT cost one each.
A widening low or high unsigned 32-bit multiply costs one, while i64x2
multiply costs four. Wasm64 scalar and SIMD loads and stores cost two each.
First access and first write each charge 80,000 per tracked 64 KiB heap
region. Packing, copies and page effects can dominate small batches.
Use the complete ledger and measured verdict count before selecting a path.

## Public corpora, memory and clients

The OpenSSL distinct corpora were generated once per scheme and replayed
unchanged. The leanSPHINCS [fixture recipe](../../../../benches/crypto/cases/src/lean_sphincs/generate.sh)
gave the same prefix hashes as the proof run. The first 100 signed rows
matched the checked vector. Additional measured proof prefixes were
33, 36, 91, 92, 93, 320 and 360, generated from the same N500 corpus.
These are the relevant input SHA-256 values.

| File and records | SHA-256 |
| --- | --- |
| ML-DSA distinct 500 | `58b52473e213b7d5776e395bce48324358416cca8295ef86915ae9553eaa73ec` |
| ML-DSA one key 500 | `f5ac8cf6d03e340fbea94d93e70b578bda261176e54aac5ad30fcbe3fc460400` |
| ML-DSA mixed 500 | `750e95b19e8bd929124366a0648c3d1ee6749f6b04354d07ff6fdda5703645f9` |
| SLH distinct 256 | `28d3afbf0e00667bd1a728220d30f631e6a8005ed819c7c4cfb3e8b9217c83c8` |
| SLH one key 100 | `5b0f4a8df7f71befe54588efbc484fc1ea15051b1d35bc2aebc74efbf7d096d8` |
| SLH mixed 100 | `8fdf09dd952ea5e0c4b7fc65bc818bd2421abf3400efbb15858b1c26024eef84` |
| leanSPHINCS distinct 500 | `874fbcc4f5f7985e6090a439aeac05592f4838877f3d401828b672209d3f4319` |

The ML one-key and mixed matrices use only the first 100 records of those
files. The generator creates fresh entropy for every new OpenSSL corpus.
New random corpora reproduce the workload with different signatures.
The [proof note](../2026-12-13-pq-leanvm/README.md) includes
the deterministic one-key and mixed leanSPHINCS hashes.

The one-thread Node fixture generator measured the following independent
OpenSSL operations on the same host. Throughput divides count by summed
operation time. Max RSS includes Node and retained inputs. These times
diagnose the external generator. See the family reports for SDK signing.

| Operation | N | Median ms | Nearest-rank p95 ms | Ops/s | Process max KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| ML-DSA keygen | 500 | 0.120 | 0.143 | 7791 | 80848 |
| ML-DSA sign | 500 | 0.504 | 1.664 | 1527 | 80848 |
| SLH keygen | 256 | 114.897 | 118.433 | 8.67 | 64212 |
| SLH sign | 256 | 875.620 | 890.536 | 1.14 | 64212 |

The single-threaded [native allocation probe](../../../../benches/crypto/pq/canister/examples/allocations.rs)
observed only one 100-byte result allocation per N100 direct verification
body on all ten paths. It excludes Wire and stack memory. The public ML-DSA
workspace holds 8,192 bytes of scratch, a 20,544-byte active prepared key
and up to 1,000 bytes of sorting indices. Paired expansion also uses two
840-byte output blocks. leanSPHINCS uses 648 bytes for nodes and a 200-byte
schedule. SLH uses 560 bytes for chain nodes and a 525-byte schedule.
Hash states, compiler spills, copies, guest verification scratch and
allocator metadata are additional. No instrumented Wasm allocation count
or worst-case stack high-water bound was established.

## Reproduction and checks

Use the [direct guide](../../../../benches/crypto/pq/README.md) on the tuned
commit with `--features simd128-ntt` passed to both direct builds. The first
direct commit used the same command without that feature. Use one sample
per distinct sweep cell on both widths. The N100 matrices use three samples
on wasm64 and one on wasm32. The tuned wasm32 matrix ran mixed before
invalid. Use two samples for the extended paired comparison and one
unprofiled twin per profile. For the tuned N1 profiles select
`--schemes ml-dsa-44,slh-dsa-shake-128s --backends paired`. The
[proof guide](../../../../benches/crypto/lean-vm/README.md) builds the
separate guest and proof fixtures, including the seven additional prefixes
of the same N500 file with two workers. For the additional end-to-end trial
use the [host runner](../../../../benches/crypto/lean-vm/run.mjs) included
with this report, its `--cold-prover` option and the N100 fixture against
the frozen proof artifact.
The native executable in that trial had SHA-256
`8606d8e762eabc9ac0d95f524a4a4c59301f646e718787d26d49f4068b710435`.

To reproduce the first shared screen, follow the shared
[toolchain setup](../../../../benches/crypto/README.md) with a fresh target,
the pinned PocketIC executable and an absolute `CDK_RSX_CLI`. With
`P` pointing to the new run directory, run the following Bash commands
from the repository root.

```bash
python3 benches/crypto/build.py --debug-artifacts --out-dir "$P/staged" \
  --clang "$NEWSTACK_CLANG" --clang-resource-dir "$NEWSTACK_CLANG_RESOURCE_DIR"
hashes=$(printf '%s\n' {keccak256,shake128-840,shake256-64,shake256-16}-{baseline,scalar,fixed,simd2,simd2-fixed} | paste -sd, -)
signatures=$(printf '%s\n' mldsa44.{keygen,sign.hedged,sign.deterministic} \
  mldsa44.verify.{fresh,one-key,mixed-keys,early}.{upstream,stream,prepared,paired} \
  lean-sphincs.verify lean-sphincs.verify.{fixed,paired,early} | paste -sd, -)
shared=(--artifact "$P/staged" --pocket-ic "$POCKET_IC_BIN" --contexts fresh-message
        --batches 100 --patterns valid --inputs distinct --samples 2)
node benches/crypto/run.mjs "${shared[@]}" --out "$P/hash" --cases "$hashes" \
  --sizes 34,64,32,36,66,72 --profiles 1 \
  --profile-cases shake128-840-baseline,shake128-840-simd2-fixed,keccak256-fixed,keccak256-simd2-fixed
node benches/crypto/run.mjs "${shared[@]}" --out "$P/signatures" \
  --cases "$signatures" --sizes 36 --profiles 0
node benches/crypto/run.mjs "${shared[@]}" --out "$P/controls" --sizes 32 \
  --cases sha256-scalar-cohort,sha256-simd4,mlkem512.keygen --profiles 0
node benches/crypto/run.mjs --artifact "$P/staged" --pocket-ic "$POCKET_IC_BIN" \
  --contexts fresh-message --batches 1 --patterns valid --inputs distinct --samples 1 \
  --out "$P/sign-profile" --cases mldsa44.keygen,mldsa44.sign.deterministic,mldsa44.sign.hedged \
  --sizes 36 --profiles 1
```

The [Chromium test](../../../../benches/crypto/pq/browser/README.md) passed
all eight checks with Chromium 142.0.7444.59 on the import-free module with
the transform feature enabled, 887,185 bytes, SHA-256
`74c7a16ba8ccf94dfd547f8329a62f3f63909fc7b0dd8066564afae1dff97239`.
The five native SDK tasks passed 77 tests on a clean, unchanged checkout
of the tuned commit. Root harness result SHA-256
`190929fc411854bdfa5e2ccb7964f417106f7270a105e9b853cf85731b44f1af`.
An earlier parent run detected a source change and was discarded. The
subsequent parent run passed with an unchanged tree and a pre-existing
untracked plan. The isolated clean rerun supplied the qualifying identity.
The benchmark workspace passed 125 tests with three timing diagnostics
ignored by the ordinary suite. The family reports cover the separate ML-DSA
and leanSPHINCS diagnostics.

## Final source check

Commit `7a03ed1c817d328aa9e5b5cdc2392a9765c18ea0`, SDK tree
`7e7337f3c8dbb8d7e91b266013c551c4a9dd61ae`, made the even-digit test
explicit and documented why FORS height indexes both paths in lockstep.
The only changed input in the direct build was the SLH-DSA source.
The 22,356-file source list now hashes to
`f1bb03460c440ae1671a21cd5667664c9677fdb9caf2dde6003f625177edb0ec`
and the compressed source archive to
`7437b94210d819b9fe162e4e56c62edac11c2ea790a27b1446213dedcc3b7038`
for both widths. The executable sections were byte-identical to the tuned
builds. Only four source line numbers changed in each data section.

| Target | Wasm bytes | SHA-256 |
| --- | ---: | --- |
| Direct wasm64 | 335,274 | `03000c726b823a7d4dee7af6cd24163208d7cf43a3179f8769f31c21d1720aa4` |
| Direct wasm32 | 315,952 | `5a04ce9450e7f14cb7cf27b30fd555f674d5bdbdbdb000c5d139ff751e876f79` |
| Browser wasm32 | 887,185 | `257a9979ccaf577a801f4e15080f3b01291ed38f59d4601a606ba3a5e5b80e60` |

The clean root harness passed all 77 native tests on the final source.
The source was unchanged and qualified. The result SHA-256 was
`28d12365bba16b98086de445814f7cd4e1a5ac8d4f3bb1c358fb7dae0c4e2bb8`.
All eight Chromium checks, 86 host tests and 125 benchmark workspace
tests passed, with the three timing diagnostics excluded as above.
Formatting and crate-only Clippy passed for all three signature crates.

Fresh installations of both final modules reproduced all 808 admitted
samples from the tuned direct builds. This included 188 sweep samples,
556 N100 matrix samples and 64 extended leanSPHINCS samples. The final
wasm32 matrix used the same invalid-before-mixed order as wasm64. Matching
by scheme, key distribution, batch size, backend, pattern and sample index
gave identical request and reply hashes, counts, verdicts, body and whole
instructions, page charges and accessed and dirty heap counts. Both sets of
16 paired proof comparisons also matched after excluding elapsed host time.
The reported latency and profiles above retain their original build identities.
