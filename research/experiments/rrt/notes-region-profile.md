# Dynamic Region source attribution sibling

This diagnostic-only sibling starts at frozen combined `643736b1`; the ordinary combined
candidate and its 16-canister workload remain separate. There is no production
instrumentation merge or workload/window/settings change.

The 58-phase engine and Reactor detail snapshot adapter come from the immutable
`phase4-coarse-short-ic-2026-10-19/source.json.gz` qualification source. The engine
uses fixed TLS frames/counters, synchronous LIFO spans and inclusive/exclusive
accounting. No probe holds its RefCell borrow across the measured operation.
There are 63 phases/names, indices 0..62, fitting the existing u64 mask. No mask
endpoint or benchmark mask argument is exposed. Unhooked historical phase rows
remain zero; this does not restore historical codec paths. SDK decode/encode row
names use neutral names, not the historical Candid cache labels.

| Detail category | Complete hook bodies | Deliberate exclusions |
| --- | --- | --- |
| `region_collect` | `Region::collect_if_due` eligibility/admission; nested `Region::collect` including all bounded GC/foreign release | Access-scope acquisition before those methods; independent `stats` calls |
| `region_allocate` | Writer `alloc`, `blob`, `array`, including registration, foreign capture/publication, allocation and slot writes | Rust owned-value lowering before these calls; other Store allocation APIs |
| `region_replace` | Writer `replace` and `edit_leaf`, including checks, writes and barriers | Root setters and unrelated module field writes |
| `region_read` | Reader `get`, `with`, `blob`, `array` | Reader admission/root lookup outside these bodies; private metadata reads; owned lifting after return |
| `store_pool_allocate` | `Write::allocate_private`, including pool admission, free-slot/slab work and publication | Non-pool allocations and frees |
| `module_get`, `module_projection` | Bound `get`, `project`, `project_layout` | Other module accesses/edits |

Same-label nesting is allowed. In particular a due-check that collects creates
both outer and inner `region_collect` observations. Inclusive values overlap;
exclusive values subtract measured children and are the disjoint subtotal.
Requested budgets/bytes are not reported as actual GC work: these hooks use zero
units, with call counts and instruction spans only.

The diagnostic feature forwards Store clock support and an optional executor
dependency. Query suspension begins in `enter_current_method` after determining
the query context and before the handler/root/Store work, remaining active
through method/task cleanup. Reactor operation and phase counters honor this
suspension too. The existing `instruction_profile` query adds the reused detail
shape; ordinary stats/result queries must not contaminate saved measurements.

This is instrumented attribution, including bookkeeping, changed stack/TLS/code
layout and memory-tracking effects. Whole-entry observer totals must report the
diagnostic overhead versus immutable 643; phase fractions are not exact ordinary
production shares. The normal complete-entry observer still covers private Wire
timers and all callback/cleanup families. The matched diagnostic completed as recorded below.


The frozen runtime/probe source is `bfa334ae682406e4500c3ffd5c56d16d78181fdf`,
with explicit patch SHA256 `d2423add68b50b9b002150fee55b910baad9850ae6fc5822338c777cdfb74c32`
against `643736b1`. This results-only note is outside the 581 compiled input
closure. Native+wasm locked/offline metadata passed; Store five profiler tests,
Reactor two boundary/query tests and executor query fencing passed. The canonical
native interface and Wasm stages passed with checksum+content freshness, and all
581 archived/current/Git inputs stayed equal. Independent source/artifact review
preserved all 5,617 original function bodies, the original import/table/memory/data
sections and actual callback routing in the complete-entry observer.

The single actual heavy16 diagnostic reused the exact qualified 643 host,
PocketIC16 binary and workload: 1,000 arrivals/s for 30 rounds of 600ms, 500M turn
budget, 1,024 items/1.9MB batches, concurrency 4,096, callbacks 40. No mask argument
or extra workload/query pair was added. It completed all 18,000 roots, 19,200
workflows, 594,000 visits, 202,800 attempts, 27,600 blocks and 360,000 wire items;
1,024 sampled blocks and all sixteen certified prefixes through 1,724 passed.
At completion, transport/scheduler backlogs and pending cleanup callbacks were
zero, with no traps during the run. The separate normal maintenance tail needed
zero rounds/instructions.

| Cost | Ordinary 643 observer reused | Source diagnostic |
| --- | ---: | ---: |
| Complete-entry instructions | 1,276,731,405,427 | 1,545,594,655,671 (+21.0587%) |
| Rounds | 224 | 273 |
| Physical batches | 4,081 | 4,633 |
| Cycles | 2,772,709,515,173 | 3,322,104,663,519 |

| Source span | Calls | Exclusive instructions | Inclusive instructions |
| --- | ---: | ---: | ---: |
| `region_read` | 220,173,856 | 227,012,260,912 | 227,012,260,912 |
| `region_collect` | 9,872,881 | 178,264,109,612 | 319,038,512,486 |
| `region_replace` | 13,096,578 | 146,993,182,720 | 146,993,182,720 |
| `module_projection` | 86,859,009 | 140,209,012,266 | 140,209,012,266 |
| `store_pool_allocate` | 5,943,024 | 127,793,488,081 | 127,793,488,081 |
| `module_get` | 9,677,867 | 28,085,999,750 | 28,085,999,750 |
| `region_allocate` | 2,700,096 | 28,073,621,121 | 146,369,055,351 |

All 63 rows were checked from sixteen before/after snapshots: depth and overflows
stayed zero, the mask stayed `(1<<63)-1`, and all units were zero. Seven categories
were active; the other 56 rows stayed zero. Exclusive detail sums to
876,431,674,462 instructions (56.7051% of the diagnostic); 669,162,981,209 remain
outside those spans. Collection calls include eligibility checks and nested
actual collection, not millions of full GC cycles. Both runs finished 128 actual
region cycles and the same 19,655,296 live bytes/196,784 live objects, with no
region requesting collection. Frequent reads/projections, replacement and pool
allocation are material alongside collection. These diagnostic fractions include
probe/stack/TLS/layout effects and are not ordinary cost shares or predicted
savings. The changed packing and 21.1% whole-run overhead make that limit material.

Evidence remains outside the source tree at
`/srv/shared/code/icrustmem/rrt/tmp/perf-round8/region-profile/`:

- `canonical/{frozen-inputs.json,process-receipt.json,source-before.json.gz}`: exact guarded build and archived source; no source changed.
- `fourcans-outer/manifest.json` and `observer-receipt.json`: diagnostic observer Wasm SHA256 `02a35b851bb201ec8554684299cb10a22635779e24308bb37cd34579fe9df452`.
- `full-observer-16/heavy-sustained-30rounds-1000rps-16can-same-600ms-500000000-concurrency4096-batches1024-bytes1900000-callbacks40-02a35b85.json`: untouched raw, SHA256 `e1a6d5d7447d75a6e577e1cd474902ad859fda8e72495b2601eb62d8bc7b981b`.
- `full16-audit.json`: compact recomputed deltas/work/closure, SHA256 `32fa3289918ee7f3c69b014e60229e65641c2c815271d0918186ea2856acebf0`.
- `independent-source-artifact-review.json`: independent source/artifact PASS, SHA256 `ab59cabc6372d0dd0998e2e595945c7cb9f60bd273e80e9f35c5c859b22f8ba0`.
- `independent-full16-review.json`: independent full-workload counter, callback,
  detail-accounting and final-state audit PASS, SHA256
  `d2abecdee392edba4eb4987c71ab468edabe67cfea1bc15d6e4f3cd868af8626`.

The initial focused-preflight guard attempted to include nonexistent
`rrt/.cargo/config.toml` and stopped before Cargo. Its failed receipt is retained;
the corrected guard includes the actual SDK config. No runtime failure or IC work
occurred in that attempt. All canonical/test/IC workers were reaped, and build
tools/artifacts copied before releasing targets. No production instrumentation
or runtime optimization is selected by this diagnostic report.
