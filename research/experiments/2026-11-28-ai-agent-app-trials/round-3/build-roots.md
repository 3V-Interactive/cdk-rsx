# KEEP after changing Cargo build roots

The earlier remap-order fix makes repeated builds deterministic at the same
physical roots. This control changes the physical roots while holding the
application, SDK and ordered remap destinations fixed.
[Round 2 fix](../round-2/overview.md#keep-failure-and-builder-fix)

## What ran

The source pin was unified commit
`4c57b5943ff45130649d3e46429c7601939cbaa8`, SDK tree
`087b314d4f2d7a8b0a4a1b9f403a340497304803`. We copied the maintained
Quickstart source to one standalone crate with path dependencies on that SDK
archive. Both builds used the same lockfile, the pinned Rust compiler and
private copies of the same Cargo registry. Each build had a fresh Cargo home,
target and artifact directory. The two directory names had the same length.
[Maintained Quickstart](../../../../tests/canisters/quickstart/README.md)

The canonical receipts listed the same 1,599 source paths and digests. The
Wire descriptor was byte-identical. The ordered Rust flags differed only
in the physical paths remapped to `/build` and `/cargo`. The effective policy
inventory differed only in its `compiler/wasm64-unknown-unknown` entry.
The ABI compiler policy hashes the complete ordered flags.
[Compiler policy](../../../../cdk-rsx/crates/cdk-rsx-memory-abi/build.rs) ·
[Canonical builder](../../../../cdk-rsx/tools/build-app.py)

## Installed result

The maintained Quickstart driver used both verified wasm64 artifacts on the
round's pinned PocketIC 16.1.0 binary. Its two artifact arguments were filled
with the two checkout-source builds from this control. Same-artifact KEEP
preserved all 33 scores and accepted fresh writes. Cross-root KEEP failed
with `root catalog rejected` in both directions. Each rejected upgrade
preserved the original module hash, all scores and write access.
[Installed driver](../../../../tests/pocketic/packaged-quickstart.mjs)

| Artifact | Build A | Build B |
| --- | --- | --- |
| Compiler identity | `d827bf95d24c8828ecf4020b2ff1ac5c9a4f5f0ed5ba71c3ca6cf5c45b87e3ec` | `9336508a6dc1c5822497b28fe4359ceb0b3d602c4013d0dc03aca3ce7ee143c7` |
| Prepared Wasm SHA-256 | `af2065c1b56d6f4891c806638abe474011f0eee6aff8db1eb91df6485c373458` | `bc3adc8ad16d26c7428eddd26d0e6e93f8479ea27df1d7ace229823fe6c8141c` |

The common source inventory SHA-256 was
`8b15fe1572c38d70f6c625e7b11831c9868aee62cba1631fbd23627feea5fec7`.
The common Wire descriptor SHA-256 was
`ce729762ba3b89a06b22f5b33a8d6ce9f6460c633cce18184f3443a45f7e109f`.

An app team can use a fixed release-build environment while qualifying the
installed baseline. A release that promises KEEP across physical roots needs
a separately reviewed compiler-policy qualification and an installed test of
the intended artifact pair. [Compatibility qualification](../../../../docs/compatibility.md)
