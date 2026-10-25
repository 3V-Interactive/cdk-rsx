# Review of the retained and dual-target integration

Review baseline: `80d3fad`. This pass checks the recent retained layouts, control
cache, shared wasm32/wasm64 runtime, build paths and instruction-accounting work.
It changes diagnostic/build behavior and documentation, not the Store format,
collection algorithms, application API or normal-call validation.

## Findings and fixes

| Finding | Resolution |
| --- | --- |
| Generic benchmark builders selected target flags but still compiled/read wasm64 artifacts. | Use the selected target in Cargo and artifact paths; derive reported widths from actual Wasm and reject mismatches. The old mixed profile failed transformer validation rather than silently producing a valid wrong-target app. |
| Standalone checks expected wasm64 flags; inherited encoded Cargo flags could override shell builder flags. | Validate the selected final profile, clear inherited encoded flags at the pinned shell boundary, and exercise real standalone builds on both targets. |
| Artifact reuse checked source but not selected width. | Bind reuse to the target receipt and final memory profiles; mismatched or unrecorded targets require rebuilding. |
| Broad collection API timings excluded generated decoding/reply/cleanup. | Extend the existing endpoint observer to this suite while preserving body/inner profiling intervals. Use a no-op before each sequence and separate diagnostic replays for per-step memory. |
| Locality instrumentation expected a backing read for every object-field callback. | Record actual Memory events: a cold small-object read can fetch the full record, while warm fields reuse the control cache without backing traffic. Keep exact private-range assertions. |
| Native retained reporting discarded call one from its primary 32-call average. | Include all calls in the primary mean; keep excluded-first figures explicitly diagnostic. |
| Dated four-way reports could be overwritten. | Refuse publication to an existing report path. |
| Collections' no-default-feature tests used the optional Store derive re-export. | Give test fixtures a direct derive dev-dependency and qualify their macros. All 361 tests pass with Store's derive feature still disabled; no tests are skipped. |
| Retained writer and region documentation lagged the implementation. | Describe reservation guarantees, Map's scoped length bound, HashMap/Vec spare capacity, bounded regions and coherent control copies accurately. Add no hot-path checks to enforce a stronger undocumented contract. |

The raw greater-than-4-GiB retained smoke and custom large-heap allocator
experiment remain explicitly wasm64-only. Their entrypoints reject unsupported
target selections early. Ordinary application and bounded-window qualification
cover both targets separately; this pass does not relabel a 6-GiB test as wasm32.

## Review boundaries

Independent read-only lanes examined pointer arithmetic, region/window lifetimes,
unaligned native accesses, geometry signatures, stable64 imports, bootstrap
ordering, cache coherence and the IC observer boundary. No confirmed Store or
native collection safety regression was found. This is a bounded review plus
recorded tests, not a proof for arbitrary unsafe collection code or all memory
sizes. The IC reviewer also independently audited the benchmark protocol and receipts.

`CountingMemory` remains an encoded-collection diagnostic: direct native loads
inside a retained capability do not issue observable per-range Memory calls. It
must not invent byte traffic or imply support for native retained collections.
Native HashMap/Vec still lack a typed conversion helper equivalent to native
Map's helper; that existing feature gap remains separate from these fixes.

## Qualification

- The final [standard check](../2026-10-18-housekeeping/final-check/receipt.json)
  passes: 1,510 Rust test executions in 275 groups, zero failures and three
  ignored examples, plus formatting, codec/authoring contracts, builder tests,
  SDK architecture and both-target compile-time probes. That total includes
  repeated tests under different feature configurations. The first failed
  no-default-feature check and the subsequent repair remain recorded.
- [Native workspace receipt](../2026-10-18-housekeeping/native/receipt.json):
  942 tests passed in 161 groups, zero failures, three ignored examples; formatting
  passed. The original locality assertion failure and its cause are recorded.
- [Tooling qualification](../2026-10-18-housekeeping/tooling/README.md):
  37 builder tests, seven target/reuse tests, eight two-target compile checks,
  native raw-driver compilation and actual standalone artifacts for both widths.
  The initial concurrency timing failure and passing isolated/full reruns remain
  explicit. This lane does not claim new PocketIC execution.

- [All-family PocketIC run](../../archive/benchmarks/reports/bench-2026-10-18-150700.md): 1,024 verified cases
  across thirteen families and both placements at size 100. Every case and
  population checks original-versus-observed body/inner counters, outputs and
  committed memory. There are 1,026 measured updates; diagnostic/original-control
  executions are additional and excluded from that denominator.
- [100,000-entry Map run](../../archive/benchmarks/reports/bench-2026-10-18-151303.md): 184 verified cases across
  both placements, with 1,350 measured updates. Population spans 196 messages per
  placement; bounded clear/retain/copy/filter cases span up to 98. Separate
  diagnostic replays agree on outputs and final memory. This larger run does not
  repeat the original-versus-observed comparison at 100,000 entries.

- [wasm32 Map run](../../archive/benchmarks/reports/bench-2026-10-18-151351.md): 184 verified cases and updates
  across both placements at size 100, including original-versus-observed identity.
  Selecting wasm64 against the actual wasm32 artifact is rejected before any
  artifact installation or measurement.
- A [focused retained32 control](../2026-10-18-housekeeping/benchmark-accounting/README.md)
  also passes 17 ordinary points, 128 consecutive updates, 96 raw diagnostic gets
  and three KEEP transitions, including continued use of the latest writes.
  This separate control measures body/raw counters and cycles; its endpoint
  observer is disabled. It is not a complete four-way wasm32 comparison.

These three runs contain 1,392 cases and 2,560 measured updates. Each uses one
trial. They qualify the measurement paths and selected cases, not the full
default 9,216-sample matrix or performance repeatability. Independent review
reproduced all 1,392 instruction-summary rows and 27,984 memory-summary rows,
checked source/artifact hashes and verified all observer arithmetic. All 1,180
separately replayed steps also match their measured body/inner counters; the
protocol requires matching outcomes and final memory and preserves any counter
differences rather than replacing measured values.

The historical benchmark reports retain their original measurement boundaries.
New complete-endpoint fields do not turn old body counts into complete-call
costs. The observer includes its small measurement overhead and excludes
scheduler-only round accounting; it covers synchronous endpoints, not subsequent
async callback executions. Cycle debits remain a separate measurement.

The [integration lineage](../2026-10-18-housekeeping/integration-lineage.json)
separates the frozen measured source from later native diagnostic, test-only and
host report changes. The final reporter exports complete per-trial CSV metrics
and visibly identifies the actual artifact target; all 21 reporter tests pass.
Frozen packets retain their original CSV projection: complete counters are in
their raw JSON and summary tables. No final-main artifact byte-identity rebuild
is claimed for the later test-only dependency repair.

Five inactive worktrees from the cancelled heap-checkpoint experiment were
removed after checking their tracked/untracked state and active process working
directories. Git branches were retained, and the only unique untracked IC note
was archived under `tmp/2026-10-18-housekeeping/cancelled-heap-persistence/`.
Inactive Cargo build caches from the earlier retained-upgrade worktrees were
also removed, reclaiming about 5 GiB while keeping source, reports and prepared
artifacts. Benchmark cache symlinks are now explicitly ignored by Git.
