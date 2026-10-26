# Schnorr radix certificate evidence

Frozen 26 October 2026 evidence for the [measurement report](../../benchmarks/2026-10-26-schnorr-radix.md) and [runner contract](../../../bench/radix.md). No original run file was changed. This packet contains a complete result JSON plus selected raw evidence; it is not a complete build-artifact archive.

The final run passed all 42 cells (b8/16/32, t128/160, W2..W8), with three primary/selected trials and 95 independent host proof-byte checks. Selected query W6 and update W7 use b16/t128 and a 1,026-byte proof. The complete 100-record update is 47,015,059 instructions versus 57,207,852 for the matched aggregate control. The fresh second canister received no query and accepted the identical independently produced update packet at the same cost.

| Pin | Identity |
| --- | --- |
| Newstack source | `aba90cfae5d75fb0ee506575441bb0406c062b48` |
| Installed canonical Wasm SHA256 | `b8af80d6b67a3bf777d9b1b299edb21e9b884e80538b346a3fb2bf2d38ba3fad` |
| SDK | `33f54b62b46a6693ff6e193a752e052eaa124884` |
| PocketIC 16.1.0 SHA256 | `6a9a75ad9b4551d2b0f4a0d954ffb8bd5bbd0ebc44ac00290679b06ad0b2f8e6` |

Read [final/summary.json](final/summary.json), [complete results](final/results.json.gz), [oracle](final/proof-oracle.json), [offchain receipt](final/offchain-direct-update.json), [artifact receipt](final/artifact.json) and [build/source/output pins](pins/artifact-output-index.json). The [session receipt](final/session/receipt.json), [shutdown](final/session/shutdown.json) and [owned binary removal](final/session/closed-binary-removal.json) preserve server ownership and closure. The complete public corpus and actual query population are retained as compressed JSON.

[Profiles](final/profiles.json.gz), [query source attribution](final/source-query.json.gz) and [update source attribution](final/source-update.json.gz) retain the selected diagnostic pairs. Their complete charge ledgers reconcile and page/origin details are complete; **bounded physical stack capture is partial**. Symbolized block-boundary locations do not establish complete call stacks or assign prepaid blocks to individual source lines. Source coverage is 554/600 queried points for the query and 500/540 for the update. Whole/body/page/filter/proof views overlap; no costs are subtracted. Host elapsed times remain local diagnostics. The certificate is an experimental Fiat–Shamir adaptation, not a formal cryptographic audit or unconditional challenge-width security claim.

Five unprofiled raw traces are retained under `final/traces/`: baseline, filter, final selected query, final selected update and the offchain update. The selected query/update request/reply bytes and offchain request/reply bytes are in `final/wire/`; both update requests must be byte-identical. The remaining screen traces, two large raw profile traces, Wasm binaries, source/debug archives and computation catalog are omitted. Original absolute paths inside JSON remain frozen provenance; the package links and index describe local retained files.

[Native validation](validation/native-clean.log.gz) contains 58 batch, 33 canister and 62 secp256k1 passes (153 total). [Host validation](validation/host-final.log) contains 18 passes captured during packaging. The build and final run logs are retained beside them. Reviews in `review/` are copied verbatim and apply to their own stated source hashes and times; an earlier file named `final-source-review.md` is not a fresh review of the final campaign commit. The independent [query page-fee experiment](../2026-10-26-query-write-fees/README.md) is preserved separately.

Earlier immutable summary/identity receipts are retained under [matrix-first](history/matrix-first/summary.json), [matrix-horner](history/matrix-horner/summary.json) and [matrix-streamed](history/matrix-streamed/summary.json). They preserve the initial reconstruction, selected scalar-Horner improvement and rejected streamed query producer. They are not reinterpreted as measurements of the final artifact.

The [earlier carry-failure log](validation/native-second-carry-failure.log.gz) preserves the three failing native tests discovered before the signed-window carry fix. The initial source review records that finding; the final native log above records the corrected implementation.

Verify without the original RAM workspace:

```sh
python3 verify.py
sha256sum -c SHA256SUMS
```

`index.json` lists every payload's exact byte count, stored SHA256 and original-source SHA256. The verifier checks the stored files, decompresses gzip copies to check original bytes, reconciles retained profile charge ledgers and checks offchain packet identity. `SHA256SUMS` also covers `index.json`. Neither checksum file is a signature.
