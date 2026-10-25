# Compact values, pooled outcomes and Reactor bodies: source composition

Candidate `623f8d6b` combines selected `8b239b71` with the approved compact-value
representation and exactly three body commits: `7e7f9601`, `584133b4` and
`44babe7b`. There is no source blocker in the composition. The final source tree
is frozen; this report is authored in a separate worktree. Execution of the
combined candidate belongs to the Reactor qualification lane.

All twelve changed production files match their reviewed origins. Five compact
SDK files are byte-identical to `8f88568c`; `retained/dynamic.rs` is identical to
`7e7f9601`; the IndirectMap implementation and two Reactor files are identical to
`44babe7b`. The three Takt files remain identical to `bb14d889`: only the removed
ValueSlot capacity arguments differ from selected `8b`, and the pooled
`Option<NativeMap<u32, StoredOutcome<D,E>>>` result field is preserved. The
companion JSON records all twelve production hashes and three test-file hashes.

The cherry-picks applied without conflicts. The automatic merge of
`retained_indirect.rs` preserves all seven `first()` assertions from `44b` and
the one approved `ValueSlot<LargeData>` capacity removal. The other Reactor and
byte-policy tests remain byte-identical to `44b`. Locked, offline metadata for
the materialized RRT workspace passes; this is not a preflight of a later SDK
benchmark workspace.

The policies affect separate representations. Compact ValueSlot selects the
concrete native payload extent or the ordinary Cell fallback, preserving the
conservative generic/custom backing and full previous large-slot acceptance.
Reactor uses the explicitly compiled 256-byte ByteSlot policy for bodies while
routes and identities retain the default 32-byte policy; widened private
Reactor records use the reviewed compact owning index. Both policies contribute
their actual selected shape to the saved contract. This is a fresh development
layout, with no claim that the old saved layout is accepted by KEEP.

Before adding the body commits, the compact/result-pool composition at
`2bc21f38` passed 54 tests in seven Takt integration binaries. The partial-join
test carries a 1 KiB fixed fallback and 60 KiB owning bytes through reopen,
declaration-ordered failure selection and budget-one reclamation. Other selected
tests cover typed migration, immutable snapshots, retries, durable addresses and
physical-handler lifetimes. The guard verified all 512 inputs unchanged. Total
wall time was 42.277 seconds; Cargo reported 42.00 seconds compilation. Exact
command, canonical compiler homes, both content-freshness flags and complete raw
output are archived in `eee6841c` under
`qualification/compact-result-pool-native-2026-10-19/`.

Those tests qualify the pre-body composition only. The unchanged compact SDK
gate and isolated body evidence remain separate evidence; their individual gains
are not added together. The earlier result-pool geometry calculation is source
arithmetic, not a compiled layout or combined IC measurement. No writer, e210,
TinyVec, held wire, mailbox-discard, head-discard, global-node or saved-request
experiment is included in this candidate.
