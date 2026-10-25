# IC benchmark measurement boundaries

For application performance and execution-budget comparisons, lead with **the
complete generated endpoint's metered instructions**. A collection-body timer
can miss expensive argument decoding, allocation, response encoding and runtime
cleanup. Their memory accesses can also pay first-access charges before that
timer starts. A small body count alone does not establish a cheap canister call.

The default [four-way command](../docs/bench/four-way/README.md) runs the original normal-call,
diagnostic and upgrade suite, then observes the same normal generated endpoints
and writes both dated reports. Other harnesses do not automatically acquire that
counter. Report unavailable measurements as unavailable.

## Name the actual metric

| Metric | Boundary and interpretation |
|---|---|
| Complete generated endpoint, metered instructions | `performance_counter(0)` sampled after the original synchronous generated wrapper returns; includes decoding, application work, encoding, reply and cleanup. Our appended observer adds a small overhead/prepaid block tail. Scheduler-only round overhead remains outside this counter. |
| Operation-body instructions | Counter inside the endpoint; include only work between its two reads. Label any omitted decode, admission or cleanup. Never call this the whole message. |
| Hot-loop instructions | A narrower profiling interval, often after reader admission or warmup. Useful for attribution, not a complete-call headline. |
| Observed whole-call cycle debit | Cycle balance difference around an update. Report independently; fixed fees, target pricing and other charged work prevent conversion into whole instructions. |
| Raw entry diagnostic | Explicit alternate transport/runtime path. Helps isolate costs but does not replace an ordinary typed endpoint result. |

Metered instructions include IC access/dirty charges as well as Wasm work. They
are not CPU instructions or elapsed time. The observer currently qualifies
synchronous methods; one wrapper return does not establish the full cost of an
asynchronous operation that later resumes. See the
[IC accounting research](../../experiments/2026-10-18-memory/2026-10-18-ic-instruction-accounting.md).

## Match the request and the operation

Record the endpoint signature and actual payload shape. The four-way endpoint
takes `Request { kind, operation, keys: Vec<u64>, repeat }`; its one-key case is
not a scalar `get(u64)` endpoint. Vector decoding/allocation is part of that
request. A fixed-stack raw `Nat64` diagnostic is a separate scenario. For
application claims, prefer real typed business endpoints with matching work.

Keep single operations, multiple public lookups inside one call, and admitted
batch readers separate. Thirty-two lookups in one update share wrapper and
memory-access costs; thirty-two updates do not. Show the total before any
per-operation figure, and state its denominator: attempted lookups, successful
hits, inserted records, returned records, bytes, or separate messages. Include
misses/rejections in the denominator when they were attempted. Never divide a
full total by only its successes without saying so.

In-method warmup belongs in the complete endpoint total. A row with 1,024 warmup
reads and 16,384 timed reads performs 17,408 reads in total; its hot count divided
by 16,384 is only a warmed-loop metric. Report warmup explicitly rather than
quietly removing its cost. A preceding no-op is a separately measured setup
call, not a value to subtract from a lookup. Subtraction can misattribute shared
memory-region costs.

## Establish state before timing

Representative workloads must vary their inputs. Keep fixed-key point probes
as diagnostics and add reproducible seeded traces spanning ranks, hits, misses,
replacements and insertions. Record ordered key digests, distinct-key counts,
seeds, population history and initial/final cardinality. Distinguish three
different traces from three repetitions of one trace: diversity and
repeatability answer different questions. Small key domains require explicit
repetition or fewer unique insertions, not repeated inserts silently labelled
new keys. State whether replacement writes a new value or the same value.

For consecutive-call traces, an observer total divided by its exact call count
gives the complete-endpoint mean without interleaved diagnostic queries. It
does not provide per-call whole-endpoint percentiles. Body samples can yield
body-only median/p95/max, but cannot stand in for those unavailable whole-call
percentiles. The primary mean includes every attempted call, including misses,
growth and splits; do not silently drop costly samples or reset between them.

Populate and commit data in earlier bounded updates. Verify expected contents
outside measured sequences. If snapshots are used, restore the same state before
each isolated scenario or complete consecutive-call sequence. Execute one
untimed no-op update before that sequence, and take any cycle baseline afterward.
Do not insert queries, no-ops, status calls, snapshots, stops or other canister
executions between its 32 measured calls. Read observer totals only outside the
whole sequence and check exact call-count deltas. Use all 32 calls for the
primary mean; label any first-call/remaining-call breakdown separately.

The no-op does not preserve memory-tracker warmth across updates. Same-call
warmup is a different experiment. "Cold" must say whether it means first after
snapshot restoration, first after upgrade, or another concrete condition; it
does not imply a flushed host cache. The first post-upgrade lookup must precede
content-verification queries. Keep upgrade, compilation, conversion and ordinary
call measurements separate; a post-upgrade hook prefix is not total upgrade
instructions. Plain heap resets unless an explicit persistence mechanism is
implemented and measured.

## Distinguish page use from tracking charges

Record requested byte ranges, distinct 4-KiB pages used, and metered tracking
regions separately. The checked current IC implementation and PocketIC 16.0/16.1
track 64-KiB regions. At 5,000 instructions per constituent OS page, first access
costs 80,000 and first dirtying another 80,000; a first write pays both. Touching
another 4-KiB page inside the same region need not add a tracking charge. These
are execution-budget instructions, not merely a cycle-price adjustment.

Stable reads have a separate first-access copy path: a range containing only
previously unaccessed 4-KiB stable pages can avoid the native stable mapping's
access charge. Repeated or mixed reads may take the mapped path instead. Heap
destination accesses, copy work and API costs remain separate. Do not apply a
flat `unique_4k_pages * 5_000` formula to either memory or infer page counts from
an instruction total close to a multiple of 80,000. See the
[source comparison and matched probes](../../experiments/page-profiling/README.md).

A diagnostic that instruments individual memory operations changes instruction
work and can change allocation layout or instruction-budgeted scheduling.
Report its coverage and perturbation explicitly. First-touch attribution assigns
a charge to the first operation that caused it; later users may benefit without
adding a charge. Ancestor totals overlap and must not be summed as independent
costs. An inferred charge model is not direct replica telemetry.

## Record memory and evidence

State which allocator/backend owns the live data and where its address range
lies. Record logical entries/bytes, actual IC main/stable capacities, configured
limits, Store-managed allocation, reserved arena capacity and usable allocator
headroom separately when available. IC capacity is not live payload, host RAM,
allocation traffic or an intra-call peak. Missing metrics are not zero. A large
reserved extent or raw nonzero linear-memory fill is not a large live Rust heap.

Freeze source, compiler, build flags, server and exact Wasm hashes before running.
Recheck source/artifacts afterward. An observer must preserve original function
bodies, imports, data and layout, and a matched original-versus-instrumented qualification must reproduce body,
outcome and memory records. Record its tested scope: the broad API suite runs
this comparison for all selected 100-record cases in the first trial; this
does not imply a second uninstrumented run of every larger case. Preserve exact observer sums/counts,
raw samples, trial counts and failure evidence. Repeated deterministic trials
show repeatability for that trace, not coverage of all payload distributions.
Audit historical evidence at its frozen revision; do not relax input guards or
rewrite dated reports to make old numbers fit current source.

## Current harness coverage

| Harness | Available endpoint accounting |
|---|---|
| `four-way/run.sh` | Complete normal generated-endpoint instructions by default, plus body/hot profiles and separate cycle, raw-entry and upgrade evidence. |
| `retained-native/run.sh` | Body/hot intervals and observed whole-call cycles; no automatic complete-wrapper instruction counter. |
| `bench/run.sh` | Complete synchronous generated-endpoint instructions for all 13 encoded families, body/inner profiles and separate cycle debits. Multi-message population/API memory diagnostics use a separate replay. |
| Populated-map and module-field suites | Body/inner instruction intervals and memory statistics; no automatic complete-wrapper counter. |
| `memory-scale` | Raw generated Wasm memory diagnostic; no Rust allocator or normal SDK wrapper. |

Historical dated tables retain their original measurement boundaries. The
current guide changes how new results are selected and described, not what old
experiments measured.
