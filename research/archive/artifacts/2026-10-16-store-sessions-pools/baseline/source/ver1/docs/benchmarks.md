# Measuring V1

V1 ships a repeatable native diagnostic harness in
[`cdk-rsx-bench`](../crates/cdk-rsx-bench/src/main.rs). It runs actual
collections through the kernel, including descriptor checks, reference
bookkeeping and allocator traffic. These are kernel microbenchmarks, not app patterns. The matrix stays at
the low-level Store API to preserve its historical trace; it excludes the Module
catalog access used by app examples. Application modules now bind automatically
at the kernel's default root or an explicit named attachment, without a
caller-selected owner.
The benchmark
does not
substitute a process-local map for persistent operations.

Run from `ver1/`:

```sh
./benchmarks/run-native.sh --samples 5 --warmups 1
```

Build dependencies, compiler artifacts, temporary files and default result files stay
inside `ver1/`. Keep `--out` overrides inside this directory too. `--filter map_get_1024` selects a workload;
`--out benchmarks/results/my-run` selects an output directory. Each workload gets
one discarded warmup and five independent measured samples by default. The runner
copies and hashes the measured executable, records local build-input hashes, and
rejects a run if those inputs change during compilation or measurement. A fresh
kernel is constructed and populated outside each timed interval. Random traces
use the recorded fixed xorshift seed; repeated samples must produce identical
checksums and backing-operation counts. The CSV contains medians plus minimum
and maximum sample time, rather than only a favorable individual run.

## What the numbers mean

The backend is `CountingMemory<VecMemory>`: an instrumented grow-only byte store
in native process memory. `read_bytes` and `write_bytes` count successfully
requested bytes at the `Memory` interface. Historical cohorts also counted reads for the now-removed undo journal. Repeated reads of the same byte count repeatedly.
Growth records only actual increases, not no-op grow requests.

These counters **are not IC instructions, stable-memory system calls, physical
memory reads, page faults, dirty pages or replica 64 KiB tracking regions**. A
kernel backing read would become a stable-memory copy with a stable adapter, but
a retained adapter can fulfill it from main memory. Byte counts alone cannot
rank those alternatives. Native time includes counter updates and ordinary
host allocator overhead. It is diagnostic data, not a prediction of IC latency
or cycles.

Reported allocation statistics are captured after timing and after the counter
snapshot. `allocation_groups` and `group_reserved_bytes` expose locality allocation
state. Reserved bytes contain both live grouped blocks and unused fragments, so
they overlap `allocated_bytes` and must not be added to it.

`allocated_bytes` is the sum of buddy allocation block sizes, including
rounding, block headers and allocated descriptor pages. It excludes arena
metadata, free blocks and native temporary allocations, and is not a complete
heap-residency measurement. Physical backing capacity is reported separately. Physical capacity is grow-only and remains
a high-water mark after reclamation.

The `std_btreemap_nonpersistent` rows provide the cost of the same scalar logical
operations in ordinary Rust. They have no durable identities, ownership checks,
codecs, schema validation or upgrade support. Their zero byte
counters mean **not measured/not applicable**, not zero physical memory work.
The single standard-library insertion row is a reference for both kernel
transaction granularities; std has no corresponding transaction distinction.
They are a useful lower-level reference, not evidence that persistent correctness
is optional or that one IC persistence backend has won.

## Workloads

| Workload | Timed useful operation | Included/excluded work |
| --- | --- | --- |
| Map get, 0/1/4/16/32/1,024/10,000 entries | One scalar lookup (missing for the empty map) | Includes owner/descriptor resolution and decoding; setup excluded |
| Map get, same read view | One successful scalar lookup | 20,000 reads share the immutable view and its bounded metadata caches; regular rows open a fresh view per lookup |
| Map insert, 1,024 entries | One insertion | Separate transaction per put or batches of up to 128; initial empty root excluded |
| Map replace/delete | One existing-key replacement or deletion | Includes structural changes; historical cohorts also included a journal |
| 100/1,000 maps × 8 entries | One lookup through a supplied independent root | Same total data and trace compared with one 800/8,000-entry map; transient root selection included |
| Nested control beside 1 KiB/1 MiB blob | Resolve parent map handles and set its child cell | Immutable blob bytes are deliberately not requested; construction excluded |
| Deque round trip | One push or pop | 1,024 pushes then 1,024 FIFO pops; allocation and freeing included |
| Ring, capacity 128 | One append/eviction | 1,024 appends, including the initial fill |
| R-tree over 1,024 grid points | One complete rectangle query | Resumable pages, up to 4 results/64 node loads per page; continuation is exercised and exact membership is checked against brute force |
| Creation/retirement churn | One full 8-entry map lifetime | Create, populate, retire and finish bounded reclamation; no cleanup debt omitted |

The nested-control pair tests a specific representation: a map stores typed
handles to a separately mutable scalar cell and an immutable blob. It does not
claim that every arbitrary Rust record receives field-level persistence. The
many-map comparison uses directly available handles; it does not hide a nested
parent-map lookup. The separate nested-control workload includes that lookup.

Churn first warms one complete resource lifetime. It then checks that live/retired
resource counts return to zero, one descriptor page is reused, allocated block
counts/bytes and group counts/reservations return to the warmed baseline, and logical/physical high-water marks
do not grow across 256 additional complete lifetimes. This is a bounded-live-resource
leak regression, not a proof against every fragmentation pattern or large shared
ownership graph. The eight-entry map trace uses the compact-map path; it does not
by itself qualify every promoted-tree group reclamation pattern.

## Interpretation and next qualification

Inspect [`benchmarks/results/`](../benchmarks/results/) for recorded samples,
summary CSV, environment metadata and the measurement report. Do not compare
rows from different binaries without checking compiler, workload and source
fingerprints. Wall-clock times on a shared host can be noisy; operation counters
are deterministic for these traces.

The current scaling and IC suites cover cold reopening, mixed placement,
large resource populations and bounded dynamic conversion. Remaining measurements
include full replicated-execution costs, cold-page behavior, adversarial key
and allocation traces, sustained fragmentation, larger payloads and production
capacity. Neither Motoko/mo:fast nor ic-stable-structures has been benchmarked by
this native harness. A root migration freezes normal writes until activation;
new-root foreground operations can coexist with cleanup afterward.

For IC measurements, record the replica version/configuration and report sampled
instructions separately from total execution charging. Record requested copied
bytes separately from actual page/region metrics. `performance_counter` samples
can omit work after the sample, and older replicas add some memory charges at
execution completion. The evidence and page-unit distinctions are documented in
[`design/research/ic-execution.md`](../design/research/ic-execution.md).

## Revision and locality evidence

The earlier native matrix and report are archived under
[`before-locality-20261015T183237Z/`](../benchmarks/results/before-locality-20261015T183237Z/README.md).
The recorded post-locality matrix retains operation counts and checksums while adding image-qualified
32-byte resource handles and the revised split Map index/value representation.
Low-level backend wrappers forward both identity methods; a regression test checks
that instrumentation preserves its wrapped backend's namespace authority.

Compact maps initially use shared allocation. On promotion, Map creates small
allocation groups for its index and payload roles. Group reservation, additional
value lookups and validation can cost memory or time even when fewer unrelated
bytes are read. The report shows the archived/current values without attributing
all changes to one mechanism.

The separate [interleaved-map locality harness](../benchmarks/locality.md) holds
that revised Map algorithm constant and varies placement through a diagnostic
wrapper. Its requested-address 4 KiB/64 KiB region unions are not replica page
faults or IC instruction charges. The [current IC samples](../tests/ic/measurements.json)
use the same hybrid kernel and high-level app path within each pair; only the
scores map's resource placement changes. Root/catalog and shared metadata remain
retained in both. Historical standalone-stable-kernel layouts and module access
paths changed together and are not isolated locality or routing comparisons.

## Focused hybrid routing measurements

Run `./benchmarks/run-hybrid.sh` for the current retained/stable routing harness.
Its [report](../benchmarks/results/hybrid/README.md), `summary.csv` and `open.csv`
record separate backing meters, native elapsed times and build/executable
fingerprints. One kernel contains a retained map and stable map with 4,096 entries
each. Four 4,096-operation cases measure lookup/replacement through recovered map
handles; initial kernel/root opening and per-operation root facade decoding are
excluded and explicitly reported. No measured case grows a backing.

Retained lookup and replacement issue zero stable reads or writes **after open**.
Stable lookup reads 1,048,576 retained metadata bytes and 12,079,104 stable bytes;
retained lookup reads 13,127,680 retained bytes. The equal total is a diagnostic
for this matched trace, not an IC cost equivalence. In the same fixture,
`Store::open` reads a 144-byte stable anchor in one call, in addition to retained
metadata; every current canister call that reopens pays that fixed cost.

Untimed correctness checks store opposite-arena cell handles in both maps,
mutate the cells, reopen and verify placement, retention counts and values.
Elapsed times are instrumented native single samples, with assertions, not
statistical evidence for an IC storage winner. Whole-message replicated charging,
cold-page behavior and migration throughput remain separate measurements.

## Scalability measurements

Run `./benchmarks/run-scaling.sh` for the current suite. Its
[methodology](../benchmarks/scaling.md) and [results](../benchmarks/results/scaling/README.md)
cover zero through 70,000 live/retired resources and owners, large child
attachments, fresh versus batched point access, interleaved maps in both tiers,
recursive disposal and dynamically discovered aliased child conversions.

Store opening remains 12 backing reads / 240 requested bytes throughout the
recorded scale sweep. Root binding and payload access are reported separately.
The fixture deliberately creates its root after filler resources. Every workload
checks its values, aliases, storage routing, lifecycle and budgets before result
publication. Copies, activation, cleanup and physical reclamation have separate
rows; cleanup debt is not omitted. Worst-turn rows are actual whole turns,
selected by their stated metric, rather than sums of unrelated maxima.

Declared migration/reclaim units are cooperative work allowances. Requested byte
traffic includes metadata, index paths and rollback bookkeeping, and may be much
larger than charged item encodings. The raw CSV and workload definitions are
therefore necessary for interpretation. The suite records one execution per case
and does not claim statistically significant timing differences or IC instruction
ceilings.
