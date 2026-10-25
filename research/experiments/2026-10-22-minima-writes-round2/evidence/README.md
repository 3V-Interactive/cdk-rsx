# Preserved write-round evidence

The [archive](minima-writes-round2-2026-10-22.tar.xz) holds the selected
`6ad75439` artifacts and complete capture/review records, the rejected `5f53f02f`
intermediate and preliminary screen, and the fresh matched SlotArena baseline.
The [plan](plan.json), [member index](members.json) and
[verification](verification.json) define its exact contents and checksums.
[Omissions](omissions.json) records every intentionally unstored wrapper/server.
The [independent stored-member review](../reviews/evidence-review.json) also
checks the published archive and reviewed report/audit members.

This is recorded evidence, not a standalone compiler or benchmark distribution.
Installed Wasm, manifests, Wire descriptors, raw accounting, source capsules,
actual generation tools and review/native logs are preserved. Raw/debug/source
build wrappers and PocketIC executables are pinned but omitted. Derived traces
remove only repeated top-level module blobs; original gzip/raw hashes remain,
with every other parsed value checked. The predecessor packet is referenced by
hash rather than duplicated. These omissions limit what can be replayed from
this archive alone.

`verify-evidence.py` streams stored members and checks their exact bytes without
extracting or executing them. `SHA256SUMS` checks the packet and supporting
files. The stored-member check does not rerun the compiler, PocketIC, or raw
qualification tools. The earlier source/runtime/raw audits remain separately
pinned evidence of those checks.

[Matched tables](../writes/functions.csv), [existing controls](../existing426/coverage.md)
and [review summaries](../reviews) stay outside the archive for navigation.
Current usage belongs in [Minima](../../../../docs/minima.md).
