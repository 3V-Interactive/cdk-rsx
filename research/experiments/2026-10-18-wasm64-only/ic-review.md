# Independent IC review

Read-only review of the wasm64-only changes from `2b283f1`: no correctness
blocker found. No SDK edits or builds were performed by this reviewer.

The platform retains the qualified 64-bit anchor words, 6-GiB address limit,
logical-length/complement/physical-bound checks, stable64 offsets and bounded
retained capabilities. The transformer specializes the former wasm64 branches:
its IC signatures, passive-data replay and bootstrap guard before runtime reset
are unchanged. Required memory/profile checks and rejection of start functions
remain. Rust platform/system crates reject other Wasm architectures; native
tools and tests remain available. The 32-bit compressed collection links are
unchanged persisted layout choices, not a supported wasm32 target.

The 23 focused native tests pass, including the byte-identical qualified
wasm64 transformer fixture, startup ordering, memory32 rejection and IC
signatures. Removed positive wasm32 tests do not remove the corresponding
wasm64 guard/profile coverage. The full check log independently totals 1,509
passed test executions across 275 groups, zero failures and three ignored;
the log and input-inventory hashes match its receipt.

The fresh [application packet](bench-and-ic/apps/report.json) passes with ten
actual memory64 artifacts. Independently verified 383 source hashes, 41 artifact
hash entries, the pinned PocketIC 16 server and driver/source hashes, and actual
memory declarations with the 6-GiB maximum. The recorded 161 queries, 78 updates
and 65 expected rejections cover the four ordinary apps. The async fixture also
passes 64 callback-trap cleanups, real query-growth discard, both-arena growth
rollback, drain/KEEP, restored timers and continued writes. Cleanup is recorded.

The fresh Map smoke contains 184 cases/updates at size 100, both placements,
one trial. Independently verified all 581 frozen inputs, compiler dependency
receipts, four original/observed Wasms, shard copies, observer arithmetic and
CSV projections. Original function bodies and import/data/memory/table/custom
sections are preserved. All 184 whole/body/inner/no-op counts, cycle debits,
outcomes and before/after memory snapshots exactly match the earlier wasm64
Map rows in `2026-10-18-150700`. See the [comparison](bench-and-ic/comparison.json).

This qualifies the simplification and selected paths, not a new full performance
matrix, dense multi-GiB graph or universal safety proof. Whole counters cover
synchronous generated wrappers plus small observer/precharged-block overhead;
later callbacks and scheduler-only round accounting remain outside them.
Cycles are separate observations. Generic memory32 inspection/observation remains
only for the independent upstream comparator; RSX canister admission requires
memory64. Historical target evidence is unchanged.
