# Pinned leanSPHINCS client and direct verification screen

13 December 2026. Package C exercised [leanSPHINCS](../../../../cdk-rsx/crates/crypto/lean-sphincs/README.md)
from [leanVM 05d8a464e96ee79132fdfc3ca9323ea6b427f76f](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/lean_sphincs).
Keep this experimental scheme separate from SLH-DSA. A caller must rotate the
key before exceeding **340,000 distinct messages** across all copies and
devices. No counter is persisted by this stateless primitive. The
[installed comparison](../../benchmarks/2026-12-13-post-quantum.md)
covers paired verification, SLH-DSA and proof aggregation.

**Client result.** For 21 distinct 36-byte messages signed by one key,
preparing the top tree once reduced the median per-signature time from
258.38 ms to 31.85 ms. Building the key and dropping its tree took 224.16 ms
at the median. Keep the prepared borrow for a series of signatures when
37,008 bytes of private scratch are available. Key rotation and secret
lifetime still belong to the caller.

## Native results

AMD Ryzen Threadripper PRO 3975WX, Linux x86-64, a shared host with other
builds running, one measurement thread, pinned Rust nightly 2026-10-15
(`7df81381d027710708209f36b98d11b1c88f8d2e`). The
[client screen](../../../../benches/crypto/cases/src/lean_sphincs/client.rs)
uses the crypto benchmark's test profile, optimization level 2 with
overflow checks and assertions. Each cell reports nearest-rank median and
p95, then completed operations per elapsed second. Cold signing includes
tree generation and erasure. The prepared row excludes preparation. The
output buffer and scratch are allocated before timing. Every complete output
is checked against the pinned upstream bytes after timing.

| Operation | N | Before median / p95 (ms) | Before ops/s | Final median / p95 (ms) | Final ops/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| Public key and tree drop | 21 | 257.03 / 260.42 | 3.88 | 224.16 / 233.43 | 4.44 |
| Cold sign | 21 | 294.21 / 297.10 | 3.40 | 258.38 / 266.59 | 3.86 |
| Prepared sign | 21 | 35.26 / 37.12 | 28.31 | 31.85 / 33.87 | 31.11 |
| SDK Keccak verification | 100 | 0.361 / 0.377 | 2,742 | 0.352 / 0.369 | 2,801 |
| Fixed-block verification | 100 | 0.322 / 0.339 | 3,054 | 0.322 / 0.341 | 3,056 |

The signer initially staged every secret hash in a wiped rate block. The
final version loads each 58-byte chain or FORS input directly into wiped
permutation lanes. It also zeroizes rejected randomizer candidates and
uses fixed-size chunk borrows. These results compare complete revisions.
Native verification alternated both paths on the same 100 distinct keys
and messages. The small change in fixed verification p95 is within the
variation of rerunning this screen. Compare both paths in the same installed
artifact before selecting an IC default. No verdict is cached.

The verifier borrows the 5,646-byte signature and reuses 648 bytes for
sixteen roots or thirty-six chain endpoints. The signer retains 2,048
18-byte slots and eight surrogate nodes. It builds lower trees using one
pending left child per level. Neither primitive allocates. The caller
buffers exclude frames, secret and public key objects and hash state.
A separate invocation of the same final native test executable reached
12,644 KiB Linux child high-water RSS including process and harness overhead,
two scratch buffers, inputs and outputs. This does not isolate peak stack
use. Unit tests check scratch erasure on ordinary prepared-key drop.
Compiler copies, aborts, timing of the PRF-derived randomizer search and
the absence of an independent cryptographic review remain risks.

## Work and searches

These are algorithm counts derived from the source and confirmed search
inputs, separate from timings and IC instructions. One successful check
performs 812 Keccak-256 hashes, 829 permutations. One digest, 179 FORS
permutations, three codeword hashes, 600 chain steps, 18 permutations for
the three WOTS+C public keys and 28 path steps all contribute. The first
bad counter stops after 181 permutations. A final path mutation still
does all 829.

| Signing work | Permutations |
| --- | ---: |
| Key derivation and top tree, 1,024 leaves at 551 each, 1,023 parents, eight ancestor hashes and two surrogate squeeze blocks | 565,258 |
| FORS secrets, leaves, parents and root compression | 34,931 |
| Two lower trees, 32 WOTS+C leaves and 31 parents each | 35,326 |
| Three WOTS+C openings including secret expansion | 1,035 |
| Initial PRF | 1 |
| Message digest and three encoding searches | One per attempt |

The [upstream generator](../../../../benches/crypto/cases/src/lean_sphincs/generate.rs)
can report the actual number of trials. It reconstructs the PRF start from
the public test seed and subtracts the low 32 bits modulo 2^32 from the
selected randomizer. At most 2^32 − 1 increments are possible. Each stored
big-endian WOTS+C counter contributes its value plus one. For the 21-message
cohort the randomizer median / p95 was 180 / 872 and the three codeword
searches together took 5,330 / 9,611 attempts. For the separate 100-key
cohort the values were 190 / 783 and 5,009 / 10,806. No cycle or instruction
cost is inferred from these counts.

## Interoperability and staging

Seven crate tests passed, including the upstream known answer, all 15
single-bit mutations, six otherwise valid openings with digit sum 339 or
341, exact length rejection, scratch reuse after failure, deterministic
re-signing, secret-step differentials and tree erasure. Both cold and
prepared outputs matched upstream on all 21 client records. The
[operation fixture](../../../../benches/crypto/cases/src/lean_sphincs/mod.rs)
tested all verdicts across 100 valid, 100 invalid and 100 alternating rows
per adapter. The independent generator checked both corruptions and
confirmed the early mutant fails at the first sum test for all 100 records.

Use size 36 for `lean-sphincs.verify`, `lean-sphincs.verify.fixed` and
`lean-sphincs.verify.early`. Each runs one complete group per batch, checks
every verdict and rejects requests for more distinct records than the
fixture contains. Distinct uses a fixed prefix of 1–100 records. Repeated
uses row zero 1–500 times. The harness seed does not alter this corpus.
The first two cases flip the final path byte for invalid rows. The last
flips the low bit of the first counter. Mixed rows alternate from valid.
The 5,718-byte records contain a 36-byte key, 36-byte message and 5,646-byte
signature with no header. The benchmark stages them separately. Its
compact request cannot establish full Wire ingress costs.

The standalone Wasm example ran both verification paths, late corruption,
truncation, public key generation, signing and full byte comparison in
Chrome 159.0.8154.58 on wasm32 and Node 24.22.3 on wasm32 and wasm64.
The first headless Chrome launch exceeded the local Unix socket path limit.
A shorter temporary path fixed it. Installed IC qualification, canonical
module size, whole updates, page charges, actual ingress, profiling and
comparison with aggregate proofs belong to the integration run. No
browser throughput, installed-canister or crossover claim follows here.

## Source and artifacts

The unified base was `d120b1bb73b371f18d64f4fc6f6ead2dde46ef7a`.
The verification implementation was `fda1507c06ce3591997e3143927536605a71091d`,
the signing control `73b8b01404b6d4ba25a3f8426dafa32f46defc02` and the
measured final code `d7d4a6b8cd3f9bce6d4617a0209502959796c8db`.
The subsequent generator-only trial reporting reproduced both files
byte for byte. The upstream implementation and vectors use the
[leanEthereum MIT permission](../../../../cdk-rsx/crates/crypto/lean-sphincs/LICENSE-leanVM).
The local implementation uses the SDK hash API with RustCrypto
`sha3 0.10.9`, `keccak 0.1.6` and `zeroize 1.9.1`.

| Git tree | Identity |
| --- | --- |
| Upstream lean_sphincs | `b6e9c58f28f1b04026ceed34e65c698b43535418` |
| Upstream keccak256 | `5cb777769aae4512045971c5e33461488c42a281` |
| Local family | `79ce08a76481062b18b59d4759202283b3d646a2` |
| Measured fixture | `8891baf8169fb76d365ba8368beaf12046cb4b12` |
| SDK hash | `ab88c69ea30e89eec577be65bd0bc9da335c8130` |
| SDK BLAKE3 | `8462d7b7347a587388064c40401053b13295ecb7` |

For isolation the measurement checkout temporarily added just this SDK
workspace member after HPKE, the cases path dependency and the module and
registry entry after HPKE. Cargo resolved those local changes offline.
The integration owner maintains shared registration and lockfiles.

| File in the isolated build | SHA-256 |
| --- | --- |
| SDK manifest | `9fc66c28a7c39d961ccb67b2157e482f4abefe321d1f2576ae071ea60a11fb2d` |
| SDK lock | `5c9d9134bc3509f1459a365d0fa39a69e525bf5f50a589b3a039889a3391804a` |
| Benchmark lock | `0856fbb7df1ad384cab6ad6e92eb460c45c2475ae6e894fb1f3243bfed325b1a` |
| Cases manifest | `ed1e0b2a60cd281ed74cd73048a9ca5e60344d0fed3f9830f9d95f250c74ba3f` |
| Cases registry | `8a1c0f68d739642e081b3bdb39883ff56b9e6823ff57b9d065ab954f5b9b9b72` |
| 100 distinct records | `358a3f16f74e3307623e8974caa83a2e8cf466d78cb6b6014b90109d6e8b1b34` |
| One-key 21 records | `452bbc56321b0470b972cd08b2f78cc9dbba5a590c5b7facb47bd37e4a044852` |
| Native client control test executable | `76e350c945ac454ccd25afdfd57b5e370a822f26c1a11d63df1016f7f83cdc15` |
| Native client final test executable | `c802a7e8874c28fa8e61d4ffd9a38c9d4648f326efd0046d30f7d75b714ee522` |
| Standalone wasm32 example, 55,920 B | `a1052fd9edad485956d8ee98b1b74c74476e302721f86507433f6ddf3b3b229f` |
| Standalone wasm64 example, 60,672 B | `046d94e296582e032c27463af60833121272f1f8ae58053551fb0efae3ae5547` |

## Reproduce

From the repository root with the integrated manifests and a populated
cache, use a fresh target and temporary directory.

```bash
mkdir -p tmp
work=$(mktemp -d "$PWD/tmp/lean.XXXXXXXX")
export CARGO_TARGET_DIR="$work/target" TMPDIR="$work/temp"
source tools/env.sh
git clone https://github.com/leanEthereum/leanVM.git "$work/leanVM"
git -C "$work/leanVM" checkout --detach 05d8a464e96ee79132fdfc3ca9323ea6b427f76f
cases=benches/crypto/cases/src/lean_sphincs
"$cases/generate.sh" "$work/leanVM" distinct 100 --counts > "$work/distinct.bin" 2> "$work/distinct.csv"
cmp "$work/distinct.bin" "$cases/distinct.bin"
export LEAN_SPHINCS_ONE_KEY="$work/one-key.bin"
"$cases/generate.sh" "$work/leanVM" one-key 21 --counts > "$LEAN_SPHINCS_ONE_KEY" 2> "$work/one-key.csv"
cargo test --manifest-path cdk-rsx/Cargo.toml --locked --offline -p cdk-rsx-crypto-lean-sphincs
cargo test --manifest-path benches/crypto/Cargo.toml --locked --offline --lib -p cdk-rsx-crypto-bench-cases lean_sphincs -- --include-ignored --test-threads=1 --nocapture
for target in wasm32-unknown-unknown wasm64-unknown-unknown; do
    flags=()
    if [[ $target == wasm64* ]]; then flags=(-Zbuild-std=std,panic_abort); fi
    cargo build --manifest-path cdk-rsx/Cargo.toml --locked --offline --release -p cdk-rsx-crypto-lean-sphincs --target "$target" --example lean_sphincs_kat "${flags[@]}"
    file="$CARGO_TARGET_DIR/$target/release/examples/lean_sphincs_kat.wasm"
    node -e 'const bytes = require("node:fs").readFileSync(process.argv[1])
      const e = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
      if (e.verify_kat() !== 1 || e.sign_kat() !== 1) process.exit(1)' "$file"
done
```

For the browser check, load the wasm32 example as an inline base64 byte
array in a local document, instantiate it synchronously with no imports and
require both exports to return 1, as in the Node checks above.
