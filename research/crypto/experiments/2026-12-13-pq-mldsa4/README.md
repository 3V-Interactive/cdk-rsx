# ML-DSA-44 verification across two fresh keys

13 December 2026. **For 100 distinct keys, standalone Wasmtime fuel fell
10.35% on wasm32 and 10.23% on wasm64.** The [new workspace method](../../../../cdk-rsx/crates/crypto/mldsa/README.md#verify-two-fresh-keys)
pairs the public-key and final challenge hashes. Interleaving matrix
expansion across keys left the SHAKE128 permutation count and cost unchanged.
One key or 13 repeated keys at N100 saved less than 0.15%. Keep the
existing preparation path for repeats and odd tails.

These measurements cover verification of already grouped inputs. The
[direct IC benchmark](../../../../benches/crypto/pq/README.md) owns sorting,
scatter, Wire, whole-update instructions, charged regions and committed
heap pages. This standalone diagnostic neither installs a canister nor
estimates those costs from fuel. The [prior installed comparison](../2026-12-13-pq-ic3/README.md)
and [signed transform study](../2026-12-13-pq-mldsa3/README.md) describe
their own artifacts.

## Where the savings come from

The earlier paired path expands adjacent columns of one key. An initial
probe on 100 fresh OpenSSL records attributed 44.62M fuel to paired
Keccak permutations for matrix expansion. Each key has 16 matrix entries
and each entry requests five SHAKE128 rate blocks. Every lane was already
occupied. Pairing keys at the same row and column still required 4,000
paired permutations. The [new schedule](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/pair.rs)
keeps only one matrix row per key. That leaves space for both transformed
responses, both challenge polynomials and both independent transcripts
within one 28,736-byte workspace.

For the 100-key batch, hashing the two 1,312-byte public keys together
replaced 1,000 scalar permutations with 500 paired ones. Hashing each
832-byte transcript alongside its sibling replaced another 700 scalar
permutations with 350 paired ones. The message representative and
challenge sampler still run separately, each using 100 scalar permutations
on this input. Both paths executed 9,900 individual Keccak permutations
counting both lanes. Each also decoded 400 public polynomials and 400
responses, sampled 1,600 matrix entries and 100 challenges, ran 900
forward transforms, and evaluated 400 row products, inverse transforms
and high-bit encodings.

The table reports exclusive fuel in the [phase probe](../../../../benches/crypto/pq/mldsa4/phases.py)
for the same 100 valid distinct records, in millions. The phase builds
keep selected Rust functions out of line. WABT text instrumentation
surrounds named direct calls with Wasmtime fuel readings. Charges include
the probes and may cross a call boundary through block prepayment.
The key-hash interval includes the control's preparation wrapper.
Other matrix work includes input construction, stores and loop control.
Other work includes grouping and result writes. Use the uninstrumented
modules below for comparisons.

| Phase | wasm32 prior | wasm32 pair | wasm64 prior | wasm64 pair |
| --- | ---: | ---: | ---: | ---: |
| Public-key hash | 11.482 | 6.212 | 11.432 | 6.229 |
| Matrix SHAKE128 permutations | 44.624 | 44.624 | 44.624 | 44.624 |
| Matrix sampling | 2.432 | 2.432 | 2.432 | 2.432 |
| Other matrix work | 1.309 | 1.321 | 1.302 | 1.302 |
| Public coefficient decoding | 0.444 | 0.444 | 0.457 | 0.457 |
| Public transforms | 3.478 | 3.478 | 3.481 | 3.481 |
| Response decoding | 0.797 | 0.797 | 0.797 | 0.797 |
| Response and challenge transforms | 3.885 | 3.880 | 3.889 | 3.884 |
| Challenge sampling | 1.595 | 1.595 | 1.593 | 1.593 |
| Row products | 3.033 | 3.023 | 3.084 | 3.074 |
| Inverse transforms | 3.583 | 3.583 | 3.586 | 3.586 |
| Hint correction and encoding | 1.005 | 1.005 | 1.031 | 1.031 |
| Message and final challenge hashing | 9.356 | 5.640 | 9.328 | 5.638 |
| Other | 0.259 | 0.284 | 0.255 | 0.287 |
| Total before rounding | 87.282526 | 78.318060 | 87.290422 | 78.415060 |

## Matched calls

The [input generator](../../../../benches/crypto/pq/mldsa4/inputs.py)
uses reproducible public laboratory seeds and OpenSSL deterministic
signing. Each row has a 1,312-byte key, a 36-byte message, an empty
context and a 2,420-byte signature. The [OpenSSL oracle](../../../../benches/crypto/pq/mldsa4/oracle.mjs)
checks every input and mutation before sorting. The host sorts on all
key bytes. The [Wasm probe](../../../../benches/crypto/pq/mldsa4/probe.rs)
groups adjacent equal keys, verifies all rows and writes every verdict.
The host scatters the results back into the original order and compares
them byte for byte. Staging, sorting, scatter, host checks, workspace
allocation and cleanup are outside the measured export.

The control prepares once per key and evaluates each signature independently.
The candidate pairs adjacent groups of one and uses the control schedule
elsewhere. The scalar candidate checks the pair as two successive single
keys. Both builds enable `simd128-ntt`. The scalar control also explicitly
disables Wasm SIMD for the whole graph, including SHAKE, and passes
`wasm2wat --disable-simd`. Disabling the ML-DSA feature alone would leave
the paired hash vectorized.

Each cell gives **prior → candidate** fuel in millions. The first four
populations show the first call on a new instance. Identical valid calls
and recovery calls used exactly the same fuel as the first. One key has
distinct messages. Mixed cycles 13 keys. Ragged replaces every third
distinct row with a different message from one shared key, so repeats and
singletons occur together. The rotating column gives the median of the
next four calls after the distinct first call, each with disjoint keys,
including at N500.

| Wasm | N | One key | Mixed | Ragged | Distinct | Rotating |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SIMD 32 | 32 | 9.090 → 9.077 | 16.398 → 16.386 | 21.866 → 20.054 | 27.944 → 25.052 | 27.936 → 25.044 |
| SIMD 32 | 100 | 27.131 → 27.092 | 34.439 → 34.401 | 67.259 → 61.461 | 87.305 → 78.267 | 87.299 → 78.261 |
| SIMD 32 | 500 | 133.247 → 133.053 | 140.561 → 140.367 | 335.650 → 305.579 | 436.518 → 391.328 | 436.450 → 391.260 |
| SIMD 64 | 32 | 9.100 → 9.088 | 16.404 → 16.399 | 21.869 → 20.079 | 27.942 → 25.085 | 27.934 → 25.077 |
| SIMD 64 | 100 | 27.166 → 27.127 | 34.469 → 34.438 | 67.268 → 61.541 | 87.300 → 78.370 | 87.294 → 78.364 |
| SIMD 64 | 500 | 133.424 → 133.229 | 140.734 → 140.546 | 335.692 → 305.982 | 436.493 → 391.846 | 436.425 → 391.779 |
| Scalar 32 | 32 | 40.361 → 40.307 | 58.733 → 58.680 | 72.509 → 72.456 | 87.819 → 87.766 | 87.819 → 87.766 |
| Scalar 32 | 100 | 122.881 → 122.714 | 141.253 → 141.087 | 223.916 → 223.751 | 274.436 → 274.272 | 274.435 → 274.271 |
| Scalar 32 | 500 | 608.289 → 607.457 | 626.664 → 625.832 | 1118.058 → 1117.234 | 1372.180 → 1371.359 | 1372.179 → 1371.359 |
| Scalar 64 | 32 | 41.251 → 41.198 | 59.727 → 59.674 | 73.581 → 73.528 | 88.977 → 88.924 | 88.977 → 88.924 |
| Scalar 64 | 100 | 125.646 → 125.479 | 144.122 → 143.956 | 227.251 → 227.086 | 278.056 → 277.891 | 278.055 → 277.890 |
| Scalar 64 | 500 | 622.081 → 621.247 | 640.559 → 639.726 | 1134.725 → 1133.898 | 1390.279 → 1389.456 | 1390.279 → 1389.456 |

The distinct N100 totals were 87,304,679 → 78,266,722 fuel on wasm32
and 87,299,675 → 78,370,422 on wasm64 with SIMD. The first call at
N1, where the probe cannot form a pair, took 871,075 → 870,773 and
871,031 → 871,267 respectively. At odd N31, N99 and N499, valid distinct
fuel fell by 10.02%, 10.25% and 10.33% on wasm32 and by 9.89%, 10.12%
and 10.21% on wasm64. The largest increase across all SIMD cases was
0.0991% for an N1 bad hint on wasm64. The largest scalar increase
was 0.0062% for 500 bad hints under one key on wasm32.

### Rejection and reuse

At each of N1, 31, 32, 99, 100, 499 and 500 the [driver](../../../../benches/crypto/pq/mldsa4/measure.py)
runs a first and a warm valid call, then each of three mutations followed
immediately by the original batch. The separate rotating sequence uses five valid
disjoint windows followed by five mutation and recovery pairs, one per
window. It changes commitments in windows 0 and 3, corrupts the final
hint endpoint of each row in window 1 and mixes valid and invalid rows
in windows 2 and 4.
Each sequence reuses its dirty workspace.

The changed commitment flips bit zero of the first signature byte and
requires a full equation check. The bad hint sets the last endpoint to 81
with a maximum of 80. The mixed mutation cycles through nine input rows.
Indices 0, 2 and 5 change a commitment, a message and a hint respectively.
Indices 7 and 8 set the first packed response coefficient to 78 and
262,144 − 78, which hit the two excluded norm boundaries. Indices 1, 3,
4 and 6 remain valid. This accepts 44 of 99, 44 of 100 and 223 of 500.

The table shows millions of fuel for the first distinct window. A pair
that fails decoding rejects the malformed lane and checks its sibling
with the ordinary path. With two bad hints, the sibling still pays for
preparation. This explains the larger saving for early rejection. Neither
the equation nor its rejection conditions changed for valid encodings.

| Backend | Bits | N | Valid | Changed commitment | Bad hint | Mixed mutation |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| SIMD | 32 | 99 | 86.429 → 77.572 | 86.429 → 77.572 | 63.248 → 31.993 | 78.717 → 57.909 |
| SIMD | 32 | 100 | 87.305 → 78.267 | 87.305 → 78.267 | 63.889 → 31.984 | 79.593 → 57.688 |
| SIMD | 64 | 99 | 86.424 → 77.674 | 86.424 → 77.674 | 63.208 → 32.000 | 78.701 → 57.967 |
| SIMD | 64 | 100 | 87.300 → 78.370 | 87.300 → 78.370 | 63.849 → 31.990 | 79.577 → 57.745 |
| Scalar | 32 | 99 | 271.691 → 271.529 | 271.691 → 271.529 | 154.637 → 154.639 | 233.178 → 233.071 |
| Scalar | 32 | 100 | 274.436 → 274.272 | 274.436 → 274.272 | 156.199 → 156.201 | 235.922 → 235.813 |
| Scalar | 64 | 99 | 275.275 → 275.112 | 275.275 → 275.112 | 155.492 → 155.494 | 235.865 → 235.757 |
| Scalar | 64 | 100 | 278.056 → 277.891 | 278.056 → 277.891 | 157.063 → 157.065 | 238.646 → 238.536 |

Each uninstrumented module checked 59,314 verdicts across 329 calls.
Across both widths and both backends **all 237,256 verdicts per revision
matched OpenSSL in original order**, with 164,928 accepts and 72,328
rejects. Each stack-instrumented copy independently replayed the same
sequence. Repeating an input after rejection or workspace replacement
reproduced its verdicts, fuel and stack depth. These totals exclude phase,
stack and timing probes.

### Memory and code

The [workspace](../../../../cdk-rsx/crates/crypto/mldsa/src/verify/workspace.rs)
still requires 28,736 initialized bytes aligned to eight, comprising
20,544 for the prepared key and 8,192 for scratch. On Wasm SIMD the new
path temporarily borrows a 24,084-byte prefix as two lanes and shared
buffers. Compile-time checks enforce size, alignment and padding-free
integer layouts. Every pair consumes the previous preparation, even on a
format error. A caller must prepare again before single verification.
There is no key cache across groups or calls and no result cache.

Each module started with 31,522,816 bytes of linear memory and never grew.
The driver checked input bytes, guard bytes around workspace and results,
the entire unused result suffix and restoration of the stack pointer.
A separate copy recorded the lowest value written to `__stack_pointer`.
These are observed Wasm linear stack depths for the measured workloads.
They exclude host spills and do not bound every possible input.

| Backend | Bits | Peak stack B | Standalone module B | Growth B |
| --- | ---: | ---: | ---: | ---: |
| SIMD | 32 | 1,488 → 1,136 | 62,868 → 73,442 | 10,574 |
| SIMD | 64 | 1,504 → 1,200 | 66,779 → 77,594 | 10,815 |
| Scalar | 32 | 2,880 → 1,936 | 47,834 → 49,066 | 1,232 |
| Scalar | 64 | 2,864 → 1,936 | 51,767 → 52,984 | 1,217 |

I discarded an earlier interleaving because its combined hash and row
frames raised the example's observed stack to 2,080/2,176 bytes on valid
pairs and 2,864/2,960 on malformed pairs (wasm32/wasm64). Separating the
hash, challenge and row frames also reduced depth on the ordinary path.
The larger SIMD module is the remaining size cost.

### Host latency

These unmetered Wasmtime measurements cover a Python-to-Wasm call with
100 rows on CPU 16 of a shared AMD Ryzen Threadripper PRO 3975WX host.
They include grouping, verification and verdict writes. They exclude
compilation, instantiation, staging, sorting, scatter and checking. The
first call always ran the control first. The next 50 pairs alternated
order. After ten additional warmups, the last 40 samples per module give
the median and nearest-rank p95. Rotation cycles through the five windows.
Times are milliseconds for SIMD, prior → candidate.

| Bits | Keys | First | Warm median | Warm p95 |
| --- | --- | ---: | ---: | ---: |
| 32 | one | 1.986 → 1.729 | 1.827 → 1.757 | 1.991 → 1.878 |
| 32 | mixed | 2.524 → 2.426 | 2.288 → 2.285 | 2.408 → 2.387 |
| 32 | ragged | 4.257 → 3.959 | 4.230 → 3.981 | 8.318 → 7.214 |
| 32 | distinct | 5.810 → 5.257 | 5.524 → 5.135 | 5.965 → 5.557 |
| 32 | rotating | 6.083 → 5.678 | 5.454 → 5.063 | 5.914 → 5.457 |
| 64 | one | 1.987 → 1.906 | 1.959 → 1.983 | 2.093 → 2.194 |
| 64 | mixed | 2.525 → 2.497 | 2.386 → 2.379 | 2.647 → 2.609 |
| 64 | ragged | 5.288 → 4.907 | 4.746 → 4.404 | 4.994 → 4.744 |
| 64 | distinct | 6.163 → 5.589 | 6.144 → 5.522 | 6.342 → 5.678 |
| 64 | rotating | 5.970 → 5.556 | 5.906 → 5.522 | 5.934 → 5.556 |

Warm distinct medians fell on both widths. The wasm64 one-key median
rose 1.2% and its p95 rose 4.8%. Small differences and the spread of
the ragged wasm32 times warrant caution on a shared host. No latency
claim here covers an IC replica or a browser.

## Reproduction and identities

| Revision | Unified commit | SDK tree | ML-DSA tree |
| --- | --- | --- | --- |
| Control | `7359bf3930c85c28691a6cb66c030142d4579356` | `4bc170cacedffdd28b900d7070a8afaa2029e967` | `4720889ace249191be091c34a728a3b781b4a537` |
| Candidate | `7d939717403371f056671eb36d98824b3862d63a` | `916504abe37d9e9dc430ec2c2c5d0f18fdf57502` | `04905d51af48d0f336215aeaf2ff793be6add3b5` |

Both use the hash crate tree `af5e53ab22729e54283dda636956a4b6dd99e1e8`
and SDK lockfile SHA-256 `c99adab0f77bf18ea6dad6e3d189ecaef6293ecf2893a743ea57a280e73ce685`.
Diagnostic commit `9481bf5f19070f5a4d0c938fd8c2766c709e210b` supplies the
[standalone tooling](../../../../benches/crypto/pq/mldsa4/build.sh) at
tree `ff1e3138566cce39e721b076471d04434db2cc13` and the existing PQ
[corpus definitions](../../../../benches/crypto/pq/corpus.mjs).

The builder archives each SDK into a fresh directory, substitutes the
same example probe and selects the candidate call site with
`--cfg fresh_pair` on that example only. It builds offline and locked
with `-Zbuild-std=std,panic_abort`, release thin LTO, one codegen unit
and the SDK's Wasm flags, changing only the SIMD flag for scalar builds.
After capturing the primary modules it adds out-of-line boundaries in
the disposable copies. I discarded an initial phase profile because a
matrix wrapper was inlined and a generic transform name overcounted
calls. The final script checks operation counts and both widths agree.
The corrected build used fresh output directories with the same private
content-checked Cargo targets per revision. All eight primary modules
matched the first build byte for byte.

Use the SDK's nightly-2026-10-15 compiler, rustc
`7df81381d027710708209f36b98d11b1c88f8d2e`, Cargo 1.101.0-nightly
`3960fa69b`, LLVM 23.1.3 and a private, preseeded Cargo home. The host
used Python 3.12.16 with Wasmtime 51.0.0, WABT 1.0.36, Node v24.22.3
and OpenSSL 3.6.5 for both Node and the command line. The Wasmtime
library SHA-256 was `e3b6f82a76730979875b0c336e573583e1bd9deb052ac44be771e19b1dc51e00`.
Run from the root with those executables on PATH and Python assertions
enabled.

```bash
mkdir -p tmp
p=$(mktemp -d "$PWD/tmp/mldsa4.XXXXXXXX")
export CARGO_BUILD_JOBS=4 RAYON_NUM_THREADS=4 RUST_TEST_THREADS=4
export PYTHONDONTWRITEBYTECODE=1
source tools/env.sh
d=benches/crypto/pq/mldsa4
taskset -c 16-19,48-51 bash "$d/build.sh" \
  7359bf3930c85c28691a6cb66c030142d4579356 \
  7d939717403371f056671eb36d98824b3862d63a "$p/build"
taskset -c 51 python3 "$d/inputs.py" "$p/inputs"
taskset -c 16 python3 "$d/measure.py" measure "$p/build" "$p/inputs" >"$p/measure.jsonl"
taskset -c 16 python3 "$d/measure.py" latency "$p/build" "$p/inputs" >"$p/time.jsonl"
taskset -c 16 python3 "$d/phases.py" "$p/build" "$p/inputs" >"$p/phases.jsonl"
```

The SHA-256 of `oracle.json` was
`143ca3e665828ba992e5dc0cdd35425aa49bc06452ed4e67e4c130f38dc2d912`.
It binds all 32 input digests and 16,000 expected verdicts. Every smaller
batch takes the first N original rows before sorting. The N100 phase input
had SHA-256 `ace380831a58879c8f2c137751b66ee0899bf6fd1ca3ccad66fe2f3354693f17`.

The table gives SHA-256 for each built module and its instrumented copy.
The latter tracks stack depth on the ordinary builds and phase callbacks
on the phase builds. Byte counts describe the original modules.

| Build | Bits | Revision | Bytes | Original SHA-256 | Instrumented SHA-256 |
| --- | ---: | --- | ---: | --- | --- |
| Scalar | 32 | control | 47834 | `d1314a8a64f269a5a135b1120ed71aeec331aafea0ab52115d57e4cffc99a3e3` | `70fc32da225557a081cd0272934b145fd15c768d00a6d9bf3ab9a5a2cf17e20e` |
| Scalar | 32 | candidate | 49066 | `ed359f32ace215c6b7868b8cc0fc73cee1cef2f3a0717e4c68ad5d5acb23eb24` | `6fec31b4798881d20a0ce160770ddcefb7f94a3d34de7226fde19558ec681f65` |
| SIMD | 32 | control | 62868 | `16d7e66d726be4a9628e6e054746c41af331aa293d1f35d1f878b17cb2052cfa` | `2b22742854f8db595a170a90e7be48fb521c143f72973beb26359da990bb3771` |
| SIMD | 32 | candidate | 73442 | `3e12006b4ae58273120c759d412e9e221634d000eaae5484f31cb98e35eb0de1` | `822d39cd8f5d6f258dbd453c74ef1d0eb764bcfc5519e0d5c3510794ad027193` |
| Scalar | 64 | control | 51767 | `93fd7a42dd782b00c6fdd778fdea94c71aaaf981df9ebd5b827776088ede987d` | `5d9ac0bbe52d965c3f68e295c2f6d2b5aa60a798ce5bbce241f3baf3c435ff2a` |
| Scalar | 64 | candidate | 52984 | `50e60fb3299afb6213c7c405fe70a2b9142f0d60737833bda1fb10c1bd0386e5` | `600f1d91ad395c2aedb4dcfa5fdbc23bc7c40ae0ec562c20f13ce572ab00aff1` |
| SIMD | 64 | control | 66779 | `ef4fdf634d31e0c3fcd1a5531a57559429f0e020b03f5bfba4d6bc77136d7db3` | `f17549be78d997b19bab572fc30b42fd4751249e59cd5ea11d4c7e1b88701568` |
| SIMD | 64 | candidate | 77594 | `6d0eccb5473c8d45d6ddb22790f22bb4aaa2547cc3af43e474a6ea9e60a05e5d` | `d1b4409b67fc3ca3fbb0bacad6526c77975ac534065dfcb9bb8d7b9662ad3211` |
| Phase | 32 | control | 64093 | `1cbe69a0d7fff9a1d3e8b566cad5430995f9bc76b5b102bb2905e251535bec30` | `9839f7326e32e87e79e65c5cb31f2d66c101f5ae6e9f86717334a5cdd91b4b2c` |
| Phase | 32 | candidate | 71799 | `640fecfd924816bdab91e5e9dbb09049b51d0b2aaead0b4bcd112beedd580717` | `ba527be101cda4a5a72e70d3ba2a14180e64e5670988d92b42c17e3243cf0c8f` |
| Phase | 64 | control | 67978 | `ff152dc944facc2d7cd2e598a04732d89533cf85241136ad27194051b58ef40c` | `1d37a647507c078cb70f7118dabf3685343f1dd872a421ff0f45d3f31ad9286c` |
| Phase | 64 | candidate | 76508 | `866f930f1c29787f8b1b086b816445834fb4fe1245d6a474f4ac247a905ddd5d` | `db10aac3d9632a20db95bb02c4c375d6290ee49d9c47c8f76b75976a284da5af` |

### Independent tests and limits

The root native suite qualified the clean candidate commit. Its 15
unit tests and compile-fail doctest passed, as did the native all-features
run. The [pair tests](../../../../cdk-rsx/crates/crypto/mldsa/src/tests.rs)
use independent RustCrypto signatures and exercise empty and long
messages, different contexts up to 255 bytes, a 256-byte context,
wrong keys, short and long signatures, malformed hints, norm failures,
errors in either lane, recovery and invalidation of prior preparation.
The existing ACVP vectors and forced sampler fallback tests also passed.

```bash
python3 tools/test.py run --task native:cdk-rsx-crypto-mldsa --jobs 1 \
  --build-jobs 4 --test-threads 4 --cargo-home "$CARGO_HOME" --output "$p/tests"
(cd cdk-rsx && cargo test --offline --locked --all-features -p cdk-rsx-crypto-mldsa)
```

The native suite result SHA-256 was
`3e644980e3c15a4455da65c3b8dec8af4f214a54c377160d258f9a5336dce2c9`.
For each Wasm target I also ran the default and all-features release
unit test binaries in Node. From the SDK directory build with
`cargo test -p cdk-rsx-crypto-mldsa --offline --locked --release --no-run --lib --target "$target" -Zbuild-std=std,panic_abort,test --message-format json`,
adding `--all-features` for the SIMD transform tests. Instantiate the
reported executable with no imports and call `main(0, 0)` on wasm32 or
`main(0, 0n)` on wasm64. All four returned zero. Default unit test
builds still use the SDK's SIMD flag for SHAKE. The separate scalar
measurements above disable SIMD throughout.

| Target | Default test SHA-256 | All-features test SHA-256 |
| --- | --- | --- |
| wasm32 | `406cc2ebef8125c186c0db95bd46358c882cbd14633cddc341db18c0dafd4770` | `801990d6c19de75da2146f1fa38290db1444b0c3197db3c41fe2c803b95b665f` |
| wasm64 | `dcabc113e9f3fbf3f99ddff5f2b35c021d3b2004450c09bee23c9849021a1f3e` | `e00028c382f66b4fb2ed7eac0c994c89cf536413624c4fa046ce051f92c23a09` |

The verifier handles only public data. This exercise did not change
signing, audit cryptographic security, run Miri, measure a browser or
test a deployment. Installed IC accounting requires a separate matched
build and run.
