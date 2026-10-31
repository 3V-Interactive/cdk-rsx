# Private 2D proximity evidence — 31 October 2026

[Qualified tables and scope](../../benchmarks/2026-10-31-private-proximity.md).
The [independent audit](review/actual-audit.json) and [final review](review/final-review.txt)
pass 40 primary stage populations, 96 probes per image and all 514 complete traces.
Actual IC OT and full-protocol costs remain blocked.

- [Cost summary](cost-summary.json), [CSV](costs.csv.gz), [primary raw results](selected-results/results.json.gz) and [raw rows](selected-results/rows.jsonl.gz).
- Full-frame and chosen-label proofs: [primary](selected-results/correctness.json.gz), [structural](counter-checks/correctness.json.gz), [native reference](native-reference.json.gz).
- Image receipts: [primary](selected-results/artifact.json), [structural](counter-checks/artifact.json); prepared Wasm and complete manifests are under `artifacts/`.
- [Native receipt](native-reference-receipt.json), [preserved binary](native/reference-binary.gz) and [binary mapping](native/binary-mapping.json).
- [Generated programs](source/generated/programs.rs), measured algorithm/fixture source under `source/measured/`, and exact host sources under `source/host/`.
- [All source hashes](all-source-hashes.json.gz), [all artifact hashes](all-artifact-hashes.json), [all trace-file hashes](all-trace-hashes.json.gz) and [stored-file index](file-index.json).

This is a **partial repository snapshot**. Full compressed results/CSV, all
probe bytes, receipts and review scripts are preserved. Representative captures
are included; most original traces, complete SDK/dependency source archives and
debug closure remain under `/srv/shared/code/newstack/playground/private-proximity-20261031/`.
Their exact paths and hashes are retained. Original absolute-path receipts are
unchanged; these copies do not claim that their original paths moved. Frozen
[LOS reference data](../2026-10-31-private-los/selected-results/results.json.gz)
remain separate and byte-identical. The report tool needs the complete original
raw directories; this compact snapshot alone is not an end-to-end replay kit.
