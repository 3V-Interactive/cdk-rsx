# Second IC qualification of the post-quantum primitives

13 December 2026. See the [direct and proof comparison](../../benchmarks/2026-12-13-pq-round2.md)
for whole updates and the first measured savings. This study separates
the arithmetic, paired permutation and chain scheduling changes. All
measurements used local disposable canisters. The SDK crates have no IC
dependency. The [leanVM study](../2026-12-13-pq-proof2/README.md) records
the independent proof program, provenance, source receipts and validation.

## Identities

Unified Git commits and exact SDK Git trees follow. Both direct widths used
the same Rust release configuration, SIMD128 and `simd128-ntt`. Build the
separate staged benchmark with its default features unless specified.

| Revision | Unified commit | SDK Git tree |
| --- | --- | --- |
| Prior direct | `7d4e95842fb8fe7f3340d01ced449864a58f4e53` | `b69cb34b3b818f946834c9adb585e4d17c0f0ee3` |
| Arithmetic, XMSS, signing and hybrid | `65470a6addc388b4685719a2d570be7ea2bd74b7` | `a46da3c194d0e96a937bce67c3484c8cc942f7aa` |
| Paired hashes, direct | `ceedb63aa0a0319ca2b748cdc87aefe7e0f5537d` | `a2f1aa12f20904276f7d3d1ba937c367a8ebc424` |
| Paired hashes, staged | `582d866328f800574735f03d83c35d2509d53831` | `a2f1aa12f20904276f7d3d1ba937c367a8ebc424` |
| Streamed WOTS, final direct | `572728dbddaea7f5a4f5178b65126681fe24dd26` | `e616f63d5da9fba71d5544298f5706a753f68293` |
| X-Wing feature forwarding | `4d0ff33a928b7b8f2de51d57572902e2a2070f1d` | `69f0a5b548aa2d1f3a6c3e9d944959745c5a7d15` |

The isolated proof source was integrated at
`8ab514a90d843eb6b8470e72ac49676619fb1c83`. Its workspace tree
`3c7dac0c1400b8fa70960c8b17fcdd17bc9f9705` matches the separately
qualified source at `8f445fdb1388ed88637f2b2b3f3473b90655c1d3`.
It stays outside the SDK lock and build graph. The later X-Wing feature
changes only three Cargo manifests and documentation. Direct canister
sources match the final direct revision. Keep their measured identity.

Rust nightly-2026-10-15, rustc `7df81381d027710708209f36b98d11b1c88f8d2e`,
LLVM 23.1.3, thin LTO, one codegen unit, panic abort and canonical debug
artifacts. Clang 19.1.7 for the staged build. Linux x86-64 on a shared AMD
Ryzen Threadripper PRO 3975WX, Node 24.22.3, OpenSSL 3.6.5, Chromium
142.0.7444.59, profiling PocketIC 16.1.0 at SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The [cost model study](../2026-12-13-pq-keccak2/README.md) distinguishes
the pinned source schedule and local estimator from installed measurement.

| Module | Bytes | Uncompressed Wasm SHA-256 |
| --- | ---: | --- |
| Prior direct 64 | 335,274 | `90ed3ae5ac11b6f756322e22105057a7d453671774df0f12eafb584b09e7bce4` |
| Prior direct 32 | 315,952 | `6699a5f3b8ed414c5afc7689c7247adf8abb5150ffd93bb4e6f7d99716b58a9c` |
| Arithmetic 64 | 342,594 | `d661f7205d891d6dc6b361522c6c16ffea3bc55590563954dff8fb8ddf93237a` |
| Paired hashes 64 | 377,319 | `be099c17afef5f7ea1d127db08752da4e267c4916349ac66828cc2a2cd20d6ae` |
| Final direct 64 | 377,909 | `33c1b66dffbf4ca91fc965708ee479d0d99e9b3a46d9a01ce9605706facc9fee` |
| Final direct 32 | 358,118 | `32a6d5ae2c26c0c5dbb8eeaf11b49761973310b9defb2e3593bfb827b71271b7` |
| Staged control 64 | 4,661,687 | `3e11b8d1cbbbbc210292302acc1154c4bc5e1ac288c371ae14072671dfb0886d` |
| Staged paired 64 | 4,673,263 | `fc8708fb428444fc101793e5818200510e17c5a152d837306382fb0a4e5e9759` |
| Staged paired with ML-KEM SIMD128 | 4,696,226 | `732e399bc73dd7e202a69c67cc0477188b0345690324c9c009d2ba72b8ce08a4` |
| Forwarded SIMD 64 | 4,696,318 | `afbfd8b43fe21e6038fe4c7e608f97271a2c2ece050d14953b89e1a59522f4eb` |

| Sources | Files | Source list SHA-256 | Gzipped source archive SHA-256 |
| --- | ---: | --- | --- |
| Prior direct, both widths | 22356 | `b8b920e5f80dbea58faaa1fb49a4b741abd00b4a2d43fa9c3ddf5ac6b40b2081` | `879b1a6291e8f58ce061c886dc89b4d48e810a64e3207a7d5e7cbf5f92b3f920` |
| Arithmetic | 22382 | `35073f8ce30de148dc359934c7499b8f60cade316fd539745265db6c438cf537` | `aed582d7e75c6ffb085227a54d57168814a288250ec6bac8d8da81dd40820d5d` |
| Paired hashes | 22382 | `fe1cb52a13a99cca4f6f635bb88ad04577e47d205566541048c013cb34cc2694` | `03d110a64f5ffee1ef6b80eeb85030a610a9daad0f889d6c97f0e3765160753e` |
| Final direct, both widths | 22386 | `2462ae5fe15929d5dff80b2a26f531024982bbf94803cade964ba03ab7bedc6e` | `df9d78992c5a6da26fd28a8bf71d4c8939550c5f20a0d4b9e53d96306815f284` |
| Staged control | 22383 | `efd1aa5a056d447156d0c5a023d70dc84849f3c9eb66e49b21c2ab4f926f97e5` | `53d1d7c321fca120ddde0382de06ce67dde4911c7ad72291e8fdcd94cf60be07` |
| Staged paired, both features | 22366 | `511835d3e04d6c5ba5ae09d11c7ac18778688a3298154e763d58ce288871a3df` | `08f45921d2446b817f42487f42dda0442fb4c2c3e76e8744bc4cf4a7d31e8635` |
| Forwarded SIMD 64 | 22387 | `ce1e2ccd65383cf218b130db231dd7343e53a92f0102dab14076eeb4366eab51` | `32c37d82d0164229b880c53102facb23141685001d973a98d2ed15eec25b8692` |

The two staged worktrees have different absolute paths. Comparing the
source manifests by repository-relative path found 17 extra Takt test
fixture source maps in the control. Only three shared file hashes differed,
all under the hash crate's Keccak directory. Both builds had the expanded
fixed-length dispatch and identical benchmark inputs. Each runner verified
its own canonical source archive, module and receipt before measuring.

## A. Keccak and SHAKE

The [paired backend](../2026-12-13-pq-keccak2/README.md) groups rounds,
computes short output prefixes and squeezes full SHAKE blocks. Both builds
ran 25 staged cases with 100 distinct inputs and two fresh-message samples.
Checked outputs and checksums matched across revisions. Below are the first
body / whole instructions. Page charges are included, with no subtraction.

| Input and fixed paired output | Control | Candidate | Page charge |
| --- | ---: | ---: | ---: |
| 58-byte Keccak-256 | 828,706 / 1,250,861 | 718,002 / 1,140,157 | 480,000 |
| 76-byte Keccak-256 | 829,906 / 1,252,061 | 718,352 / 1,140,507 | 480,000 |
| 34-byte SHAKE128 to 840 | 4,449,406 / 7,474,429 | 3,682,406 / 6,707,429 | 960,000 |
| 64-byte SHAKE256 to 16 | 824,956 / 1,243,411 | 715,702 / 1,134,157 | 480,000 |
| 80-byte SHAKE256 to 16 | 824,256 / 1,242,711 | 715,952 / 1,134,407 | 480,000 |

The unchanged RustCrypto Keccak control cost 194 extra instructions at each
size. The staged module grew by 11,576 bytes. The paired change alone added
34,725 bytes to the direct wasm64 binary. Standalone V8 p95 for 58-byte
Keccak worsened on both widths. The paired path stays explicit. All ten
staged ML-KEM, X-Wing and SHA-256 cases retained their first-sample costs
with the same scalar ML-KEM backend.

## B and C. Direct verification

The [ML-DSA change](../2026-12-13-pq-mldsa2/README.md) fuses public
arithmetic and vectorizes unpacking and sampling. The [WOTS change](../2026-12-13-pq-hashsign2/README.md)
streams chain runs and removes local schedules of 200 bytes for leanSPHINCS
and 525 for SLH-DSA. The [XMSS study](../2026-12-13-pq-xmss/README.md)
checks complete intermediate values against upstream. Every record still
receives its own verdict. These are whole wasm64 instructions at N100,
on identical valid inputs with distinct keys.

| Backend | Prior | Arithmetic and new crates | Paired hashes | Streamed WOTS |
| --- | ---: | ---: | ---: | ---: |
| ML-DSA paired | 180,756,934 | 123,342,341 | 112,796,741 | 112,796,741 |
| leanSPHINCS paired | 644,258,733 | 644,259,963 | 558,220,763 | 554,147,985 |
| SLH-DSA paired | 1,646,805,892 | 1,646,808,417 | 1,423,489,817 | 1,414,943,771 |
| leanXMSS x2 | New | 87,286,723 | 75,160,973 | 75,160,973 |

| Current control | wasm64 | wasm32 |
| --- | ---: | ---: |
| ML-DSA upstream | 344,219,449 | 330,920,236 |
| ML-DSA streaming | 191,527,087 | 185,984,760 |
| ML-DSA prepared, scalar hash expansion | 187,117,217 | 182,319,525 |
| leanSPHINCS ordinary | 1,070,738,523 | 1,052,159,905 |
| leanSPHINCS fixed | 892,568,923 | 880,508,105 |
| SLH-DSA upstream | 5,184,821,554 | 5,101,376,024 |
| SLH-DSA fixed | 2,386,875,141 | 2,371,767,023 |
| leanXMSS scalar | 127,377,126 | 126,591,494 |
| leanXMSS within one signature | 95,697,183 | 94,772,651 |

The SLH fixed control rose from 2,384,381,108 to 2,386,875,141. Retain
that regression in comparisons. The chain change reduced paired verification
another 4,072,778 and 8,546,046 instructions respectively, with 590 more
module bytes. The final direct wasm64 binary grew by 42,635 bytes overall.

The [replay check](../../../../benches/crypto/pq/replay.mjs) matched 744
primary updates including 417 wasm64 and 139 wasm32 population and rejection
samples and 94 sweep samples per width. All 220 paired samples were cheaper.
The comparison checks the full request digest, keys, claims, prepared count,
checked work and ordered verdicts. Eight reply lengths changed as body
counters crossed Wire integer boundaries. One identical-invalid reference
SLH-DSA sample on each wasm64 build had two attempts. Add 4,000,000,264
prior and 4,000,000,256 current discarded round instructions for those
particular calls. The discarded attempts lack complete memory detail. No
paired result, proof join or latency repeat depended on a retry.

| wasm64 N100 paired | Valid | All late invalid | Alternating | All early invalid |
| --- | ---: | ---: | ---: | ---: |
| ML-DSA | 112,796,741 | 112,796,545 | 112,795,901 | 81,859,857 |
| leanSPHINCS | 554,147,985 | 554,147,985 | 554,147,985 | 123,132,614 |
| SLH-DSA | 1,414,943,771 | 1,414,943,771 | 1,414,943,771 | Unqualified |
| leanXMSS x2 | 75,160,973 | 75,160,973 | 75,160,973 | Unqualified |

At 99 distinct leanXMSS records every pattern used 74,630,695 on wasm64
and 73,565,993 on wasm32. N500 ML-DSA passed at 561,166,271 on wasm64.
The native allocation check observed just the returned 100-byte vector in
each of 13 verification bodies. Stack, Wire buffers and metadata are outside
that probe. An ML-DSA active prepared key and verification scratch use
20,544 and 8,192 bytes. Each active XMSS lane has a 1,336-byte leaf input,
72 positions and a 69-byte step schedule in the paired paths. Neither
measurement establishes a compiled stack high-water mark.

### Profiles

Each diagnostic had an unprofiled twin. The arithmetic, prior and final
profiles reconciled with zero observer delta. Attribution below uses
physical functions, with separate paired full and prefix permutations.
Final direct source coverage counts archived points over queried points.
Final direct stacks were complete. Prior ML-DSA and SLH-DSA stack details
were truncated. Retain block costs independently of stack detail.

| wasm64 input | Prior whole | Current whole | Prior paired permutation | Current paired permutation | Current coverage |
| --- | ---: | ---: | ---: | ---: | ---: |
| ML-DSA N1 | 2,283,295 | 1,604,541 | 565,760 | 504,920 | 405/437 |
| leanSPHINCS N1 | 6,900,218 | 5,999,342 | 5,487,872 | 4,801,500 | 395/418 |
| SLH-DSA N1 | 16,576,026 | 14,309,307 | 14,101,568 | 12,337,875 | 406/425 |
| leanXMSS N2 | New | 1,963,962 | New | 1,249,875 prefix + 138,853 full | 421/439 |

The intermediate ML-DSA N1 cost 1,709,997. Its physical `verify` went
from 407,441 to 132,654 and `prepare_paired` from 403,927 to 148,957.
Inlining and instruction movement can change these boundaries. The full
update is the selection criterion.

## X-Wing hybrid key establishment

The [implementation](../../../../cdk-rsx/crates/crypto/xwing/README.md)
follows [X-Wing draft 11](https://www.ietf.org/archive/id/draft-connolly-cfrg-xwing-kem-11.html#section-5)
and remains experimental. It combines ML-KEM-768 and X25519. The SDK
takes fresh caller entropy, checks the ML-KEM public encoding, preserves
the original coordinate bytes in the combiner and retains implicit
rejection. The ciphertext is 1,120 bytes and the public key is 1,216 bytes.
A KEM provides neither sender authentication nor a complete channel.

The [extractor](../../../../cdk-rsx/crates/crypto/xwing/tests/vectors/extract.py)
pins the archived draft. All three Appendix C records passed, including
the complete exported public keys, ciphertexts and shared secrets. Their
concatenation hashes to
`ef3bccae69f45d2b4eab660f0dbe39bec9ff5273d503f8063bf9cea78486d1cd`.
Tests also independently reconstruct the rejection transcript and cover the
public coefficient limit, high-bit aliases and a zero X25519 result. A separate
review of the initial integrated commit reported agreement with registry
ML-KEM, a separate RFC 7748 calculation and Python SHA-3/SHAKE on 234
encapsulations and 702 decapsulations per path. That was a targeted check.
The independent script was disposable. The retained vectors and Rust tests
are the reproducible controls. No audit or compiled timing claim follows.

[Staged cases](../../../../benches/crypto/cases/src/xwing.rs) use public lab
seeds. The first three cases use distinct recipients. The last three use
the same one recipient and 100 distinct ciphertexts in the same order.
All timed runs include parsing where applicable, the caller loop and output
materialization. Key generation checks the public bytes and drops the private
object. Encapsulation checks both outputs. Decapsulation checks all shared
secret bytes using expectations prepared outside the body. The second sample
overwrites the prior outputs, including erasure of replaced shared secrets.
This is a KEM benchmark with synthetic staging. It excludes established-session
AEAD, client transport, persistence and entropy acquisition.

| N100 operation | Setup | Body | Whole | Page charge | Host ms, both samples |
| --- | ---: | ---: | ---: | ---: | ---: |
| Key generation | 1,130,201,206 | 236,329,753 | 240,154,190 | 1,360,000 | 48.5, 50.3 |
| Encapsulate | 1,130,112,043 | 461,596,267 | 465,157,730 | 1,200,000 | 76.7, 75.6 |
| Decapsulate, distinct | 1,129,670,564 | 675,061,156 | 675,484,591 | 1,040,000 | 96.1, 97.4 |
| One recipient, expand per ciphertext | 1,132,514,157 | 676,957,260 | 677,380,695 | 1,040,000 | 99.2, 94.4 |
| Expand once | 1,132,594,080 | 443,403,778 | 443,827,213 | 1,040,000 | 77.0, 77.0 |
| Expand once, cache the matrix | 1,132,514,739 | 370,913,532 | 371,336,967 | 1,040,000 | 70.1, 79.6 |

These are first-sample instructions for the shared control on wasm64.
The second keygen sample matched. Each other second body and whole cost
12,800 more. Setup includes constructing and checking all fixtures. At N100
the cached path saved 45.2% over reopening the recipient per ciphertext and
16.3% over the expanded key alone. With every ciphertext modified or with
alternating modifications, all four decapsulation modes passed. The first
byte of the ML-KEM ciphertext changed. The benchmark requires different
derived secret bytes and a successful fixed-size decapsulation.

| Ciphertexts | Expand per ciphertext | Expand once | Also cache matrix |
| ---: | ---: | ---: | ---: |
| 1 | 7,498,273 | 7,502,819 | 7,715,104 |
| 2 | 14,261,719 | 11,907,093 | 11,385,009 |
| 3 | 21,025,034 | 16,311,236 | 15,054,783 |
| 8 | 54,921,390 | 38,411,732 | 33,483,434 |
| 16 | 109,027,565 | 73,644,531 | 62,841,281 |
| 32 | 217,319,565 | 144,189,779 | 121,636,625 |
| 64 | 433,823,585 | 285,200,295 | 239,147,203 |
| 85 | 575,931,945 | 377,766,043 | 316,291,332 |
| 100 | 677,380,695 | 443,827,213 | 371,336,967 |
| 128 | 866,831,969 | 567,221,671 | 474,169,093 |
| 256 | 1,732,928,144 | 1,131,343,830 | 944,292,020 |
| 500 | 3,384,041,144 | 2,206,818,862 | 1,840,581,016 |

Each row charges the first whole update. Preparation loses at one, wins
at two and stayed ahead through the measured limit of 500. The first sweep
also measured 1,197,759,392 / 2,323,256,432 / 3,374,580,816 instructions
for 500 key generations, encapsulations and distinct-recipient decapsulations.
All six cases passed at the ten baseline sizes. Sizes 2–7 have two samples
per one-recipient path. Other sizes except 100 have one sample.

### ML-KEM SIMD128 inside X-Wing

On the staged paired-hash revision, enable `--features mlkem-simd128` on
the [shared builder](../../../../benches/crypto/build.py). This selects the
ML-KEM polynomial kernels. X25519 stays on the same ladder. The feature adds
22,963 bytes to that artifact. All 20 primary samples matched the same-build
scalar controls on per-operation group checksums. The adapter checks complete
output bytes after the timed body. The eight modified-input rows also passed
and their checksums matched the earlier scalar run by pattern.

| Operation | SIMD body | SIMD whole | Whole saving vs scalar |
| --- | ---: | ---: | ---: |
| Key generation | 207,276,353 | 211,100,790 | 12.1% |
| Encapsulate | 427,415,867 | 430,977,330 | 7.3% |
| Decapsulate, distinct | 591,940,156 | 592,363,591 | 12.3% |
| One recipient, expand per ciphertext | 593,836,260 | 594,259,695 | 12.3% |
| Expand once | 389,045,644 | 389,469,079 | 12.2% |
| Expand once, cache the matrix | 316,536,998 | 316,960,433 | 14.6% |

The [X-Wing crate](../../../../cdk-rsx/crates/crypto/xwing/README.md) now
forwards `simd128` to ML-KEM. The final installed forwarding build passed
all 43 staged cases. The 50 hash samples matched the paired hash build.
The 20 valid KEM and control samples and eight modified KEM samples matched
the SIMD build. In each comparison the body and whole instructions and
group checksums were identical. The integrated artifact was 92 bytes larger.

Four isolated Node probes on the forwarding
revision compared both backend settings on wasm32 and wasm64. All three
draft answers and implicit rejection agreed byte for byte, including first
and last ML-KEM ciphertext-byte mutations, modulus and length checks,
coordinate aliases and zero results. An independent host calculation
reconstructed the transcripts. The disposable probes exported the SDK tests.
With `+simd128` on both builds, the enabled forward transform, inverse
transform and multiply-accumulate functions together contained 16
`i16x8.mul`, 15 signed widening multiplies and six signed narrowing
instructions per width. The default versions contained none of these
instructions in the three functions. Other functions may autovectorize.

All three N1 scalar profile ledgers reconciled with zero observer delta.
Stack details were truncated. Archived source coverage was 446/476 for
key generation, 455/490 for encapsulation and 482/503 for decapsulation.
Key generation attributed 629,581 to Keccak and 388,764 to the forward NTT.
Both remaining operations attributed 1,301,690 each to Curve25519 field
multiplication. Decapsulation also attributed 1,279,804 to Keccak and
777,528 to the forward NTT. These are physical function totals for the
profile artifact. The observed cost motivated the separate backend test.

## Reproduction and limits

Use [the direct guide](../../../../benches/crypto/pq/README.md) with one
isolated target per concurrent build. Reuse its exact same public input files
on both builds. Select the three original schemes explicitly in the shared
sweeps and use the new harness for both revisions. The prior canister does
not accept the leanXMSS selector. At each width run the matrix and sweep,
then use `replay.mjs` separately on the two matrix directories and on the
two sweeps. For timing run `--schemes ml-dsa-44,lean-sphincs,slh-dsa-shake-128s
--batches 100 --backends paired --samples 10` in the order reported in the
[summary](../../benchmarks/2026-12-13-pq-round2.md#local-latency). For XMSS
attribution use `--schemes lean-xmss --backends x2 --batches 2 --profiles`.
The dual-width proof comparison uses the [same proof fixtures](../2026-12-13-pq-proof2/README.md)
and no profile rows. Every compared direct prefix has two samples. The
first goes into the join. Run the additional direct batches 65,67,69 for
leanSPHINCS and 86 through 99 inclusive for leanXMSS and provide the
corresponding extra proof directories to the comparison. Combine only
matching guest, scheme, corpus, target and module identities.

| Distinct population | Records | Raw SHA-256 |
| --- | ---: | --- |
| ML-DSA | 500 | `2c1d6b7d56490b54b8e59aa8a8f9d9e89741358ce54419a678a59a94952e6d3c` |
| SLH-DSA | 256 | `56cd1362f2687def9fab1865047a6439a265660bd677750442212ccb35576f8c` |
| leanSPHINCS | 500 | `874fbcc4f5f7985e6090a439aeac05592f4838877f3d401828b672209d3f4319` |
| leanXMSS | 500 | `5051dddcff7ff10c55b1bf30ae88ff5c730a62220929bd0b1733b6c38f1961ff` |

OpenSSL randomizes the first two populations. A new run can have different
costs. The deterministic leanVM generator pins the latter two. For staged
comparison set `POCKET_IC_BIN` to the profiler binary, prepare the dependencies
in the [shared guide](../../../../benches/crypto/README.md), then run in Bash
with a fresh absolute `S` under ignored storage at each revision.

```bash
export CARGO_TARGET_DIR="$S/target" TMPDIR="$S/temp"
source tools/env.sh
export CDK_RSX_WIRE_RUNTIME="$S/host/wire-runtime.mjs"
export CDK_RSX_CLI="$(command -v cdk-rsx)"
python3 benches/crypto/build.py --debug-artifacts --out-dir "$S/artifact" \
  --clang "$CLANG" --clang-resource-dir "$RESOURCE_DIR"
run=(node benches/crypto/run.mjs --artifact "$S/artifact" --pocket-ic "$POCKET_IC_BIN"
     --contexts fresh-message --inputs distinct)
hashes=keccak256-baseline,keccak256-fixed,keccak256-simd2-fixed,shake128-840-simd2-fixed,shake256-16-simd2-fixed
dec=xwing.decapsulate,xwing.decapsulate.one-seed,xwing.decapsulate.one-key,xwing.decapsulate.prepared
kem=xwing.keygen,xwing.encapsulate,$dec
ctrl=mlkem512.keygen,mlkem768.keygen,sha256-scalar-cohort,sha256-simd4
"${run[@]}" --out "$S/hash" --sizes 34,58,64,76,80 --cases "$hashes" \
  --batches 100 --patterns valid --samples 2 --profiles 0
"${run[@]}" --out "$S/kem" --sizes 32 --cases "$kem,$ctrl" \
  --batches 100 --patterns valid --samples 2 --profiles 0
"${run[@]}" --out "$S/reject" --sizes 32 --cases "$dec" \
  --batches 100 --patterns mixed,invalid --samples 1 --profiles 0
"${run[@]}" --out "$S/sweep" --sizes 32 --cases "$kem" \
  --batches 1,8,16,32,64,85,128,256,500 --patterns valid --samples 1 --profiles 0
"${run[@]}" --out "$S/small" --sizes 32 --cases "${dec#*,}" \
  --batches 2,3,4,5,6,7 --patterns valid --samples 2 --profiles 0
"${run[@]}" --out "$S/profile" --sizes 32 --cases xwing.keygen,xwing.encapsulate,xwing.decapsulate \
  --batches 1 --patterns valid --samples 1 --profiles 1
```

Set `CLANG` and `RESOURCE_DIR` to the Clang executable and its resource
directory. Repeat the N100 cases on the SIMD build. Keep the general
sweeps and profiles on the staged control. The shared harness targets
wasm64. There is no installed wasm32 X-Wing cost claim.

### Qualification

The root native harness on the frozen final direct commit reported clean
and unchanged source, with SHA-256
`620f68c8f5e8c6a526c4eff0c9e8ae6c3cd8b23e02e3698de6e3119de0b93310`
for its results. It ran 93 passing tests including one doctest. Its two
ignored XMSS tests require external records and trace data. Both passed
in a separate run with [the pinned vectors](../2026-12-13-pq-xmss/README.md#reproduce).
The registry now requests signing for SLH-DSA. A verification-only run
also passed. To reproduce the root selection, prepare the isolated Cargo
home per the repository guide and use Bash.

```bash
tasks=()
for crate in hash mlkem mldsa lean-sphincs lean-xmss slhdsa xwing; do
  tasks+=(--task "native:cdk-rsx-crypto-$crate")
done
python3 tools/test.py run "${tasks[@]}" --jobs 4 --build-jobs 3 --test-threads 2 \
  --cargo-home "$CARGO_HOME" --output "$S/native"
```

The feature-enabled suites passed 39 tests over the five signature and
hybrid crates plus 56 hash and ML-KEM tests. Strict crate-only Clippy
passed on the five. The proof workspace passed 27 locked release tests.
The shared benchmark workspace passed 127 tests, with three opt-in timing
diagnostics ignored. All 88 host tests passed. Each of the 39 changed
Rust files passed rustfmt. The whole benchmark workspace format check
reported pre-existing differences in unrelated files and vendored sources.

[Chromium](../../../../benches/crypto/pq/browser/README.md) passed 11 checks
on each import-free wasm32 module. With ML-DSA SIMD and scalar ML-KEM,
1,539,645 bytes hashed to
`0948f0c347e15e8295a4e0a5ac3fdb12dcfa17e8fb6ffdc3716acb1a7f8109dc`.
The forwarding revision with both SIMD features used 1,535,862 bytes at
`7e88eb5e73f331cbdcdc34f20fdd975939d329ffda52e9b8fefa9f9b9f525058`.
The opt-in X-Wing crate tests, staged adapter and crate-only Clippy also
passed at that revision. No browser proving, deployed network timing,
production protocol approval, FIPS validation or compiled side-channel
qualification follows from these checks.
