# Schnorr radix R2 evidence

See the [R2 measurement report](../../benchmarks/2026-10-26-schnorr-radix-r2.md).

Compact frozen evidence for the repeated-key and checkpoint campaign. No original run file is changed. This packet is a selected evidence archive, not a complete build-artifact archive.

Before/first/checkpoint-first summaries preserve all three exact signer contracts. Final selected runs retain compressed complete results, corpus/oracle/parameter/session receipts and representative complete raw calls. Explicit --screen runs retain summaries and pins, without copying all screen results or traces.

| Run | Population | Source | Wasm SHA256 |
| --- | --- | --- | --- |
| [history/before-distinct](history/before-distinct/summary.json) | distinct | `aba90cfae5d75fb0ee506575441bb0406c062b48` | `b8af80d6b67a3bf777d9b1b299edb21e9b884e80538b346a3fb2bf2d38ba3fad` |
| [history/first-distinct](history/first-distinct/summary.json) | distinct | `c5ecdd88e0735a4fc12a8b43d398095a80e8349c` | `4e12b471b5d57f736da477e5ac0b38f317f51a445d31e1838498c0944973c788` |
| [history/checkpoints-first-distinct](history/checkpoints-first-distinct/summary.json) | distinct | `c5ecdd88e0735a4fc12a8b43d398095a80e8349c` | `4e12b471b5d57f736da477e5ac0b38f317f51a445d31e1838498c0944973c788` |
| [history/before-ten-shared](history/before-ten-shared/summary.json) | ten-shared | `aba90cfae5d75fb0ee506575441bb0406c062b48` | `b8af80d6b67a3bf777d9b1b299edb21e9b884e80538b346a3fb2bf2d38ba3fad` |
| [history/first-ten-shared](history/first-ten-shared/summary.json) | ten-shared | `c5ecdd88e0735a4fc12a8b43d398095a80e8349c` | `4e12b471b5d57f736da477e5ac0b38f317f51a445d31e1838498c0944973c788` |
| [history/checkpoints-first-ten-shared](history/checkpoints-first-ten-shared/summary.json) | ten-shared | `c5ecdd88e0735a4fc12a8b43d398095a80e8349c` | `4e12b471b5d57f736da477e5ac0b38f317f51a445d31e1838498c0944973c788` |
| [history/before-ten-groups](history/before-ten-groups/summary.json) | ten-groups | `aba90cfae5d75fb0ee506575441bb0406c062b48` | `b8af80d6b67a3bf777d9b1b299edb21e9b884e80538b346a3fb2bf2d38ba3fad` |
| [history/first-ten-groups](history/first-ten-groups/summary.json) | ten-groups | `c5ecdd88e0735a4fc12a8b43d398095a80e8349c` | `4e12b471b5d57f736da477e5ac0b38f317f51a445d31e1838498c0944973c788` |
| [history/checkpoints-first-ten-groups](history/checkpoints-first-ten-groups/summary.json) | ten-groups | `c5ecdd88e0735a4fc12a8b43d398095a80e8349c` | `4e12b471b5d57f736da477e5ac0b38f317f51a445d31e1838498c0944973c788` |
| [history/checkpoints-second-distinct](history/checkpoints-second-distinct/summary.json) | distinct | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [history/checkpoints-second-ten-shared](history/checkpoints-second-ten-shared/summary.json) | ten-shared | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [history/checkpoints-second-ten-groups](history/checkpoints-second-ten-groups/summary.json) | ten-groups | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [history/unfused-distinct](history/unfused-distinct/summary.json) | distinct | `e8a6446142a51615be4f43fd0d9eb39211f7aae3` | `ada4e7cdbdd3ab878cef967d9b0e39bc6a102492e2694b49be2e711728fca428` |
| [history/unfused-ten-shared](history/unfused-ten-shared/summary.json) | ten-shared | `e8a6446142a51615be4f43fd0d9eb39211f7aae3` | `ada4e7cdbdd3ab878cef967d9b0e39bc6a102492e2694b49be2e711728fca428` |
| [history/unfused-ten-groups](history/unfused-ten-groups/summary.json) | ten-groups | `e8a6446142a51615be4f43fd0d9eb39211f7aae3` | `ada4e7cdbdd3ab878cef967d9b0e39bc6a102492e2694b49be2e711728fca428` |
| [screens/screen2-distinct-w5](screens/screen2-distinct-w5/summary.json) | distinct | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-distinct-w6](screens/screen2-distinct-w6/summary.json) | distinct | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-distinct-w7](screens/screen2-distinct-w7/summary.json) | distinct | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-distinct-w8](screens/screen2-distinct-w8/summary.json) | distinct | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-ten-groups-w5](screens/screen2-ten-groups-w5/summary.json) | ten-groups | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-ten-groups-w6](screens/screen2-ten-groups-w6/summary.json) | ten-groups | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-ten-groups-w7](screens/screen2-ten-groups-w7/summary.json) | ten-groups | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-ten-groups-w8](screens/screen2-ten-groups-w8/summary.json) | ten-groups | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-ten-shared-w5](screens/screen2-ten-shared-w5/summary.json) | ten-shared | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-ten-shared-w6](screens/screen2-ten-shared-w6/summary.json) | ten-shared | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-ten-shared-w7](screens/screen2-ten-shared-w7/summary.json) | ten-shared | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [screens/screen2-ten-shared-w8](screens/screen2-ten-shared-w8/summary.json) | ten-shared | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [final/distinct](final/distinct/summary.json) | distinct | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [final/ten-shared](final/ten-shared/summary.json) | ten-shared | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |
| [final/ten-groups](final/ten-groups/summary.json) | ten-groups | `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b` | `f26ff3234da27ddc1260fca4f0ef92cae4f415d6e47f4a1ef232c33d8e8e0aae` |

All records and coordinate hints arrive fresh in each measured call. Before/after corpus hashes must match exactly. The independent oracle retains all 201 original weighted terms. Original absolute paths inside JSON remain provenance; local retained paths are listed in [run-index.json](run-index.json).

Whole/body/page/filter/proof views overlap and are never subtracted. Host timings are local diagnostics. Retained profile charge ledgers and page completeness are checked separately from bounded physical stack capture: partial stacks remain partial. Nondebug artifacts do not gain source attribution through packaging. Reviews apply to their own recorded source identities and scope; this is not a formal cryptographic audit.

Large raw profile traces, binaries, computation catalogs and source/debug archives are intentionally excluded. Artifact output hash excerpts identify omitted outputs. This does not recreate a full artifact bundle.

Verify from this directory, without the original RAM workspace:

```sh
python3 verify.py
sha256sum -c SHA256SUMS
```

[index.json](index.json) lists exact stored bytes/hashes and original-source hashes for every copied/gzipped file. SHA256SUMS also covers the index. These checksum lists are not signatures.

The selected fused second artifact was built from `6ffe59de2acca1f6e1214e0c55d92a63da34ca7b`; restored source `a040b807d551eecf3b46e7802e78b6bd3cdb4bd0` has identical Rust/Cargo runtime sources in the [recorded comparison](validation/runtime-source-equivalence.json). Selected artifacts are nondebug, so this packet does not claim source-line profiles for them.

The additional [ordering qualification](ordering-qualification.json) retains [before](screens/order-before/summary.json) and [final](screens/order-final/summary.json) measurements with the same 100 record values permuted so the repeated signer appears at indices 0,10,...90. Its ordered transcript differs from the contiguous primary cohort; the two ordering runs share the exact separate [scattered corpus](corpora/ten-shared-scattered.json.gz).

Final selected gates are [host-final.log.gz](validation/host-final.log.gz) (28 host tests), [vendor-selected-lazy.log.gz](validation/vendor-selected-lazy.log.gz) (one test) and [vendor-selected-intern.log.gz](validation/vendor-selected-intern.log.gz) (three tests), with their [native test lockfile](validation/native-vendor-selected.Cargo.lock.gz). Earlier vendor/compile logs remain historical, including the initial workspace-exclusion failure; they are not substituted for these selected gates. Runtime equivalence is limited to the explicit Rust/Cargo pathspecs and does not claim unchanged documentation bytes.

The [final numeric/publication audit](reviews/final-numeric-review.json) records its exact retained scope, including raw-trace/proof/rejection/offchain checks and the final native/vendor/host gate counts. It is preserved verbatim with its own source and report identities.
