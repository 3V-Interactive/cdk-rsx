# Bounded populated instruction captures

The pinned new PocketIC binary produces exact reconciled ledgers on populated
Reactor work. Profiling enabled/disabled replays match; these are diagnostic
workload prefixes, not a complete Heavy16 performance qualification.

Server SHA-256 is `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`;
its actual process generation is `a518b258-1c43-4226-bafc-f4c37e5233f2`.
API `42654` and viewer `8091` are independent from the preserved old control server.
The [compact receipt](capture-summary.json) records exact hashes and raw paths.

Retained viewers:

- [Qualified stable artifact, large timer-driven turn](http://127.0.0.1:8091/#0:xp3jw-ot777-77777-aaaaa-cai), sequence 56.
- [Qualified stable artifact, continuation and receive](http://127.0.0.1:8091/#1:xp3jw-ot777-77777-aaaaa-cai), sequences 57–58.
- [New optimized debug artifact, source-mapped turn](http://127.0.0.1:8091/#3:xp3jw-ot777-77777-aaaaa-cai), sequence 1.

All runs use sixteen same-subnet canisters, the normal weighted Heavy roots,
600 arrivals per 600-ms round, batch 1,024, concurrency 4,096, 40 callbacks,
1.9-MB batches and the unchanged 500M body budget. Five arrival rounds populate
the canisters; selected drainage rounds add no new ingress. Work remains pending.
No workload, timeout, delivery or recovery rule changes occur in these captures.

## Qualified stable artifact

The exact selected `ac3f0441…` Wasm has no DWARF. Its retained Wasm names and LLVM
`ElementIndex` symbols identify original internal function indices without
borrowing symbols from another build.

| Execution | Whole instructions | Prepaid Wasm | Bulk lengths | API + stable API | Heap + stable page fees |
| --- | ---: | ---: | ---: | ---: | ---: |
| Timer-driven Reactor turn | 507,434,313 | 349,767,752 | 130,878,501 | 11,668,060 | 15,120,000 |
| `reactor_turn` continuation | 114,414,918 | 76,305,618 | 28,517,739 | 951,561 | 8,640,000 |
| `reactor_receive` | 83,989,967 | 52,856,917 | 24,810,077 | 722,973 | 5,600,000 |

Every row reconciles exactly, with adjustment and unexplained instructions zero.
For the large turn, flat static costs are led by `WorkingSet::load` (31.24M),
`WorkingSet::read` (22.88M), transient release (17.61M), transient allocate
(17.21M), `Arena::read_with` (16.00M) and `Arena::persist` (12.61M).
These are exclusive function allocations, not inclusive caller totals.
The largest individual bulk sites are zero-fill (26.87M bytes), working-set
read copies (23.17M), realloc copies (8.34M) and persistence copies (7.61M).

The same-binary replay matches all 61 selected-cell execution vectors: sequence,
API/function, call context, time, instructions, outcomes, heap size and
accessed/dirty page sets. Their total is 975,526,728 instructions. All sixteen
final application states, cycle balances and complete stable-memory hashes
match, covering 86,507,520 stable bytes. Raw heap bytes were not compared.
The original admission replies and each preselection round's state also match.

## Exact source artifact

The canonical optimized debug build installs `fac30ed5…`, a distinct artifact.
Its source-mapped turn costs **507,448,704**, including 348,960,896 prepaid Wasm,
131,608,212 bulk lengths, 11,679,596 API/stable-API charges and 15,200,000 page
fees. An independent profiling-disabled replay matches both selected entries,
all entry vectors, admission replies and all sixteen before/after state views.

The [source report](../../../rrt/tmp/explain-20261021/debug-on-turn/source-profile.json)
uses that artifact's own SDK origin map, DWARF and archived source hashes.
566 of 600 queried source points match archived files. Largest original bulk
operations have the following archived locations:

| Archived location | Operation | Charged length | Events |
| --- | --- | ---: | ---: |
| `cdk-rsx/src/transient.rs:38`, through `alloc_zeroed` | Zero-fill | 27,010,524 | 16,213 |
| `cdk-rsx-stable/src/working_set.rs:382` | Read copy | 23,281,672 | 82,353 |
| `cdk-rsx-platform/src/transient.rs:216` | Reallocation copy | 8,402,336 | 12,725 |
| `cdk-rsx-stable/src/working_set.rs:414`, inlined through line 436 | Write copy | 7,655,004 | 47,211 |

These operation lengths are measured directly. Static block source locations
are boundary evidence; a whole prepaid block is not assigned to one source line.
Both artifacts omit the origin dictionary because it alone exceeds the 64-MiB
retention budget. Profile and stack truncation remain explicit; complete static
block totals and ledgers are retained. API/page callsites and complete dynamic
caller chains remain unavailable. No selected execution was dropped.

## Collector qualification

The v2 collector preserves exact decimal-string HTTP payloads in append-only
gzip shards, performs checked integer aggregation, and exports between primary
and maintenance rounds. It clears only after saving the raw shard and receipt,
with server-generation, trace-generation, execution-sequence and runtime-cost
cursor guards. Shared dictionary identities are indexed once; exact raw responses
retain their dictionary bytes. Host archival overhead affects wall time.

The package's 2 Bun and 30 Node tests pass. Focused tests cover integer overflow,
mixed integer representations, range validation, primary/tail reconciliation,
immutable snapshots, truncation and
stale clear rejection. A real sixteen-cell, two-round screen archived 327 rows
and 11,845,182,063 replicated instructions across 80 shards, with exact page
equations and cumulative totals. Its
[receipt](../../../rrt/tmp/explain-20261021/collector-screen-retry1/receipt.json)
is a bounded collector check. It does not qualify a complete new-binary Heavy16
baseline. The first screen safely failed before clearing because page size is
also a decimal string; its evidence remains archived and the fixture was fixed.

Reproduction uses `rrt/tools/profile-heavy-slice.mjs` with explicit
`TAKT_BUILD_DIR` and `RRT_PIC_SERVER_URL`, then
`rrt/tools/profile-instance-step.py` for an existing instance and
`rrt/tools/summarize-charge-profile.py` for exact Wasm function names.
For the source artifact, use `--build-dir=rrt/tmp/explain-20261021/stable-debug
--warmup-rounds=5 --capture-arrivals=false`. No server or retained viewer instance
is deleted by these tools.
