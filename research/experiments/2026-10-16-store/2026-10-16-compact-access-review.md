# Independent compact-access review

The final private-access checkpoint passes independent correctness and
measurement-integrity review. The selected implementation improves 1,966 of
2,004 measured API cases; **38 cases regress**. These are workload tradeoffs,
not evidence failures or a universal performance win. The
[complete comparison](../../archive/benchmarks/reports/bench-2026-10-16-234007-comparison.md) records them.

## Source and correctness

Reviewed compact allocation headers, 32-arena authority bands and the local
first buddy tree, private-pool integration, packed Map routing/deletion, fixed
value slots, wider branches and bounded spare capacity. Independent live-start
bits remain outside writable payloads, so copied interior headers cannot restore
stale allocation authority. Geometry checks cover both metadata gaps, first
growth and the arena 31-to-32 boundary in both backings.

The [private-access source review](2026-10-16-private-map-access-review.md)
separately verifies tagged node extents, initialized slab bounds, reference
lifetimes, root transitions and cursor admission. Shared free cleanup reuses
already admitted block metadata: intervening neighbor/descriptor writes cannot
free or replace that block. Cache invalidation, live-bit revocation, accounting
and release remain intact. Compiled codec facts and trusted collection links
avoid repeated allocator checks; public authority and physical backing bounds
remain enforced. Application composition and IC rollback boundaries are unchanged.

[Final qualification](../../archive/artifacts/2026-10-16-compact-private-access/qualification/qualification.md)
passed 944 overlapping native executions, with three existing ignored examples;
86 invalid native and three invalid wasm64 contracts were rejected with valid
controls. All 13 newly built Wasms were installed and exercised in PocketIC.
Actual cases include complete two-store trap rollback, nested root upgrades,
three-round installation DTS, queued updates, bounded cleanup and addresses
above 4 GiB. Ordinary update calls do not acquire DTS.

Independent checks matched all 295 live and archived source inputs, both
284-input build guards, 51 live and archived artifact/metadata hashes, exact
runners, reports and PocketIC identity. Both runners exited zero; owned servers
stopped and temporary paths were removed. The
[execution provenance](../../archive/artifacts/2026-10-16-compact-private-access/qualification/execution-provenance.json)
records those identities.

## Benchmark evidence

The [final point comparison](../../archive/artifacts/2026-10-16-compact-private-access/points-comparison.csv)
was independently reconstructed from 624 baseline/candidate samples. All 104
endpoint-body rows improve and all three trials repeat exactly. Frozen inputs,
workload oracles, allocation deltas and owned cleanup agree. At 100k entries,
Map allocated bytes increase 218,368 (3.17%) and blocks decrease by 151. Total
committed IC capacity increases 192 KiB for retained placement and 448 KiB for
stable placement, counting both backings.

The [full API run](../../archive/benchmarks/reports/bench-2026-10-16-234007.md) contains 6,012 verified samples.
All 2,004 instruction rows and 972 population-memory rows were independently
recomputed. Every aggregate matches its steps; all three trials repeat exactly.
All 54 worker results match the merged data. The 18 frozen Wasms, 330-file source
archive, 152 compiler-emitted inputs, unchanged fixtures/runner/protocol,
PocketIC/compiler identities and cleanup receipts agree. Expected opaque
NodeStore identities differ; the unchanged host validates their returned values.

Remaining weaknesses include NodeStore 10k insertion (+35.1% retained,
+29.9% stable), retained 10k empty-tail scans (about +41%), stable Set batch hits
(up to +23.9%), and stable sequence batch reads (+9.1%). Map's two regressions
are retained 10k reverse key pages (+4.3–4.4%); RTree's two are +1.0–1.5%.
The largest absolute remaining regression is retained NodeStore 100k removal
of 32 entries: +1,291,241 instructions (+3.7%). At 100k, allocated bytes decrease
21,504 for Set and 1,024 for NodeStore; other non-Map families are unchanged.
Stable fixtures reserve 384–512 KiB more total IC capacity across both backings.

The [immediate private-access gate](../../archive/benchmarks/results/2026-10-16-233430-private-focused/comparison/focused-summary.json)
isolates the latest private-access/shared-free changes from the preceding
locality/deletion checkpoint: 347 cases improve, 256 are unchanged, and 21
regress by at most 0.054%; all 304 memory rows against that checkpoint are unchanged. This focused
result is not substituted for the full matrix. Original-to-final improvements
combine Store geometry, branch fanout, slot reuse and private access.

Benchmark support changes were reviewed separately from frozen Wasm inputs.
Full-baseline references reject incomplete, duplicate or unverified raw inputs;
cleanup preflights resolved, contained current-run paths and rejects symlinks.
Negative controls pass. Successful current-run journals were removed only after
verification; raw results, receipts and earlier archives remain intact.

## Earlier checkpoints and limits

The [23:05 checkpoint](../../archive/benchmarks/reports/bench-2026-10-16-230515-comparison.md) passed correctness
but was held for material deletion and allocation regressions. Its directory
named `compact-access-final` remains historical experimental evidence. The
[32-arena/deletion gate](../../archive/benchmarks/results/2026-10-16-232230-focused/comparison/focused-summary.json)
was intermediate evidence; the final implementation received fresh qualification
and a complete matrix. Earlier unsuccessful layouts and results were not erased.

The [NodeStore structural replay](../../archive/artifacts/2026-10-16-node-delete-replay/README.md)
reproduces its saved output and verifies freed blocks/bytes against all 24 raw
trials. It models wider-branch rebalance work; it does not attribute IC
instructions, page faults or all remaining regressions.

Instruction figures measure endpoint-body counters, not complete message cost
or cycles. Point workloads use `u64` keys and values; allocation deltas describe
committed state, not peak traffic or dirty pages. The
[upstream comparison](2026-10-16-upstream-map-comparison.md) and its
[independent audit](../../archive/artifacts/2026-10-16-upstream-map-points/independent-review.md)
disclose pointer-width, ownership and lazy-value differences. There is no fresh
matched mo:fast victory claim. No benchmark result becomes a whitepaper guarantee.
