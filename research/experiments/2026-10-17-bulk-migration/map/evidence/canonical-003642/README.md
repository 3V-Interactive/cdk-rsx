# Preserved provisional ordinary-workload evidence

The tracked `shards/*.api.json.gz` files contain the exact original bytes of all
78 completed worker JSON records from `bench/results/2026-10-18-003642`.
[shard-archive.json](shard-archive.json) binds each original worker/output and
execution SHA256 to its compressed SHA256, byte lengths and archive path.
Compression uses gzip level9, mtime0 and no embedded filename. JSON is never
reserialized. The 121,239,136 original bytes occupy 18,181,277 compressed bytes.
Original JSON files, recovery journals and receipts were not changed.

These shards preserve the old 2,940-case / 8,820-sample workload. Its canonical
publication still failed because the inventory had not classified the new
HashMap/HashSet `extend_batch` declarations. Preserving completed worker records
does not repair that publication or cover the new APIs. The later successful
canonical run has its own catalog, artifacts and receipts.

The [research reader](../../compare_canonical_old_catalog.py) prefers an existing
original raw file. When it is absent, the reader loads its named gzip archive,
checks the compressed hash/length, decompresses it, then requires the exact
original execution hash/length before parsing. The execution/worker/model,
old-catalog, instruction, per-message and memory validators are unchanged.
`--archived-shards-only` exercises that same archive path while leaving existing
raws untouched. Both the absent-original control and corruption/decoded-identity
rejection controls are included. No journal is rewritten or used as a replacement
completed worker record.

The original comparison is immutable in [comparison/](comparison). Its exact
historical reader bytes are preserved as
[comparison/reader-source.py](comparison/reader-source.py), matching the original
reader hash. The updated archive-only replay is recorded separately under
`comparison-archive/`; matching output table hashes establish the same results
without an original worker JSON dependency. The [replay audit](archive-replay-audit.json)
confirms that all four output tables are byte-identical and all 78 worker inputs
came from the archives; the [new receipt](comparison-archive/summary.json) records
the full checks.

The raw source tarballs and Wasm/DID/inspect/memory binaries remain **local or
rebuild prerequisites, not tracked shard contents**. The 105 provisional artifact
files are hash-bound in [artifact-archive.json](artifact-archive.json) and were
also copied to main's corresponding ignored `artifacts/` directory before
worktree cleanup. The strict reader still requires the exact source archives
for both old runs and these secured artifact bytes. A fresh clone must restore
them or rebuild/reconstruct the exact frozen inputs and match every recorded
hash. Substituting the current SDK or a partial build is not valid. The old run's
445-input manifest describes provisional SDK `5f90975`; final SDK attribution
requires the parent's separate 26-Wasm equality proof.

With those prerequisites restored, run the updated reader with a new output
directory inside the Map research directory:

```sh
PYTHONDONTWRITEBYTECODE=1 python3 compare_canonical_old_catalog.py --archived-shards-only --output evidence/canonical-003642/replayed-comparison
```
