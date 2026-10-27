# Schnorr radix R4 evidence

Compact selected evidence. The committed sibling R3 packet owns the original13 requests, proof/corpus qualification and prior controls. No raw RAM campaign is needed. R4 replay screens use fresh canisters with an excluded noop and zero prior queries; final query105/update100 qualification is separate.

[comparison.md](comparison.md) and [comparison.json](comparison.json) label every measured variant/source/module. Rejected candidates remain comparisons. Whole/body/page views overlap; no field timer or page fee is subtracted. Host elapsed times remain local diagnostics. Explicit vector backing is not peak memory.

[replay-index.json](replay-index.json) identifies retained native captures; [final-index.json](final-index.json) identifies complete final result sets and checkpoint Q/U/direct calls plus one representative rejection. Wire tar bundles are lossless and have per-member hashes. Review files are accepted only at explicit author-final hashes in [review-freezes.json](review-freezes.json); a provisional PASS is insufficient.

Extracted profiles retain complete charge/page ledgers and separate bounded stack completeness. Function names do not provide DWARF source lines. Large raw profile/origin-map captures, Wasm binaries and catalogs are omitted with recorded hashes. Source and review scope remain as recorded.

Verify from this qualification directory, with the committed R3 experiment as a sibling of the R4 experiment:

```sh
python3 verify.py
sha256sum -c SHA256SUMS
```

An alternative R3 location can be passed as `python3 verify.py --prior-r3 /path/to/2026-10-27-schnorr-radix-r3`. [index.json](index.json) records stored/original hashes. Checksums are not signatures. Root must force-add ignored `wire.tar.gz` files when staging, then verify the complete Git-index export.
