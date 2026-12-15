# leanXMSS verification with scalar and paired Keccak

13 December 2026. All three [verification paths](../../../../cdk-rsx/crates/crypto/lean-xmss/README.md)
matched the pinned leanVM verdicts on 500 distinct valid records, 500
corresponding final-path failures and the upstream known-answer cases.
The generated population uses **pruned test keys with one real leaf
per key**. Each path still has 32 siblings. Upstream derives surrogate
nodes outside the selected range and binds that range into the key
derivation. A pruned key differs from the full-tree key for that seed. Upstream's separate
known answer uses a synthetic cache level with the selected subtree
computed from the seed. Neither population requires generating 2³² one-time keys.

The SDK verifies public inputs only. There is no signing API, persistent
state or duplicate-leaf detection. These results cover correctness on the
tested inputs. They do not establish security, signing safety, installed
canister costs or proof aggregation performance.

## Byte contract and verification work

The [fixture generator](../../../../benches/crypto/cases/src/lean_xmss/generate.sh)
compiles the unmodified upstream Keccak and leanXMSS libraries in a fresh
temporary directory. The host uses public deterministic seeds. It checks
each valid signature and a copy with the low bit of its last byte flipped
using upstream verification before writing any bytes for that row.

`distinct COUNT` writes 1–500 concatenated records to stdout, with no
header, padding or verdict field. `--invalid` selects the last-byte flip
for every row. Smaller counts give exact prefixes. Each record has 1,966
bytes in the following order.

| Offset | Bytes | Field |
| ---: | ---: | --- |
| 0 | 18 | Public root |
| 18 | 18 | Public parameter P |
| 36 | 36 | Message |
| 72 | 4 | Leaf index, little endian |
| 76 | 18 | Randomizer R |
| 94 | 1,296 | 72 WOTS+C values |
| 1,390 | 576 | 32 siblings, leaf first |

The hash input is `R || P || root || 00 || 1a || context || message || BE32(index)`
with context `leanXMSS:n18:h32:w4v72T147`. The first 18 bytes of Keccak-256
encode 72 two-bit digits, high bits first. A sum of 147 leaves exactly
`72 × 3 − 147 = 69` steps. A full record requires 112 Keccak-f permutations,
one for the digest, 69 for the chains, ten for the 1,336-byte leaf input
and 32 for the path.

Within one record, pairing steps 34 positions apart cannot couple steps
from the same chain because each chain occupies at most three consecutive
positions. This gives 34 paired and 44 scalar permutations. Across two
records with admissible codewords, the verifier pairs all 112 permutations
while keeping separate schedules and root comparisons. A length or
digit-sum failure in one lane leaves the other lane independently checked.
The last-byte failure still requires every hash.

## Checks and boundaries

- Native tests passed with and without `wasm-simd`. Both runs included the
  two opt-in tests. For 1,001 inputs (the two 500-row populations and the
  known answer), the [byte comparison](../../../../cdk-rsx/crates/crypto/lean-xmss/src/tests.rs)
  matched the upstream 32-byte digest, all digits, all 72 endpoints in
  each single-record mode, the leaf, every intermediate parent and the
  final verdict. The two-record API was checked by its per-lane verdicts.
- The nine upstream bit flips and two deliberately wrong sums all failed.
  The latter reach the expected root under a test-only bypass of the sum
  check. Separate schedule tests covered every split of a three-step chain
  across the midpoint.
- The [public API tests](../../../../cdk-rsx/crates/crypto/lean-xmss/tests/verify.rs)
  checked zero-length fields, short and trailing inputs, repeated tuples,
  all four verdict pairs for adjacent records, and distinct keys, messages,
  indices and signatures. The same tests ran in Node 24.22.3 on wasm32
  and wasm64 with SIMD128. LLVM 21.1.8 disassembly contained `v128.xor`
  on both targets. The probes embed fixtures and use no IC imports.
- The root harness rejected its first report because the test driver
  changed during the run. The rerun held sources fixed and passed all
  five default tests. The temporary workspace registration makes this a
  local check. The combined workspace owns clean-source qualification.

## Identity

Unified base `7d4e95842fb8fe7f3340d01ced449864a58f4e53`, initial fixture
`2f4f56cfadbd8fb8c9d9a9fcdd3cbddc43ce0bae`, implementation
`738e06454af1307e29b33ea9d74a8e469faf8fee` and test extension
`95764a0b7041a6fd9de99604e16eba4142082759`. The generator extension
reproduced both fixture files byte for byte. The compiler was
`rustc 1.101.0-nightly (7df81381d 2026-10-14)`. The SDK test workspace
temporarily registered this crate after leanSPHINCS with the same test
profile and added its local hash dependency to the lock.

The upstream [leanVM revision](https://github.com/leanEthereum/leanVM/tree/05d8a464e96ee79132fdfc3ca9323ea6b427f76f/crates/lean_xmss)
supplies the algorithm, independent oracle and known answers under the
[leanEthereum MIT license](../../../../cdk-rsx/crates/crypto/lean-xmss/LICENSE-leanVM).

| Git tree | Identity |
| --- | --- |
| Upstream lean_xmss | `144fb969bb2091111aec3d1315375df2d4029034` |
| Upstream keccak256 | `5cb777769aae4512045971c5e33461488c42a281` |
| SDK lean-xmss including tests | `576e48eea5d7fcd5a6c93f5dbee85ede8155efb8` |
| Benchmark generator | `4630578758589be193d6437d1eb88a1bce6cca05` |
| SDK hash | `ffcc387ca1562bc9b7ff82cd6e735d13125c8043` |
| SDK BLAKE3 | `8462d7b7347a587388064c40401053b13295ecb7` |

| Local input or probe | SHA-256 |
| --- | --- |
| SDK manifest | `bfb18da214a2b40e14cccb6fa1804d320e6a554df063778b8a000640662f0e8b` |
| SDK lock | `e7c7f2430a15b136de7b9336f040830b23ca1472238c0557a01f7b659c608325` |
| 500 valid | `5051dddcff7ff10c55b1bf30ae88ff5c730a62220929bd0b1733b6c38f1961ff` |
| 500 invalid | `b513fbf3f75421b36d4a9dcf2d0be2a9cc1404ebdb991edba92202e50a3354eb` |
| First 100 valid | `825ca90514199f41ce5b5a08111d897d71ceb8284146a2ecdc09d0ce8bf63a43` |
| First 100 invalid | `c3de84dd158c0318c7147b04e9f512880547a2fff584f11785e28920810ba3cd` |
| 1,001 upstream trace rows | `00624d361470d7ccdce9196f374f9311afc6a758874eb006a72df2144b01fcd3` |
| Standalone wasm32 test | `b144ad188cb2f7d55ebe99ccadcff34195918de4166590a962321f3d70cafb4c` |
| Standalone wasm64 test | `3f86eb9a76c3374668b95ef67a1cb43064c99beb141a6671e8ddf32431ff22ec` |

## Reproduce

From the repository root with the integrated workspace, prepared compiler,
offline dependencies and Node 24, run the following in Bash. Only the
checkout and temporary outputs belong under the fresh work directory.

```bash
set -eo pipefail
mkdir -p tmp
work=$(mktemp -d "$PWD/tmp/lean-xmss.XXXXXXXX")
export CARGO_TARGET_DIR="$work/target" TMPDIR="$work/temp"
source tools/env.sh
git clone https://github.com/leanEthereum/leanVM.git "$work/leanVM"
git -C "$work/leanVM" checkout --detach 05d8a464e96ee79132fdfc3ca9323ea6b427f76f
crate=cdk-rsx/crates/crypto/lean-xmss
gen=benches/crypto/cases/src/lean_xmss/generate.sh
python3 "$crate/tests/vectors/extract.py" "$work/leanVM"
export LEAN_XMSS_VALID="$work/valid.bin" LEAN_XMSS_INVALID="$work/invalid.bin"
export LEAN_XMSS_TRACE="$work/intermediate.bin"
"$gen" "$work/leanVM" distinct 500 > "$LEAN_XMSS_VALID"
"$gen" "$work/leanVM" distinct 500 --invalid > "$LEAN_XMSS_INVALID"
cat "$LEAN_XMSS_VALID" "$LEAN_XMSS_INVALID" "$crate/tests/vectors/known.kat" |
    "$gen" "$work/leanVM" trace > "$LEAN_XMSS_TRACE"
cargo test --manifest-path "$crate/Cargo.toml" --locked --offline -- --include-ignored
cargo test --manifest-path "$crate/Cargo.toml" --locked --offline --features wasm-simd -- --include-ignored
"$crate/tests/run-wasm.sh" "$LEAN_XMSS_VALID" "$LEAN_XMSS_INVALID"
```
