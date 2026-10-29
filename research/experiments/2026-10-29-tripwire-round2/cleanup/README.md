# Unused cache and worktree cleanup

Removed two inactive Cargo targets and 20 old linked worktrees (14 harness,
6 SDK). The immediate observed filesystem gain from the caches was
11,406,307,328 bytes (10.62 GiB). Later free-space snapshots include concurrent
experiment writes and are not a second estimate of freed bytes.

Kept the warm RRT target, current experiments, all raw benchmark/crypto evidence,
all unrelated live state and all uncertain worktrees. Verified 239 protected
file hashes, including unrelated dirty source, the PDF, recovered receipts,
Git settings and active experiment evidence. No main sparse settings changed.

Historical HEADs survive in local archive refs and a verified compact bundle;
materialized source archives and unique patches remain in
`playground/tripwire-round2-20261029/cleanup/archives/`. Their hashes and coverage
are retained in these receipts. They are local archives, not bundled by this
report. Worktree roots were verified before each operation; removed trees had
no live process/cwd/open-file/map references.

This changed no application code. [Final audit](final-audit.json),
[cache deletions](cache-deletions.json) and
[worktree removals](worktree-removals.json) preserve the exact scope.
