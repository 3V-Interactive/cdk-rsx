# SLH-DSA signing and paired hash-chain work

13 December 2026. **Pure SLH-DSA-SHAKE-128s matched every applicable
key generation and external signing sample in the pinned NIST projection.**
Pairing full leanSPHINCS chains cut the median time for the standalone
wasm32 signing check by 15.2%. The two schemes have different byte
contracts and security assumptions. The figures here cover client work.
The [earlier IC profiles](../2026-12-13-pq-ic/README.md#profile-and-optimization-decisions)
informed the choice of chains. Installed instructions, heap charges and
end-to-end costs require separate qualification.

## SLH-DSA-SHAKE-128s

The [SLH-DSA crate](../../../../cdk-rsx/crates/crypto/slhdsa/README.md)
uses the pinned `fips205` 0.5.0 with only `slh-dsa-shake-128s`. Its default
SDK build remains verification-only. The opt-in `signing` feature takes
48 independent uniform bytes for key generation. For hedged signing the
adapter permits one fallible 16-byte request. Deterministic signing uses
PK.seed and makes no request. Import verifies the expected public half
and recomputes the top XMSS root. SK.prf never contributes to that root,
so authenticated secret storage remains essential.

[Key and signature tests](../../../../cdk-rsx/crates/crypto/slhdsa/tests/sign.rs)
covered all ten key pairs, seven deterministic signatures and seven hedged
signatures in the applicable NIST groups. The [vector provenance](../../../../cdk-rsx/crates/crypto/slhdsa/README.md#source-and-verification)
includes projection hashes and the exact fields retained. Both independent
SDK verification paths checked every byte-matched signature. All 14
external pure verification verdicts agreed with the pinned control. Other
tests covered malformed imports, empty messages, wrong context, length 256,
altered signatures and the distinction between zero randomness and PK.seed.

OpenSSL 3.6.5 independently verified and reproduced all 14 signing samples,
including the exact additional randomness. Run the following in a fresh
temporary directory per case, with only the published test data. Hex-decode
`message` and `signature` to files. For `sk.der`, hex-decode
`3052020100300b060960864801650304031a0440` followed by the case's sk.
For `pk.der`, use `3030300b060960864801650304031a032100` followed by pk.
Set `context` and `rnd` to the case's hex context and additionalRandomness,
using an empty string for an absent field. Never apply these test options
to application keys.

```bash
options=(-rawin -in message)
if [[ -n "$context" ]]; then options+=(-pkeyopt "hexcontext-string:$context"); fi
mode=deterministic:1
if [[ -n "$rnd" ]]; then mode="hextest-entropy:$rnd"; fi
openssl pkeyutl "${options[@]}" -pubin -inkey pk.der -verify -sigfile signature
openssl pkeyutl "${options[@]}" -inkey sk.der -sign -pkeyopt "$mode" -out actual
cmp signature actual
```

| Native operation | Completed | Median ms | p95 ms |
| --- | ---: | ---: | ---: |
| Generate key from 48 bytes | 14 | 268.290 | 327.115 |
| Deterministic signing | 7 | 2,003.406 | 2,178.480 |
| Hedged signing | 7 | 2,005.187 | 2,053.336 |

One thread on logical CPU 19 of a shared Linux x86-64 AMD Ryzen Threadripper
PRO 3975WX, SDK test-profile libraries at optimization level 2 with assertions,
nearest-rank quantiles. The p95 is the maximum at these sizes. Alternate the
cases from the two sigGen groups in order, starting with 214 then 526.
Generate each key from sk's first 48 bytes and sign the supplied message
and context once. Measure each operation with `Instant` and consume the
result with `black_box`. Decode before timing and check both key encodings,
full signature and both local verifiers outside the intervals. These tiny
samples cannot rank signing modes. A separate native thin-LTO build was
stopped during compilation of the hash dependency and supplied no timings.

## leanSPHINCS tree generation

The [pinned leanVM algorithm](../../../../cdk-rsx/crates/crypto/lean-sphincs/README.md)
still tries randomizers and counters in order. It retains the experimental
340,000-distinct-message limit across every copy of a key. Each of the 1,024
kept leaves and 64 lower leaves in a cold sign needs 36 complete chains.
The new Wasm path takes adjacent starts from one ordered SHAKE stream and
advances both through all 15 steps. That replaces 587,520 scalar chain
permutations with 293,760 pairs. Partial openings still use the scalar
implementation. Both block inputs and full digests are wiped, alongside
the existing secret stream and prepared tree. The 37,008-byte caller
scratch is unchanged. The two 58-byte blocks, two 32-byte digests, hash
state, compiler copies and stack frames are additional.

| Standalone wasm32 check | Bytes | Median ms | p95 ms | Wasmtime fuel |
| --- | ---: | ---: | ---: | ---: |
| Scalar tree | 61,745 | 260.060 | 262.456 | 6,769,591,044 |
| Paired tree | 64,817 | 220.502 | 221.573 | 4,517,346,892 |

Both builds enabled `wasm-simd` and `+simd128` on the same hash revision.
The [known-answer example](../../../../cdk-rsx/crates/crypto/lean-sphincs/examples/lean_sphincs_kat.rs)
checks the full public key and signature against leanVM, verifies the
signature and drops the tree inside `sign_kat`. This is a repeated public
fixture with fresh preparation every time. Node 24.22.3 ran with
`--no-liftoff` on CPU 19. Warm each instance once with `verify_kat` and
`sign_kat`, then time 21 calls per module with `performance.now()`,
alternating order each round. Require every result to be 1. The earlier
five-call pilot varied substantially between trials. Wasmtime 51.0.0
metered the exports separately with fuel enabled. The verification-only
export used 46,764,164 fuel in both builds.

## Streaming the verification schedule

Both paired verifiers advance runs of independent chain steps, retaining
one counter per chain. The second cursor starts halfway through the work.
If a chain straddles the split, this cursor consumes its first steps before
the first cursor visits it. Each run ends when either chain changes. The
half-width always exceeds a chain's maximum of 15, so a pair cannot select
one chain twice. SLH-DSA handles one leftover step for odd lengths. The
leanSPHINCS checked sum fixes its split at 100. Differential tests covered
all 481 SLH-DSA checksums in clustered and scattered layouts, and all 16
possible leanSPHINCS splits through one full chain.

This removes local schedules of 525 and 200 bytes respectively. Node
storage remains 560 and 648 bytes. These are source-level arrays, with
no claim about total stack or dirty heap savings. Wasmtime fuel for 14
SLH-DSA sigGen checks fell from 209,800,443 to 209,181,956. For all 100
[distinct leanSPHINCS records](../../../../benches/crypto/cases/src/lean_sphincs/distinct.bin)
it fell from 569,192,461 to 567,470,007. The import-free wasm32 probe
processed the original records sequentially, with one verdict per record,
no verdict cache and no Wire handling. Thirty-one alternating Node trials
showed no clear latency improvement. Using SDK streaming SHAKE for SLH-DSA
root compression instead of RustCrypto reduced fuel further to 208,586,623
but added 2,037 bytes to the probe without a clear latency gain. That extra
change was left out. Fuel and Node wall time do not predict IC charges.

## Source and reproduction

The unified base was `7d4e95842fb8fe7f3340d01ced449864a58f4e53`, SDK tree
`b69cb34b3b818f946834c9adb585e4d17c0f0ee3`. These local commits predate
integration with any subsequent hash work.

| Stage | Unified commit | SDK Git tree |
| --- | --- | --- |
| SLH signing and lean scalar control | `0d0384ee8da7a16a280890b452e79ecb68a64d7a` | `9decbf996cbc388bacaf287405cf343f24039888` |
| Paired lean tree and verifier control | `4af242d2af70ffc041886b9b9c005c856a7b87c1` | `58e10fd2188840b8048b9a09a75bc6b42e6f714c` |
| Paired verifier runs | `40df798bf90d9b114a2f32eb0486b546a05c025c` | `9a7f140a4b401f9344ea8139051656ca8ecb80b6` |

The SDK hash tree was `ffcc387ca1562bc9b7ff82cd6e735d13125c8043` and
the local BLAKE3 tree `8462d7b7347a587388064c40401053b13295ecb7`.
The SDK manifest SHA-256 was
`47d5bd485de85c2ff5711b696514296aacc62abda6c024db21d095f998380fc9`.
A private Cargo lock copied the SDK resolution and added the existing
zeroize version to SLH-DSA. Its SHA-256 was
`105e857e5ef242134174e14ebf4d900e81d7eee31673c2f1450f4467d192f8ef`.
The standalone verification and signing probe's smaller lock hashed to
`73b27b178dbd463cce88710c28417b49f0774dff82cf8a84e6658632e3c67059`.
Rust nightly 2026-10-15 was `7df81381d027710708209f36b98d11b1c88f8d2e`.
The standalone Wasm builds used thin LTO, one codegen unit, SIMD128 and
a source-built standard library.

| wasm32 diagnostic | SHA-256 |
| --- | --- |
| Scalar tree example | `2ec42cfe3e14976c93e5d9ddf6443337e8289267e659c92843e337bc093a9316` |
| Paired tree example | `bc59e96cf2c5a9e5970dfb25932120beb37b0ad23c41ccbebb6f00d457ec42eb` |
| Original verifier schedules | `04d18ee5dc8eb45bb98925e2237308fb41ba5f468088e539f01eb6de86647dc7` |
| Streaming verifier runs | `d0b629d8966ac973822b1515c98ab552fc837a367e0bb33bbfcbed5394b101ae` |

At the last revision, separate Node checks on **both wasm32 and wasm64**
with no module imports reproduced all 14 SLH-DSA signing cases including
both key encodings, and verified each on both SDK paths. They also
reproduced all 100 distinct leanSPHINCS keys and complete signatures
from the [upstream generator](../../../../benches/crypto/cases/src/lean_sphincs/generate.rs)
and checked every paired verdict. The distinct file SHA-256 was
`358a3f16f74e3307623e8974caa83a2e8cf466d78cb6b6014b90109d6e8b1b34`.
Use the recorded test seed formula and one reusable signing scratch.
For SLH-DSA derive the seed from sk as in the native loop. The probes
used only public test bytes. These checks do not establish peak stack,
erasure of compiler-generated copies, constant-time behavior or FIPS
validation. leanSPHINCS searches remain variable-time.

From each revision at the repository root, with the pinned compiler,
rust-src and dependencies prepared, isolate the lock and target as follows.

```bash
set -eu
mkdir -p tmp
run=$(mktemp -d "$PWD/tmp/hash-sign.XXXXXXXX")
export CARGO_TARGET_DIR="$run/target" TMPDIR="$run/temp"
source tools/env.sh
cp cdk-rsx/Cargo.lock "$run/Cargo.lock"
args=(--manifest-path cdk-rsx/Cargo.toml --offline --config "resolver.lockfile-path='$run/Cargo.lock'")
cargo metadata "${args[@]}" --format-version 1 >/dev/null
crates=(-p cdk-rsx-crypto-slhdsa -p cdk-rsx-crypto-lean-sphincs)
cargo test "${args[@]}" --locked "${crates[@]}"
cargo test "${args[@]}" --locked "${crates[@]}" --all-features
cargo build "${args[@]}" --locked --release -p cdk-rsx-crypto-lean-sphincs \
  --target wasm32-unknown-unknown -Zbuild-std=std,panic_abort \
  --config 'target.wasm32-unknown-unknown.rustflags=["-Ctarget-feature=+simd128"]' \
  --example lean_sphincs_kat --features wasm-simd
```

The example is under `$CARGO_TARGET_DIR/wasm32-unknown-unknown/release/examples`.
On the final code, 12 default tests and 17 all-feature tests passed.
Formatting and all-target, all-feature crate-only Clippy passed.
