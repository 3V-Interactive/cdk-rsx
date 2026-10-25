# Next sketch/filter hypotheses, 2026-10-22

Base: b20da386, previous actual Main artifact evidence remains the reusable control. Worktree: playground/minima-next-20261022/worktrees/sketches. No Wasm build or new target by this agent; root owns actual qualification. Notes/results stay outside the disposable worktree.

## Ranked hypotheses before edits

1. HLL estimate: current P12 is +8,223 instructions versus dd497158 with identical page fees; P14/P16 slightly improve. Full-page histogram iteration is the remaining computational hot loop. Screen a safe four-register unroll, retaining every rank check, all counts and the exact Ertl arithmetic sequence. Compare all precisions and every corrupt byte value/location with a scalar independent histogram. No estimate/cache representation change.
2. CountMin estimate: the zero-counter read break currently follows eager computation of all four seeded hashes. For eight-byte keys retain one prepared Xxh64Word and compute each next row hash only after the preceding nonzero counter. Exact row seeds/order/hash outputs stay fixed. Hits must remain measured; no claimed speedup from native wall time.
3. Counting Bloom: one-key batches currently allocate/sort eight patches and issue up to eight writes. The selected candidate uses an eight-entry stack patch array already ordered by bank and the unchanged common preflight/commit loops. It preserves narrow reads, adjacent-run writes and truthful traffic stats; it does not replace them with a 512-byte scalar write. Singleton queries avoid the probe Vec as well.
4. Cuckoo: a first proposed deferred second-root read is already implemented and is rejected as duplicate work. Remaining candidate: for a single logical source page at >=15/16 occupancy, read its full used bucket prefix once and reuse that immutable snapshot during the exact same bounded BFS; no writes until success, no persistent cache. Root order, queue order, max64 distinct probes and Full payload immutability must match the reference.
5. FrozenBinaryFuse: current scalar reads already coalesce the three sorted addresses by logical page; grouped reads sort all cells. Avoid speculative added caches. Screen one-key convenience batch allocation and construction redundant initialization only if native/reference coverage establishes a real reduction.
6. BlockedBloomFilter: current 4096-key chunked builder already includes preparation/sorting and fresh-zero writes. Scalar first insertion still reads a newly claimed zero block; removing only that genuinely fresh read is sound, but final cost must include allocation. Small generic branch overhead can outweigh it on existing inserts, so isolate carefully.

## Constraints

No shared hash.rs edits (indexed owner), engine changes (engine owner), SDK/Store changes, compatibility paths, journals or encoding/hash/seed changes. Preserve bounds, live owner/generation validation, atomic business rejection and exact-set-authorized deletion. Native shared cache is leased with flock; locked/offline metadata plus checksum/content freshness and jobs8. Disk began at 6.8 GiB free. All actual IC instruction/page/API/memory claims remain pending root builds and matched endpoints.

## Cuckoo threshold and fixture evidence (before native/IC timing)

The first proposal used half occupancy. Root correctly identified that both roots are rarely full then and full-prefix copying could dominate direct inserts, so the candidate threshold was tightened to 15/16 before any measurement. The read is only the configured bucket prefix (1,024 bytes at128 buckets), never unused node padding. Root noted the historical first Full at roughly90% occupancy. That is distinct from eventual occupancy: actual final Main saved replies show all32 count480 cases admit480, while count640 cases eventually admit506..512. Thus15/16 is reached in every Full fixture and protects the count480 direct-insert control. Keep one premeasurement threshold; judge complete192/480/640 plus ordinary mutation calls, and reject on poor results rather than repeated tuning. The snapshot is immutable through preflight; the shared exact BFS still limits logical bucket visits to64.

## Current candidate contents

HLL: four-register histogram loop with every original rank check and exact estimator arithmetic. CountMin: lazy Xxh64Word row hashes for exact eight-byte key encodings, with unchanged fallback for other widths. Counting Bloom: allocation-free, sort-free singleton patch preparation and allocation-free singleton query preparation. Binary fuse: singleton convenience query uses the same borrowed grouped-query algorithm with tiny stack scratch instead of two Vec allocations. Cuckoo: one immutable used-prefix snapshot at the threshold above. Bloom source is unchanged so far; its existing grouping remains the comparison baseline.

Native tests started under exclusive shared native.lock with pinned environment, locked offline full workspace metadata and jobs8. Results are not performance qualification.

## First native result and final source additions

The first focused library pass completed successfully:257 passed,1 ignored; full locked/offline workspace metadata resolved. New tests cover all P8..16 valid histograms and all invalid rank bytes in all four unrolled lanes; eight-byte u64/FixedBytes row hashes and sparse/dense estimates against independent XXH64 domains; counting-Bloom singleton scratch allocation and last-bank rejection; fuse singleton stats/spans/read-error output preservation; exact Cuckoo admitted/Full decisions and every payload byte against an independent Vec/linear-scan BFS at1,2,16,128,512,1024 buckets across seeds0/MAX. The saturated Cuckoo test still demonstrates exactly64 logical probes, now served by one stable read. Existing mutation fault/rollback and exact-set coupling tests passed.

Final source addition before freeze: CountMin source pages whose first and last counters are nonzero already have a complete bounding span. Decode/count without repeated first=min/end updates on that path; preserve the existing sparse selector otherwise. Interior zeros are still counted exactly. A legitimate-update model test creates nonzero edges with mostly zero interiors on every page, then compares every merged counter and all traffic statistics. All overflow preflight remains global and precedes allocation/writes.

Full collections package tests, doctests/integration and the actual Minima fixture native model test are queued/running for the final source under the same exclusive warm native lease. No native wall-clock measurements are used as performance evidence.

## Final production-code native gate

Full collections package completed:258 unit tests,32 integration tests and14 doctests passed (304 total),1 existing ignored test. The unmodified actual core fixture native model test also passed (1), covering the37 supplementary operation recipes and owner restoration. The production source was stable throughout this gate.

A final test-only block was added to the dense-edge merge test while the full-package compile was underway: it arranges the only overflow at physical counter8191, with all sixteen pages on the full-span path, and asserts no write/allocation after all preceding page preflight. To avoid ambiguous test-source freshness, that exact filtered test is queued again after formatting; do not use the earlier full-package gate alone as evidence for these newly appended assertions. No production code changed after the full-package gate began.

## Frozen handoff

Commit: fe6a115b3ec792c56941a9a723a2c57f3662119a. Exactly10 owned source/test files; worktree clean. Final focused overflow confirmation passed after formatting (1 test,258 filtered); scoped formatting and whitespace passed. Native lock released. Full final production gate304 package tests +1 actual fixture model;1 existing ignored test. No further code edits, Wasm builds or targets. candidate-receipt.json pins exact source, environment, logs, patch and benchmark plan. Actual IC selection remains pending root.
