# Independent IC review

Reviewed 2026-10-18 without builds or SDK changes. The qualified candidate is
SDK `5d673a2401b035e301f21ff2251a1d38fbb4377e`; this packet uses PocketIC 16,
server SHA-256
`69e324bdb68d32d878b7a9504b1379f08f8d1921272bacb065b0fabb3d0f3792`.

**The recorded four-case qualification passes independent review.** I rehashed
all 274 frozen source inputs, confirmed equal before/build/run/current inventories,
and checked the three actual Wasm hashes against the results. Their generated
memory metadata binds the expected 32/64-bit target, 4/6-GiB address ceiling and
guard-before-reset startup. The native receipt separately reports 807 passed
cases; I did not rerun those tests.

The [runner](../runner/src/main.rs) checks every committed record in all four
collections, rather than relying on a checksum. Normal and physically biased
Stores each recover their original 1,000 records after a late growth trap, retain
them through a different business-V2 KEEP, commit the latest writes, reject the
other target, then continue writing and reopen again with 1,200 records. Rejection
also checks unchanged module hash and main/stable capacities. Source review of
the transformed startup guard establishes why the width mismatch traps before
runtime reset or allocator adoption; an `unreachable` error alone would not prove
that ordering.

I independently checked the large-window arithmetic. Its retained extent is
4,278,124,480 bytes, with eight-byte windows on both sides of 2 GiB, above 3 GiB
and near the usable end. Main capacity is 4,294,901,760 bytes, one 64-KiB page
below 4 GiB. Stable access at offset 4,294,979,641 really exceeds 4 GiB; its rounded
capacity is 4,295,032,832 bytes. Exact sentinels survive late traps and KEEP, and
growth one byte beyond the retained limit is rejected. These are sparse capacity
tests, not a fully populated four-GiB object graph or a performance measurement.

The borrowed-region implementation keeps raw backing provenance and callback
lifetimes, constructs no whole-arena reference, bounds each Rust slice to
`isize::MAX`, and checks physical-end representability. High relative offsets
use wrapping pointer arithmetic only after bounds admission. Collection-local
pointer additions remain within admitted small node/segment spans. I found no
remaining source blocker in those paths.

The coverage layers matter. The shifted adapter places real Map, HashMap, Vec
and stable-Map Store data at high **physical** addresses while private relative
links remain small. The separate raw-region case covers large relative offsets;
neither is an executed test of a native collection whose private links themselves
span more than two GiB. The [fixture](../canister/src/lib.rs) also uses trusted
manual lifecycle hooks and performs no persistent mutation in a query. Generated
root post-upgrade/conversion, query discard and timers require their own actual
wasm32 application receipts; this packet alone does not qualify them. The matched
typed-app campaign separately covers generated initialization and ordinary
endpoint behavior. Cross-target KEEP rejection is intentional, not a migration.

The initial 143000 run was a rejected client-decoding preflight. This review uses
only the fresh 143230 artifacts and completed run. Files named `*.profile.json`
contain transformer success logs; parsed profile metadata is in `*.memory.json`.
