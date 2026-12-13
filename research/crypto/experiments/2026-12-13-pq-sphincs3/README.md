# Short Keccak rounds in leanSPHINCS verification

**Selection update.** The fully unrolled candidate below increased
installed IC instructions on both widths. The [installed comparison](../2026-12-13-pq-ic3/README.md)
selected a seven-round loop with paired rotations instead.

13 December 2026. **Estimated Wasm work for 100 distinct signatures fell
3.22% on wasm64 and 3.05% on wasm32.** The scoped verifier kept its
648-byte workspace and used 32 fewer bytes of linear stack. The standalone
module grew about 20 KiB and median Node time rose about 0.4% on both
widths. Installed updates, page charges and committed delta require
separate matched IC measurements.

## What changed

One valid signature needs 829 Keccak-f permutations. The
[paired verifier](../../../../cdk-rsx/crates/crypto/lean-sphincs/src/verify/paired.rs)
already pairs all 176 FORS and 600 WOTS+C steps. The other 53 cover the
message, three FORS compression blocks, three codewords, eighteen WOTS+C
compression blocks and 28 path edges. Pairing across records would help
only this remainder while requiring independent intermediate states and
handling divergent rejection points. This study kept one verdict per
call and did not add or measure a batch API.

The [paired short permutation](../../../../cdk-rsx/crates/crypto/hash/src/keccak/permutation.rs)
adds 44 bits to all ρ offsets in the first round of each pair and 20 in
the second. A common rotation commutes with the column parities and
one-bit rotation of θ, the permutation π and the bitwise operations of χ.
Rotating the first ι constant by 44 therefore leaves a rotated copy of
the ordinary first result. In the second ρ the two rotations sum to 64.
The second ι constant stays unchanged. All twelve pairs restore the
ordinary orientation and the two messages stay in separate 64-bit lanes.

The offsets 20, 28, 36 and 44 now give one identity and three whole-byte
rotations in each full round. WABT disassembly on both widths showed
607 executed pairs of SIMD shifts and 69 byte shuffles per prefix, down
from 630 shift pairs and up from 46 shuffles. Both versions executed 579
AND-NOTs. Expanding all rounds eliminates the loop and the 21 splat loads
of round constants. The final row truncation and both state wipes remain.
This schedule also applies to other short paired Keccak and SHAKE calls.

The scalar [Wasm prefix](../../../../cdk-rsx/crates/crypto/hash/src/keccak/sponge.rs)
uses ordinary rotates with three groups of seven between the first and
last two rounds. The fixed and paired verifiers now share the SDK's
short-input padding. Each pair of WOTS+C blocks reuses a layer's seed and
address prefix, changing only the chain, step and current node. Signing
still uses the same fixed paired API, counter search and erasure policy.

## Standalone results

Each total sums 100 separate calls to `scoped` in the
[workspace example](../../../../cdk-rsx/crates/crypto/lean-sphincs/examples/lean_workspace.rs).
The [distinct records](../../../../benches/crypto/cases/src/lean_sphincs/distinct.bin)
have 5,718 bytes each. A late rejection flips bit zero at offset 5,717.
An early rejection flips bit zero at offset 3,261. Every verdict matched.
All late rejections had the same totals as valid records.

| Width | Revision | Valid static-weight estimate | Early rejection estimate | Valid Wasmtime fuel | Maximum stack bytes |
| --- | --- | ---: | ---: | ---: | ---: |
| 64 | Control | 541,152,406 | 116,504,800 | 480,556,018 | 1,568 |
| 64 | Candidate | 523,735,762 | 113,644,000 | 464,764,970 | 1,536 |
| 32 | Control | 536,246,584 | 115,269,300 | 480,480,420 | 1,536 |
| 32 | Candidate | 519,890,276 | 112,566,900 | 464,912,512 | 1,504 |

The local-storage `control` export took 640 additional bytes of stack
on every version and width. Its N100 valid estimates were 541,227,506
and 523,810,862 on wasm64, 536,321,684 and 519,965,376 on wasm32.

In development screens of the single known answer on wasm64, unrolling
alone moved the estimate from 5,411,197 to 5,330,881. Adding the rotation
changed it to 5,285,097. The scalar prefix reached 5,240,317 and reusing
chain addresses reached 5,237,083. An alternative using a grouped full
scalar permutation and streaming the long root inputs reached 5,255,567
before the chain change. These intermediate screens used temporary edits
and only informed selection.

The [static estimator](../../../../benches/crypto/cases/src/keccak/estimate.rs)
adds the executed operator weights, function entries and bulk lengths.
The [earlier IC source review](../2026-12-13-pq-keccak2/README.md#ic-source-review)
identifies the matching function at IC revision
`49a94778d9aff90139cadc4f9c14b98b2aae42a4`. This run checked the standalone
catalog and function digest using the same PocketIC binary with SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The estimate excludes block prepayment, IC APIs and memory admissions.
No replica ran in this experiment.

### Host timing

Node 24.22.3 with `--no-liftoff` ran on logical CPU 30 of a shared AMD
Ryzen Threadripper PRO 3975WX. Each process instantiated both unmodified
modules, staged all 100 records once and warmed each version on that
cohort. Each process timed 31 samples per version with `performance.now()`,
alternating order. Each sample looped over the 100 record addresses with
one workspace and checked 100 acceptances. The figures are the medians of five process
medians and five nearest-rank p95s in milliseconds per 100 calls.

| Width | Control median / p95 | Candidate median / p95 |
| --- | ---: | ---: |
| 64 | 28.529 / 31.899 | 28.635 / 30.650 |
| 32 | 27.877 / 28.149 | 27.986 / 28.310 |

One wasm32 process measured 27.937 / 29.270 and 32.040 / 34.832.
Shared-host variation limits conclusions about latency.

## Checks and source identities

Native all-feature and no-default-feature runs each passed 61 tests and
two doctests. Both widths also passed the release hash and leanSPHINCS
unit tests and verification integration tests in Wasmtime 43.0.0.
The hash tests check every short length 0 through 80 against independent
Keccak and SHAKE output. Node ran both Wasm widths of the
[known-answer example](../../../../cdk-rsx/crates/crypto/lean-sphincs/examples/lean_sphincs_kat.rs)
and matched the public key and all signature bytes. An initial Node test
harness passed a Number to the wasm64 test binary's i64 argument and
stopped before the tests. Wasmtime ran the same modules with typed inputs.
Strict Clippy passed for leanSPHINCS. The hash crate required allowances
for existing `chunks_exact_to_as_chunks` and `manual_is_multiple_of` findings
outside Keccak. Formatting passed.

A separate Node differential compared all 648 workspace bytes after
each of 512 calls across both revisions and widths. Initialize once to
0xa5. For each distinct row flip bit zero at offsets 3,261, 5,717,
4,003 and 4,745 separately, then verify the original. For each of the
six [wrong-sum replacements](../../../../cdk-rsx/crates/crypto/lean-sphincs/tests/verify.rs)
verify the mutant and then the original known answer. The concatenated
workspace images had SHA-256
`ef8f48376022838ff6e00e018bf930291595e3c7369d07a2f03c90fb65208913`.
Input bytes and adjacent canaries stayed intact. These checks do not
establish side-channel resistance.

| Source | Control | Candidate |
| --- | --- | --- |
| Unified commit | `3f616c6422059e05eef9dd518101f0fe7043ce38` | `870fad0a23d8d99eb14fe67a23eb68cad96055e0` |
| SDK tree | `403f2c30bf8870655307a093b44fc59f5519ad1b` | `16d1a611097c6050a7a640e40476d522d701aa79` |
| Hash tree | `92d28d4ea90550e7d1ba1dfa3fd8eb59993900cb` | `0a55b01bdc8dcb9ca8da4a1dc461a737f050de2e` |
| leanSPHINCS tree | `09c5466c0df15f10e867ad73bfad92e7db333e18` | `82650b60912361a1afe9749e5c5c3e9242a74f30` |

Rustc `7df81381d027710708209f36b98d11b1c88f8d2e`, LLVM 23.1.3, thin LTO,
one codegen unit, SDK SIMD128 flags, source-built std and WABT 1.0.36.
SDK lock SHA-256
`13650003e95f46cabd9e29cd29b76923745d572dec931387ce412bfdc3b7ac1c`.
Distinct input SHA-256
`358a3f16f74e3307623e8974caa83a2e8cf466d78cb6b6014b90109d6e8b1b34`.
Absolute paths can change the probe hashes.

| Workspace module | Bytes | SHA-256 |
| --- | ---: | --- |
| Control wasm64 | 46,366 | `a8ea75604db575509a1b1013e43d93500edab28f139d416c9d2ac1328d663cd1` |
| Candidate wasm64 | 66,454 | `2a80da5da3c222d5b19f27d40bae98ff8f94a17feb7b599d4857a49b7f44c69a` |
| Control wasm32 | 42,623 | `eb15738d3de9da84ed83b9cd808a5306e6c03c44ce7e5fa9bc67216b0b4e4511` |
| Candidate wasm32 | 62,708 | `64e047d9cb52b67fdb3f478af4a689e5623a58077d5fa2aedb7fc87b6d131000` |

## Reproduce

From each revision with the pinned compiler, rust-src and populated
offline cache, use a fresh target and the SDK target configuration.

```bash
set -euo pipefail
mkdir -p tmp
export P=$(mktemp -d "$PWD/tmp/sphincs.XXXXXXXX")
export CARGO_TARGET_DIR="$P/target" TMPDIR="$P/temp"
source tools/env.sh
(
  cd cdk-rsx
  cargo metadata --format-version 1 --offline --locked >/dev/null
  crates=(-p cdk-rsx-crypto-hash -p cdk-rsx-crypto-lean-sphincs)
  for mode in --all-features --no-default-features; do
    cargo test --offline --locked "$mode" "${crates[@]}"
  done
  for bits in 64 32; do
    target="wasm$bits-unknown-unknown"
    opts=(--offline --locked --target "$target" --release --all-features)
    cargo build "${opts[@]}" -p cdk-rsx-crypto-lean-sphincs \
      -Zbuild-std=std,panic_abort --example lean_workspace --example lean_sphincs_kat
    cp "$CARGO_TARGET_DIR/$target/release/examples/lean_workspace.wasm" "$P/lean$bits.wasm"
    cargo test "${opts[@]}" "${crates[@]}" -Zbuild-std=std,panic_abort,test \
      --lib --test verify --no-run --message-format json > "$P/tests$bits.jsonl"
  done
)
```

Use the [workspace driver](../2026-12-13-scratch-crypto/README.md#qualification-and-reproduction)
with the lean example only. Replace the single input with the 100
consecutive 5,718-byte records, sum the fuel and set the workspace to
`row + 5718 + 9`. Fill the linear stack with 0xa5 on each call.
Check the returned stack pointer, maximum changed span, eight-byte
canaries and unchanged input. In the instrumented copy track the minimum
stack pointer as in the driver. Maximum span and depth agreed throughout
the measured cases. These observations exclude engine stack and give
no worst-case bound.

Build `meter` as in the [estimator setup](../../../../benches/crypto/cases/src/keccak/estimate.sh)
using the checked PocketIC binary above. Run it on each original
`lean$bits.wasm` file. Load the resulting `.wasm.meter` copy, reset its
exported mutable `cost` global to zero for each invocation, and sum that
global immediately after each successful return. Allow at least a billion
Wasmtime fuel units per metered call or disable fuel for this pass.
