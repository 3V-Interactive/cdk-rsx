# ML-DSA-44 verification and signing screen

On this native host, preparing one public key inside a call cut the median
for 100 distinct messages from 8.60 ms streaming to 3.11 ms prepared. For
100 different keys, streaming took 8.50 ms and preparation took 8.59 ms.
Screen streaming for fresh keys and preparation for repeated keys on the
installed target. Keep the upstream verifier available for both comparisons.
These are native diagnostics. They establish no IC crossover or deployment
qualification. The [installed comparison](../../benchmarks/2026-12-13-post-quantum.md)
adds paired matrix expansion and opt-in SIMD128 transforms.

## Scope and identities

- Unified base `d120b1bb73b371f18d64f4fc6f6ead2dde46ef7a`, implementation
  `08cf9ae8106c25cec675770900d60002183ddbbe`.
  [SDK package](../../../../cdk-rsx/crates/crypto/mldsa/) Git tree
  `8223706eb12c922c057d09286f25b65c2229164a` and
  [case module](../../../../benches/crypto/cases/src/mldsa.rs) Git blob
  `9effde491f0f999e2eaf2adec2feb2fa2beb019f`.
- Local test wiring added the SDK member and its test profile
  (`opt-level=2`, `debug=0`), a path dependency in the cases crate and
  `mod mldsa` / `out.extend(mldsa::cases())` before ML-KEM. Integration
  owns the final workspace, registry and locks. SHA-256 of the local SDK
  lock was `2e91500980cae927298ade8f96e39fee72a9e2cd132522e2e5b18e3fcb0e21e2`
  and the crypto bench lock was
  `35f601d2c41d1e1838ab91bdceb1ff7b3ca41d755385685ab77e5902e6621a8c`.
  The combined tracked wiring diff (`git diff --binary` at that commit)
  hashed to `a83efccee73696ebd91991674fbc1e806d245e1d21aba695997601e80de6b8bb`.
- Rust `1.101.0-nightly` at `7df81381d027710708209f36b98d11b1c88f8d2e`,
  LLVM 23.1.3. Native release test executable SHA-256
  `49191e153d8770340ae0148f6758660564214967f9c4271b4e5844ce30a8825c`.
- [Provenance](../../../../cdk-rsx/crates/crypto/mldsa/PROVENANCE.json)
  pins the unmodified registry sources and NIST files. The reviewed
  `fips204` 0.5.0 and test-only RustCrypto `ml-dsa` 0.1.3 archives include
  MIT and Apache-2.0 licenses. The extracted vectors retain the NIST notice.
  The normal dependency tree enables only ML-DSA-44 in `fips204`, has
  `rand_core` with no OS entropy source and uses `sha3` 0.10.9 with zeroization.

## Work and checks

All 15 IDs in `mldsa::cases()` take one grouped invocation per logical
batch, including warmup. These workloads use raw staged fixtures. They
exclude Wire ingress of actual signatures and use public deterministic
test entropy. Staging and all post-clock checks are separate from timing.

| Case IDs | Work per invocation |
| --- | --- |
| `mldsa44.keygen` | Generate N key pairs from 32-byte seeds. Compare all public and expanded secret bytes after timing. Message length is unused. |
| `mldsa44.sign.{hedged,deterministic}` | Sign N messages with staged signing keys, with explicit rnd or zero rnd. Check every byte against staged signatures already verified upstream. |
| `mldsa44.verify.{fresh,one-key,mixed-keys,early}.{upstream,stream,prepared}` | Verify each signature separately and retain every verdict. Charge adjacent key comparison, import, any preparation, scratch initialization and checks of each signature in the timed body. |

Use `distinct` for the primary populations. At N100, `fresh` uses 100 keys,
`one-key` and `early` each use one key, and `mixed-keys` alternates runs of
three and one for 50 keys. Each has 100 distinct claims. Repeated input
duplicates the tuple as a control. Invalid verification flips a challenge
bit to force the full equation, except `early` sets the first hint endpoint
above 80. Mixed inputs invalidate odd indices. Signing and keygen reject
non-valid patterns. Context is the byte string `rsx/mldsa44`.
A valid call has no prior-call preparation or verdict cache. Post-checks
consume the retained outputs. The expected keys and signatures in setup
come from the same pinned backend. Independent correctness evidence comes
from the separate ACVP and RustCrypto tests.

The default verifier delegates to `fips204`. The two local public-data
paths share decomposition, hints, response bounds, transforms and
challenge packing. Streaming generates each matrix entry into a single
1,024-byte polynomial. Preparation retains 16 entries, four transformed
public polynomials and a 64-byte public-key digest for 20,544 bytes per
active key. Both reuse 8,192 bytes of explicit workspace, including the
streaming polynomial. No primitive heap allocation is required. These
layout sizes exclude compiler frames, hash state, input/output storage
and allocator bookkeeping. The signing backend uses fixed temporaries,
wipes keys on drop and limits rejection sampling to 814 attempts. The
[API guide](../../../../cdk-rsx/crates/crypto/mldsa/README.md) records
secret-copy limits and the seed-only checked secret import policy.

## Native results

AMD Ryzen Threadripper PRO 3975WX, Linux x86-64, one test worker on a
shared host, no affinity pinning. Each sample used a newly staged fixture. The valid 32-byte workloads used seeds 1 through the
sample count, matched across implementations. Samples timed only
`Operation::run` and checked all outputs afterwards. The table reports
the confirmation run, using nearest-rank percentiles and throughput
from total measured time. The complete process peaked at 24,048 KiB RSS
(Linux child resource usage), including fixtures and the test harness.

| Operation | N | Samples | Median ms per call | p95 ms per call | Operations/s |
| --- | ---: | ---: | ---: | ---: | ---: |
| Keygen | 100 | 32 | 13.572 | 13.789 | 7,383 |
| Hedged sign | 1 | 512 | 0.260 | 0.846 | 2,865 |
| Deterministic sign | 1 | 512 | 0.276 | 0.874 | 2,842 |
| Fresh upstream | 100 | 32 | 10.176 | 10.274 | 9,815 |
| Fresh stream | 100 | 32 | 8.499 | 8.530 | 11,771 |
| Fresh prepared | 100 | 32 | 8.592 | 8.968 | 11,582 |
| One key upstream | 100 | 32 | 10.431 | 12.034 | 9,415 |
| One key stream | 100 | 32 | 8.599 | 9.152 | 11,384 |
| One key prepared | 100 | 32 | 3.106 | 3.204 | 32,278 |
| Mixed keys upstream | 100 | 32 | 10.415 | 10.901 | 9,584 |
| Mixed keys stream | 100 | 32 | 8.679 | 8.857 | 11,501 |
| Mixed keys prepared | 100 | 32 | 5.934 | 6.209 | 16,746 |

In the first run the stream/prepared medians were 8.711/8.747 ms fresh,
8.555/3.110 ms with one key and 8.624/5.912 ms with mixed keys. Fresh
preparation showed a small regression in both runs. The difference is
too small to infer a reliable performance advantage on another target.
Both signing distributions include the complete rejection loop, without
instrumenting or exporting private per-signature attempt counts.

## Correctness and reproduction

Nine native crate tests passed, including a run via the root test harness.
Temporary integration edits meant that its report marked the source as
unchanged during the run but ineligible for clean-source qualification.
NIST ACVP keyGen case 1 checks both
keys, and external pure sigGen cases 6 and 182 check the complete
deterministic and hedged signature bytes. Independent RustCrypto signing
and verification cover 12 message lengths through 8,192 bytes with
contexts through 255 bytes. Negative tests cover lengths, key binding,
message/context changes, noncanonical hint lists and padding, both
strict norm boundaries and valid reuse immediately after failure.
The arithmetic tests compare negacyclic schoolbook products and exhaust
all residues for each hint value. Two adapter tests exercise the complete
ID set, valid/invalid/mixed and repeated/distinct fixtures, warmup and
missing-output rejection. Clippy passed for the crate with warnings denied.

The same standalone release Rust unit suites ran in Node v24.22.3 with
no Wasm imports and returned status 0. Their SHA-256 values were
`876e5cb35f230eee5a3d0cf88d98ce345873276fef3e34ee768d33d0caadbf2b`
(wasm32) and
`de16eab7b1a62e50954d24b3817214a26c9ff9df546bc75d63fba884dc4c4f8b`
(wasm64). These are unit test binaries, distinct from canonical canister
artifacts.

Run from the repository root with resolved workspace integration, a
prepared Cargo home, the pinned toolchain and a fresh private target.

```sh
export CARGO_TARGET_DIR="$PWD/tmp/mldsa-target" TMPDIR="$PWD/tmp/mldsa-temp"
source tools/env.sh
cargo test --manifest-path cdk-rsx/Cargo.toml --locked --offline -p cdk-rsx-crypto-mldsa
cargo clippy --manifest-path cdk-rsx/Cargo.toml --locked --offline -p cdk-rsx-crypto-mldsa --all-targets -- -D warnings
cargo test --manifest-path benches/crypto/Cargo.toml --locked --offline -p cdk-rsx-crypto-bench-cases --lib mldsa::
cargo test --manifest-path benches/crypto/Cargo.toml --locked --offline -p cdk-rsx-crypto-bench-cases --release --lib mldsa::tests::native_latency -- --ignored --nocapture --test-threads=1
for width in 32 64; do
    target="wasm${width}-unknown-unknown"
    cargo test --manifest-path cdk-rsx/Cargo.toml --locked --offline --lib \
      -p cdk-rsx-crypto-mldsa --release --no-run -Zbuild-std=std,panic_abort,test --target "$target"
    node - "$width" "$CARGO_TARGET_DIR/$target"/release/build/cdk-rsx-crypto-mldsa/*/out/*.wasm <<'JS'
const mod = new WebAssembly.Module(require('node:fs').readFileSync(process.argv[3]));
if (WebAssembly.Module.imports(mod).length) throw Error('unexpected imports');
const instance = new WebAssembly.Instance(mod, {});
process.exitCode = instance.exports.main(0, process.argv[2] === '64' ? 0n : 0);
JS
done
```

## Next measurements and SIMD

For installed comparisons use the [crypto harness](../../../../benches/crypto/README.md).
Profile `expand_entry` (SHAKE128 and rejection), `sample_challenge`,
`ntt`, `inverse_product`, Montgomery reduction, row products, hint
decomposition and packing with matching debug origins. Count setup, whole
updates, body, page charges and failures separately. The integration owner
handles PocketIC, live OpenSSL traffic, matched instruction profiles and the
batch sweep. A browser, installed IC targets, peak stack, allocation
instrumentation and a compiled secret-path review remain outside this
screen.

No SIMD implementation was selected. ML-DSA uses q = 8,380,417. Its
canonical products need up to 46 bits and the biased four-column
accumulator is below 5q², requiring up to 49 bits. A candidate can widen
pairs of unsigned 32-bit lanes into 64-bit products before adding. It
must preserve the low-word cancellation and final canonical subtraction,
and handle short butterfly stages without tail omissions. The ML-KEM Q15
path cannot represent these residues. Independent SHAKE streams could
also pair matrix entries if each handles its own rejected samples and
squeeze position. Compare full signature workloads after differential
testing, including packing, masking, tails and any extra scratch.
