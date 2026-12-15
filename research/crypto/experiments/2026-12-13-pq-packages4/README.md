# Installing post-quantum crates from staged SDK archives

13 December 2026 · Local release rehearsal

**Use the staged hash 0.1.1 for the new signature crates.** The checkout
already provided the public Keccak and SHAKE entry points. The registry's
immutable hash 0.1.0 did not. A path-based build could therefore succeed
while an external application failed to compile. We pinned every direct
consumer together, registered the five new packages in the CLI inventory
and exercised a [standalone consumer](../../../../tests/tools/pq-consumer/Cargo.toml)
with no path dependency, checkout includes or Cargo patches.

## Release order and limits

1. Preserve existing published dependency archives and checksums. Stage the
   matching BLAKE3 package and hash 0.1.1 before its dependents.
2. Stage batch, Ethereum and HPKE 0.1.1 with the exact new hash pin.
   Stage ML-DSA-44, SLH-DSA-SHAKE-128s, leanSPHINCS and leanXMSS 0.1.0.
   The XMSS SDK package verifies only. The [state experiment](../2026-12-13-pq-xmss4/README.md)
   and the leanVM verifier and prover remain private benchmark workspaces.
3. X-Wing 0.1.0 depends on ML-KEM 0.1.0 and the pinned X25519 implementation.
   Its KEM works independently of the hash version change. There is no
   production session protocol or validation claim.
4. Ship platform scratch with the next coordinated SDK version. The staged
   platform has the checkout's 0.1.3 version string. The public 0.1.3
   archive predates scratch and cannot be overwritten. Only applications
   using this helper need that platform change. The signature workspace
   APIs also accept storage supplied by the caller.

This is a private source rehearsal. Before a public release, assign the
SDK version, run the [previous-archive rehearsal](../../../../docs/building.md)
with the previous public manifest, and qualify the exact archives through the
[populated KEEP chain](../../../../docs/release-keep.md). Neither publication
nor the deployment gate ran here.

## Reproduce

Use the repository root with pinned Rust nightly-2026-10-15
`7df81381d027710708209f36b98d11b1c88f8d2e` and Node 24.22.3.

```bash
source tools/env.sh
export CARGO_BUILD_JOBS=4
p=$(mktemp -d /tmp/rsx-round4.XXXXXXXX)
python3 tests/tools/rehearse-packaged-sdk.py --output "$p/all" --all-packages \
  --stage-consumers tests/tools/pq-consumer \
  --stage-consumers tests/canisters/crypto-release-probe
bash tests/tools/pq-consumer/check.sh "$p/all"
python3 -B tests/tools/test-release-docs.py
```

The [stager](../../../../tests/tools/rehearse-packaged-sdk.py) packages and
verifies the entire workspace in isolation. It checks SDK package paths,
versions and checksums under the disposable directory registry. The second
consumer exercises dependency resolution for the previous crypto families.
Only the PQ consumer ran here. Its [driver](../../../../tests/tools/pq-consumer/check.sh)
uses the staged lock offline, turns the Wasm target feature off for the default
build and enables SIMD128 plus the package features for the second build.
Standalone platform builds use the pinned toolchain's `used_with_arg` gate.

The [fixture](../../../../tests/tools/pq-consumer/src/lib.rs) generates test
keys, verifies a signature and rejects a mutation, checks a mixed pair of
fresh keys, reborrows the cleared scratch, round-trips X-Wing and rejects
invalid hash-based records. On Wasm, Node first requires zero imports and
then executes the check. Valid signature vectors and independent reference
tests belong to the SDK and browser suites.

## Archive identities

All 67 SDK packages passed Cargo archive verification at unified revision
`b38ccfa0a8d9534b85a75eb44632032c23787ff3`, SDK tree
`c04f1ad3c68a7be6cc2bbe52d04f77f4b46c0f3a`. The source bundle SHA-256
was `df216f74c13ddcb35ac573f35f577f23b125126d5ebf168bfce3101a53792fbb`.
The release input receipt SHA-256 was
`96156666df6f8bb7f8b3e62f348f67e8515c3d3a9ec017cd84bb1e8b92be4892`.
The downstream lock SHA-256 was
`b48271df83d3ce215183475436cd314d76f0b508f18c07f3dfa7bfc47e47f0e2`.

The first 16 entries are the consumer's complete SDK dependency set.
The last three are the existing direct hash consumers updated in this round.

| Archive | Version | SHA-256 |
| --- | --- | --- |
| cdk-rsx-compat | 0.1.3 | `832ebef49a86ce4ed277fc814d9b0c909c60c1be32578f75effdeecae0a50b4a` |
| cdk-rsx-const-sha256 | 0.1.3 | `c9d003d1e61b828ce5a4cb28c01721bee430f4c483f2b4447e5051bbf3afc349` |
| cdk-rsx-crypto-blake3 | 1.8.7 | `a75c0c976e1dcfa602b6aed309290d9bb71ee0157390679bcce978085d94dff8` |
| cdk-rsx-crypto-curve25519-dalek | 4.1.3 | `36d117a91953ecb521a7bcf6297876cbd272a6539c375571aa34d526550328f9` |
| cdk-rsx-crypto-hash | 0.1.1 | `54a7636f02869f1106707bc87f6f3d890e8873c04e6232ccbfc40a9751126ba4` |
| cdk-rsx-crypto-lean-sphincs | 0.1.0 | `5ae9ac979e66d8f7d48371c6722b9e27e91e4c7f917e8ad97f7884b69863e657` |
| cdk-rsx-crypto-lean-xmss | 0.1.0 | `8ff8e7f4048fe4fec0d76e05521a272fd6f30f1e3191716e726445720b9c79fb` |
| cdk-rsx-crypto-mldsa | 0.1.0 | `45f10982f762dd205dc8ada15d471c980aca30f556801fd6fa95cc472f643ca5` |
| cdk-rsx-crypto-mlkem | 0.1.0 | `eb6af31b0127cb59fe95516007485cdb558a73854d2e53d76c7888d2568d70c5` |
| cdk-rsx-crypto-mlkem-portable | 0.5.0 | `447719a02ba9fd9e374cfd4a09e1d5284b0f18bd4823acb847cba303b059430a` |
| cdk-rsx-crypto-slhdsa | 0.1.0 | `c498666eea387c31e8329c7563300017cefe6fa624e59104a2ea0ce95f0042ff` |
| cdk-rsx-crypto-x25519-dalek | 2.0.1 | `ce2f97550772fb0d8fb12f3eb877c2289040609cd0e37bcfb5fc54c9c6abb1b0` |
| cdk-rsx-crypto-xwing | 0.1.0 | `f886a2ae1878831b911e40bc2a8936fc89b64dc5c5a7644e3ee0c2c055d4583c` |
| cdk-rsx-page-profile | 0.1.3 | `d04dd3329c3bdde72b4db5d8b9c1f4328dd614f46077d8c08c6e97b844b6f3db` |
| cdk-rsx-platform | 0.1.3 | `d2250b86f5275d2bb2167ae9246c7aef4c5b70379f50bcb1651635fddd64a001` |
| cdk-rsx-source-policy | 0.1.3 | `f7a8ce917e04b25a33da420705f1ead95846a73928a9c1ada2b9c72a361a0ca3` |
| cdk-rsx-crypto-batch | 0.1.1 | `f011abdf6107635bc157d481bcd90abe02e72237610223dc7cd25f5de0412a82` |
| cdk-rsx-crypto-ethereum | 0.1.1 | `0e453e679d5522cffbfc279dfea9b1f3a96fe49da4e0bec4c95186a5c6088f77` |
| cdk-rsx-crypto-hpke | 0.1.1 | `58a831cfda3307f3201bb92a4bb67089829106105f878c3ea6853e19a236cf10` |

## Downstream results

Both native runs and all four Wasm runs passed, including mixed-lane
verification through the packaged ML-DSA workspace. All 13 release
tooling tests passed. The [inventory check](../../../../tests/tools/test-release-docs.py)
guards the package list and exact hash pins. Successful private builds
do not establish security review or FIPS validation.

| Target | Features | Consumer Wasm SHA-256 |
| --- | --- | --- |
| wasm32 | Default | `29e40c95989b9ace35244b968bb52dc95081d0a2b58658fc0bc0c58266e7bcb2` |
| wasm64 | Default | `7fe26f97ea3b6f309e2c320cc599b5d8797fbb478b5c262cb04f6401177c5cfc` |
| wasm32 | SIMD | `613aa35099ddb7d576f5053bc636c1feb301704c7f80fc84d1e27613fcc3f9c7` |
| wasm64 | SIMD | `5c9da51a5046d067924ff6e87830386b1f7fe3c9ff22f56894ba915f4cebdd39` |
