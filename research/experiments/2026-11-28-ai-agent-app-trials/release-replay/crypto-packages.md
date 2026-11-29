# SDK registry packages and optimized crypto dependencies

Wave 5 stopped at package selection when the signed registry requested
`cdk-rsx-crypto-curves`. The SDK's 15 crypto family crates and five support
crates had `publish = false`. The support crates are the Wasm tool, management,
management types, Candid, and its derive. The publication change removes those
flags, adds missing registry descriptions, and pins SDK dependencies that
previously supplied only a checkout path. The product workspace now has 61
package members. Test fixtures, benchmarks, and standalone comparators retain
their development roles. [Wave 5 registry case](../wave-5/xx8-signed-release-registry.md)

## Preserve optimized dependency sources

The family crates use dedicated Cargo package names for BLAKE3, Curve25519
Dalek, Ed25519 Dalek, X25519 Dalek, k256 and the portable ML-KEM backend.
Normal and build dependencies select exact versions in those packages. Rust
import names, optimized feature selections, vendored implementation sources,
upstream licenses and provenance are preserved. Both Ed25519 and X25519
explicitly bind the optimized Curve25519 package. Unmodified reference
dependencies remain available for differential tests.

Rechain and the Takt generator still select the same BLAKE3 1.8.7 source with
`pure`, `zeroize`, and `wasm32_simd`. For Heavy16, integration tests, and crypto
benchmarks, normalizing the renamed package IDs made the pre-change and
post-change dependency locks identical, including registry checksums. The
full workspace lock also includes the upstream forks' own development
dependencies. `is-terminal` was pinned to 0.4.17 to avoid the older dev-only
`rustix` build that failed pinned Rust's compiler attribute checks.
[Crypto package map](../../../../cdk-rsx/crates/crypto/README.md#registry-packages)

FIPS 203 SIMD polynomial, X25519 lane and k256 scalar recoding tests now run
from the packages that own those implementations. The BLAKE3 reference oracle
is test and benchmark source in the BLAKE3 archive. The original algorithms
and benchmark workloads stayed byte-identical. Existing family guidance
still identifies experimental algorithms and incomplete reviews.
[Crypto implementation status](../../../../cdk-rsx/crates/crypto/TODO.md)

## Reproduce the release rehearsal

Run the release stager from a clean release revision. It verifies all SDK
Cargo archives, compares optimized source and native build input bytes with
the tools bundle, and checks that a Git-free consumer resolves its locked
SDK dependencies to the staged archive checksums.

```sh
rsx_packages=$(mktemp -d /tmp/rsx-sdk-packages.XXXXXX)
python3 tests/tools/rehearse-packaged-sdk.py --output "$rsx_packages/run" \
  --all-packages --stage-consumers tests/canisters/crypto-release-probe \
  --stage-consumers tests/canisters/candid-probe \
  --stage-consumers tests/canisters/rrt-chat \
  --stage-consumers tests/canisters/quickstart
```

The release probe exercises the generated Wire client and optimized Ed25519
and BLAKE3 code on installed wasm64. Its README gives the exact build and
replay commands. Benchmark comparisons use the maintained `heavy16` and
`crypto` adapters, distinct Cargo targets and the same pinned PocketIC.
[Installed crypto fixture](../../../../tests/canisters/crypto-release-probe/README.md) ·
[Benchmark reproduction](../../../../docs/ci-benchmarks.md#reproduce-locally)

## Archive verification

The clean package rehearsal at `9c8d28be6a1e0cb709bf48c6decf0675d3629f68`
verified all 61 Cargo archives and staged four Git-free consumers. Cargo's
normalized manifests resolved Candid at 0.10.38, management types at 0.11.0,
and the six crypto backends at their own versions. The archive check matched
all packaged fork sources, C files, build scripts, licenses and provenance
against the SDK bundle. The largest archive was k256 at 1,061,233 bytes.

- SDK tree `8a50264885b7442de80639b88c792ba96d5da01a`.
- Tools archive SHA-256 `b73be1a5c774ab40be526b5ad8a112767d52e29245ca1d52d15f6aed4e2390a6`.
- SDK source manifest SHA-256 `c878e1a63c979698be3e30f6de4b9aacf04b819e0ef11e1b1203cad46ebcbd21`.
- Release input receipt SHA-256 `efac9d57f1bf820b907e0e52b1ce672d2f162cc6f7b66e8061be7d15d3821fff`.

The crypto probe selected 27 SDK archives. Lock checks matched the actual
curves, hash, BLAKE3, Curve25519 Dalek, Ed25519 Dalek and X25519 Dalek
archives. The generated client exercised prepared and four-lane SIMD Ed25519
with an independent RFC 8032 signature, changed message, weak key,
noncanonical scalar and short signature. Selected and portable BLAKE3 both
matched official vectors at 0 and 8,192 bytes. The installed code reported
SIMD degree four. The app lock SHA-256 was
`8031a11fa7a32123611d9e43041d0a49a3a83c0d2e707ad6be77f5a8955fd09b` and
prepared Wasm SHA-256 was
`cfbd513c7fcd4b09852b812ac999fc7608129ba19eabefff53297b7bf01f9a85`.

Quickstart selected 23 SDK archives and preserved all 33 seeded rows through
KEEP. Its original client made a fresh write. Prepared Wasm SHA-256 was
`f69004b3fa3371b73347cffc94a3887598e8004c612bc35a778769a5236704e7`.
Chat selected 30 SDK archives, built canonical wasm64 and passed all seven
native tests. Its SDK closure includes Rechain, Takt and the named BLAKE3
package.

The Candid consumer selected 27 SDK archives through a versioned alias and
passed all seven installed lifecycle checks. The cases included `raw_rand`,
mocked HTTPS transform, repeated KEEP, rollback after a restore trap, and
rejection while a physical callback stayed live. Its normal and trap Wasm
SHA-256 values were
`25fd96c42fd277d0dfd8124f8340a0763aa035e6974f7ba61df19e65f9d2efd3` and
`27639ceb25a62a4dcb7e055b14ef21ca7f420acf70a6aff9dfc1379f2bea5798`.

## Native and archive-local correctness

The 15 family crates passed 262 native tests using pinned Rust. Separately,
unpacked archives passed the relocated X25519 field tests, BLAKE3 reference
tests, k256 recoder tests, and ML-KEM polynomial tests under each of `simd128`
and `simd128-q15`. The BLAKE3 benchmark target also compiled. The first three
families ran three, two, and three archive-local tests respectively. Both
ML-KEM feature runs passed four tests each.

The new workspace test targets exposed two Ed25519 corpora that upstream
omitted from its archive. Follow-up `d699d48cba0f08509e5813e8afb72e7300694586`
packages all 128 signing and 914 validation vectors from the pinned upstream
source, with their provenance and the CCTV license. The tests embed the files
at compile time. The default, `batch,digest` and `batch,digest,hazmat` signing
and validation suites passed. Cargo verified the updated Ed25519 archive
and its named Curve25519 dependency. The Ed25519 archive measured 186,475
bytes and matched SHA-256
`1b4f39a121705f19b813e6112b86bde71c43168c2a297e2660a6d48fb4acac37` in the
focused follow-up. [Fixture provenance](../../../../cdk-rsx/crates/crypto/vendor/ed25519-dalek/VENDOR.md)
An unpacked copy of that archive used its own lock, with the named
Curve25519 dependency staged from a separate archive, and passed all 12
signing and validation tests under `batch,digest,hazmat`.

## Matched crypto benchmark

The matched runtime builds used clean unified revisions
`d1d1f9e9279007d8e3f9ba6e1761e2fee30f38bf` and
`c94d43a4d11d0f10e06be607cb426b82a18d83ee`, with SDK trees
`4d9f32d805fc1d4330c27876c209f7a498eedd4d` and
`8a50264885b7442de80639b88c792ba96d5da01a`. Rust was
`nightly-2026-10-15` at `7df81381d027710708209f36b98d11b1c88f8d2e` and C used
Clang 21.1.8. PocketIC 16.1.0 matched executable SHA-256
`6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6`.
The upstream release identifies IC source `e9e42a6dd74acb9049017863e944cd5799be5b2b`
separately from the locally measured executable.
[PocketIC release](https://github.com/dfinity/pocketic/releases/tag/16.1.0)

The maintained crypto adapter passed two matched N100 samples per case using
256-byte distinct valid inputs and fresh-message contexts. Workload SHA-256
was `c995f8072a75996e249f7fca1c1f1ff7b5f50c0eadc121bdd84a637d8d6a98e8`.
All eight rows matched replicated instructions, page-access instructions, and
heap capacity. Prepared Wasm decreased by 16 bytes from 3,825,007 to 3,824,991.

| Case | Replicated instructions per measured update, both builds |
| --- | ---: |
| SHA-256 optimized | 3,051,968 |
| BLAKE3 selected | 1,255,516 |
| ChaCha20-Poly1305 fresh-key seal | 3,934,606 |
| Ed25519 verification | 213,301,688 |

| Artifact identity | Baseline SHA-256 | Candidate SHA-256 |
| --- | --- | --- |
| Prepared crypto Wasm | `b08e449d842eebcd5010b21487b7bb1fb5cff27066b55b0a2adaa46dcc47b3aa` | `44a46e4756a3938ddca6b4efb63fc6a7e8ae092f5612e954d5a88af88eb0b351` |
| Canonical source closure | `31f4effc1117e4daefe517d3a33367fb0bc64b3c9c1ef7ec31f1c68d640593ae` | `8d776916feb67adc82d62a224456a34b23eccb390d57eaec5dc0c65ac3730273` |

## Matched Heavy16 benchmark

The same clean revisions and PocketIC binary ran the unchanged Heavy16
workload with SHA-256
`d86c2eb9066df365579dd8e593cf9d52bb05891fe2ba76c70302fb648abafe96`.
Both runs completed 594,000 steps and 19,200 workflows. The exact-work audit
and maintained comparison passed. Prepared Wasm grew by three bytes from
2,409,978 to 2,409,981.

| Audited metric | Both builds |
| --- | ---: |
| Replicated instructions | 96,001,752,503 |
| Page-access instructions | 47,787,360,000 |
| Wasm / stable capacity | 504,365,056 / 0 bytes |
| Simulated elapsed time / p95 workflow latency | 28,800 / 11,400 ms |
| Physical calls | 2,418 |

| Artifact identity | Baseline SHA-256 | Candidate SHA-256 |
| --- | --- | --- |
| Prepared Heavy16 Wasm | `467b2e4005e19750385a0afb270f3b51758813d41e87f72fbcd2fb464807fa4b` | `fd4caa6b9b840686264ac1afc1b9e3efe28ed15015f560c4684926b765353248` |
| Canonical source closure | `485f53c9bb1bfe32ddcf1494ac811361ca19243d68167ee06fbeb1759246e377` | `cb8de9357fb53e4a1c3ef70ad5e9e3d589d8db437ee2cd06dc9ebc34496bc15e` |
