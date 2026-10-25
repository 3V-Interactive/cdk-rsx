# Compact evidence

The archive is **71,161,484 bytes (67.865 MiB)** in two standard split parts. It retains all saved study results, business replies, per-function comparisons, execution data, profiles, lifecycle snapshots, receipts, reviews, candidate notes/patches and cheap prepared artifacts. The [index](packet-index.json), [contents and omissions](contents.json) and [member hashes](members.SHA256SUMS) describe the captured bytes.

The 3,296 derived traces preserve every JSON value except top-level `modules` instrumentation/origin maps. Their 83,834 execution records include intermediate and failed attempts; this count is not a benchmark total. The [projection tool](project-traces.py) checks original gzip/raw hashes against receipts and verifies equality of every retained JSON value after serialization. The member check verifies persisted bytes. Fifteen untouched raw snapshots are also retained.

Full module maps, original raw traces, source/debug wrappers and large raw/DWARF Wasms remain in gitignored playground at the exact paths, sizes and hashes in the omission inventory. Re-symbolization and original raw-auditor rechecks require those inputs and matching external artifacts. Original artifact SHA lists include omitted files. This packet does **not** provide full raw/source reconstruction, unchanged absolute-path auditor replay or an offline runner environment.

From this directory:

```sh
sha256sum -c SHA256SUMS
python3 verify.py .
```

The [verifier](verify.py) checks every part and concatenation hash, streams every retained tar member through SHA/path/size checks, and checks hardlink targets. It does not rerun IC workloads or establish the missing original-module/source checks. Add `--sample-out NEW_DIRECTORY` for bounded extraction; the recorded sample is about 5.2 MB. The sealed [verification receipt](verification.json) records these checks.

For an ordinary complete extraction into an empty directory:

```sh
cat minima-all-2026-10-22.tar.xz.part-* | tar -xJf - -C NEW_DIRECTORY
```

`repository/` preserves captured repository-relative paths; `derived-traces/` contains the compact trace projections and their original-hash index. Extracting the whole packet needs considerably more space than its compressed size because repeated JSON values compress well. The verifier needs no complete extraction.

Historical canonical paper, dd and matched-micro controls are outside the new-study projection count and are referenced through the [original paper packet](../../2026-10-21-minima-paper-collections/evidence/minima-papers-2026-10-21.tar.xz), [accepted first-batch index](../../2026-10-21-minima-optimization/evidence/accepted-minima-only.json) and [frozen trial index](../../2026-10-21-minima-optimization/evidence/matrix-14.json). Their archive hashes are pinned in `contents.json`; their payloads are not duplicated. Qualified historical RRT Heavy controls are reused through exact installed/raw module-equality proofs; no fresh Heavy workload is implied.

Actual runner replay additionally requires the externally pinned PocketIC 16.1.0 executable and lock-installed `@dfinity/pic` 0.16.1 environment documented in the retained host capsule. File-integrity verification uses Python 3, `cat` and `xz` and needs neither runtime dependency.

The [independent packet review](independent-ic-review.json) is a post-seal sidecar; it is separate from the archived qualification receipts and archive-integrity check.
