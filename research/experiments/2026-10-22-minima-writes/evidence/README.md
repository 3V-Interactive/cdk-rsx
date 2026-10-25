# Compact write-round evidence

Status: **PASS**. Selected compiled source: `2512e70ea26cf466d612e3302151fc38eafeec0d`.

[minima-writes-2026-10-22.tar.xz](minima-writes-2026-10-22.tar.xz) contains **24,082,156 bytes**,
**11,359 stored members**, **2,547 derived traces** and
**69,511 execution records**. Execution records include setup,
failed, partial and discarded diagnostic captures; this is not a qualification
denominator. The qualified matrices remain the separate 156 write and 426 existing
cases in the [study](../README.md).

Archive SHA-256:

```text
742efd151ac26e43c58576dd31965dd15ec9526fe22803004b2f313b967cb1bf
```

The packet preserves this round's matched baseline with 156 cases and selected Main v3
with 156 write and 426 existing cases, the complete intermediate Main v2 cohorts,
initial C's 426 cases and write capture that failed after 131 rows, the original
failed baseline capture, the retry of 144 cases, and native/build/source/selection
history. Prepared Wasms, canonical
manifests, replies, runtime/session/shutdown receipts, source capsules/patches,
comparisons, reviewers and the actual tools are included. Failed cohorts retain
their failed status. Old qualified controls are
[referenced by exact hashes](../reused-controls.json), without copying their raw
corpus into this archive.

[Members](members.json) records each stored path, byte count and hash.
[Omissions](omissions.json) pins the original gzip traces and large omitted
raw/debug/source wrappers and server binaries at their ignored original paths.
Every trace's gzip/raw hashes and sizes were checked against its capture receipt.
Derived traces omit only the top-level `modules` map and retain every other parsed
JSON value, including physical attempts, discarded costs and runtime ledgers.
This verifies stored evidence; it does not provide complete raw-auditor,
symbol/source or compiler/server environment reconstruction.

The [writer receipt](verification.json) records a complete independent stream
check after writing. The separate
[stored-byte verifier](../tools/packaging/verify-evidence.py) also passed all
11,359 members against that inventory and archive hash. From the repository root:

```sh
python3 -B research/experiments/2026-10-22-minima-writes/tools/packaging/verify-evidence.py research/experiments/2026-10-22-minima-writes/evidence
```

[SHA256SUMS](SHA256SUMS) covers the archive and its sidecar files. Archive report
snapshots were captured before packet verification finished; the living study's
publication status may be updated afterward.
