# Historical V1 measurement report

This report records the prototype before the unified hybrid kernel. Its tables,
including the IC samples, are historical; "current" below refers to that recorded
iteration. For the implemented hybrid kernel, see the [focused measurements](hybrid/README.md),
[current IC samples](../../tests/ic/measurements.json), and
[validation record](../../docs/verification.md).

These measurements exercise the namespaced-handle kernel and revised Map layout.
They report the costs and tradeoffs of specific traces, not a production throughput
promise or a general claim that V1 beats Motoko or other persistence libraries.

Native/locality results retain their recorded source snapshots. Later module
upgrade helpers, structural schemas, root catalogs and application examples
are outside those matrices; the IC samples recorded here include the upgrade qualification
probe. None of these timing tables benchmarks the upgrade helpers themselves.

## Current native matrix

The matrix contains 32 rows, each with 1 discarded warmup(s) and
5 fresh-state samples. Times below are medians on the recorded native host.
They include CountingMemory instrumentation and native transaction journals, but
exclude setup and post-operation verification. Build inputs stayed unchanged
during the recorded build/run. Requested bytes are not IC pages or instructions.
The harness exercises low-level Kernel access to preserve the earlier logical
trace; it does not charge the high-level Module catalog API used by app examples.

See the [methodology](../../docs/benchmarks.md), [raw samples](native/samples.csv),
[full summary](native/summary.csv), [environment/executable hash](native/environment.md)
and [source fingerprints](native/source-after-run.sha256).

| Workload | Median µs/useful operation | Read calls/op | Read bytes/op | Write bytes/op |
| --- | ---: | ---: | ---: | ---: |
| Singleton map get, fresh view | 0.518 | 34.000 | 657.000 | 0.000 |
| 1,024-entry map get, fresh view | 0.917 | 62.000 | 3173.000 | 0.000 |
| 1,024-entry map get, shared view | 0.591 | 4.550 | 2492.702 | 0.000 |
| 10,000-entry map get, fresh view | 1.150 | 77.000 | 4192.000 | 0.000 |
| Map insert, separate transaction | 4.461 | 235.550 | 8790.719 | 1618.723 |
| Map replace | 3.605 | 226.000 | 8730.766 | 1099.375 |
| Map delete | 6.789 | 367.918 | 14552.754 | 2269.617 |
| Deque push/pop | 0.660 | 76.795 | 2455.423 | 607.861 |
| History-ring append/evict | 1.429 | 163.044 | 5513.623 | 1329.607 |
| Complete paginated R-tree query | 8.947 | 575.977 | 23742.219 | 0.000 |
| Complete eight-entry map lifetime | 20.655 | 1940.000 | 49157.000 | 9080.000 |

A complete lifetime includes create, eight puts, retire and finished reclamation.
Deque operations count both pushes and pops. R-tree operations are complete queries
including all four-result continuation pages; exact returned membership is checked.

## Change from the archived baseline

The [previous report and data](before-locality-20261015T183237Z/README.md) are preserved
with their original fingerprints. Logical operation counts and checksums match the
new matrix. Several mechanisms changed together: image-qualified handles, Map key
indices and packed value storage, and allocator placement. This comparison does
not isolate any one change. Host timing can vary between runs; requested byte/call
counts are deterministic for these traces. Regressions are shown alongside savings.

| Workload | Before µs/op | Current µs/op | Before read B/op | Current read B/op | Before write B/op | Current write B/op |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Singleton map get, fresh view | 0.308 | 0.518 | 668.000 | 657.000 | 0.000 | 0.000 |
| 1,024-entry map get, fresh view | 0.639 | 0.917 | 3632.000 | 3173.000 | 0.000 | 0.000 |
| 1,024-entry map get, shared view | 0.344 | 0.591 | 3072.419 | 2492.702 | 0.000 | 0.000 |
| 10,000-entry map get, fresh view | 0.759 | 1.150 | 4635.000 | 4192.000 | 0.000 | 0.000 |
| Map insert, separate transaction | 3.699 | 4.461 | 6758.238 | 8790.719 | 1213.116 | 1618.723 |
| Map replace | 3.004 | 3.605 | 7096.750 | 8730.766 | 825.750 | 1099.375 |
| Map delete | 7.004 | 6.789 | 12982.067 | 14552.754 | 1897.233 | 2269.617 |
| Deque push/pop | 0.630 | 0.660 | 2454.681 | 2455.423 | 607.861 | 607.861 |
| History-ring append/evict | 1.345 | 1.429 | 5513.107 | 5513.623 | 1329.607 | 1329.607 |
| Complete paginated R-tree query | 7.125 | 8.947 | 23742.219 | 23742.219 | 0.000 | 0.000 |
| Complete eight-entry map lifetime | 13.888 | 20.655 | 33324.000 | 49157.000 | 6480.000 | 9080.000 |

A separate value fetch can reduce unrelated bytes while increasing lookups and
validation work. Physical locality and lower copied-byte totals therefore do not
by themselves imply lower native time or fewer IC instructions. Placement choices
also have a capacity cost; the next table exposes that cost for equal logical data.

| Shape | Before backing B | Current backing B | Before allocated B | Current allocated B | Current group-reserved B | Current groups |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 100 maps × 8 entries | 1077248 | 1077248 | 83968 | 109568 | 0 | 0 |
| One map × 800 entries | 1077248 | 1077248 | 119808 | 95232 | 94208 | 2 |
| 1,000 maps × 8 entries | 1077248 | 1077248 | 774144 | 1030144 | 0 | 0 |
| One map × 8,000 entries | 2138112 | 1077248 | 1069056 | 814080 | 851968 | 2 |

Allocated bytes count live buddy blocks; group-reserved bytes include grouped
live blocks and unused fragments. They overlap and must not be added. Backing
capacity is a grow-only high-water mark. Direct supplied handles are used for
the many-map lookup rows; an additional parent lookup is a separate cost.

## Payload separation and reclamation

Resolving a parent map's `(Cell<u64>, Blob)` handles and setting the scalar child
requests exactly 3473 read bytes and 408 write bytes with either a 1 KiB or
a 1 MiB blob. The timed operation requests none of the blob's contents. This
validates the handle-based representation, not arbitrary field projection inside
an opaque serialized record.

After warming one complete map lifetime, 256 further create/populate/retire/reclaim
cycles preserve allocated-block counts, allocated bytes, group counts/reservations
and logical/physical high-water marks. Live and retired resource counts return to
zero; 16,384 allocated bytes remain for the reusable descriptor directory.
Cleanup is included in the timed operation; no deferred cleanup debt is omitted.
This eight-entry trace remains compact. Its zero group counts do not qualify
promoted-tree group reclamation or fragmentation patterns.

## Controlled locality comparison

The [interleaved-map report](locality/REPORT.md) and [methodology](../locality.md)
compare automatic placement with a diagnostic shared-allocation wrapper using
the same revised Map representation. Three maps receive inserts in A/B/C order.
This isolates placement more closely than the historical layout comparison above.

| Placement | Value bytes | Contains: index B/op | Contains: payload B/op | Contains: distinct 4 KiB regions | Contains: distinct 64 KiB regions |
| --- | ---: | ---: | ---: | ---: | ---: |
| shared | 16 | 2480.0 | 0.0 | 268 | 26 |
| affinity | 16 | 2480.0 | 0.0 | 74 | 18 |
| shared | 1024 | 2480.0 | 0.0 | 214 | 33 |
| affinity | 1024 | 2480.0 | 0.0 | 82 | 24 |

That harness checks no unrelated B/C collection content is read for A-only work,
zero value payload bytes for misses/contains/key scans, and exactly the selected
value bytes for hits. Index bytes are invariant between 16-byte and 1,024-byte
values. Its aligned region unions are requested-address footprints, not IC faults,
cache misses or charged pages. A smaller whole-trace union may coexist with more
regions per operation; mixed-map access can have different tradeoffs. No timing
speedup is inferred from these tracing measurements.

## Matched IC samples

The [PocketIC harness](../../tests/ic/README.md) compares retained main-memory
and public stable64 adapters using the same current kernel/map format and app
API within that pair. The [recorded JSON](../../tests/ic/measurements.json)
contains exact workload/configuration, compiler/server data and Wasm hashes.
The recorded retained profile is `icrustmem-retained-wasm64-v1`.
There are **1 measured execution(s) per workload**, without confidence intervals.
Counters cover the entrypoint body, reopen and operation loop, excluding final
reply/tail and possible post-return costs. They are not cycles or complete
replicated execution charges.

Current IC app operations include Module root validation/encoding, whereas the
native matrix intentionally keeps its low-level kernel trace. Earlier IC runs
also differ in layout and/or app access path, so historical counter changes do
not isolate locality or memory width. Compare retained/stable64 within the
current matched pair and consult each archived run's configuration.

| Workload | Operations | Retained instructions/op | Stable64 instructions/op | Retained vs stable64 |
| --- | ---: | ---: | ---: | ---: |
| `ordered_insert_empty_map` | 256 | 130,101.6 | 152,284.9 | -14.57% |
| `bench_read_hot` | 1000 | 20,834.3 | 20,719.4 | +0.55% |
| `bench_read_varied` | 1000 | 29,884.6 | 29,802.8 | +0.27% |
| `bench_update_hot` | 1000 | 107,876.4 | 129,027.5 | -16.39% |
| `bench_update_varied` | 1000 | 111,439.2 | 132,590.4 | -15.95% |

Compared with the [pre-structural-schema IC snapshot](before-structural-schemas-20261015/README.md),
read counter changes range from -0.004% to -0.003%. Insert counter changes range from
-0.043% to -0.030%, and update counter changes range from
-0.049% to -0.033%. Operation traces remain the same, but root catalogs,
structural record fingerprints and fixture attachment binding changed.
The binary also includes a same-shape semantic-revision probe. This
comparison establishes the measured difference, not its cause.


Read counters regressed relative to the [archived Wasm64 run](ic-wasm64-before-locality-2026-10-15.json).
The following retained-backend comparison makes that regression explicit;
Module access, identities, Map representation and placement changed together,
so it does not attribute the increase to one feature.

| Read workload | Archived retained instructions/op | Current retained instructions/op | Change |
| --- | ---: | ---: | ---: |
| `bench_read_hot` | 11,651.8 | 20,834.3 | +78.81% |
| `bench_read_varied` | 12,501.3 | 29,884.6 | +139.05% |

These paired values describe this encoded layout and checked byte-access API.
They do not measure a future direct-field retained representation and cannot
establish that every collection or workload should use one backend.

## Remaining costs and scope

- The explicit 16,384-byte blob chunks in the native stress case need the next
  32 KiB buddy class once the 96-byte block header is included. `Blob::new`
  defaults to 16,000-byte chunks fitting a 16 KiB block; stress-case allocation
  numbers therefore do not describe that default.
- Metadata checks, extra value lookups, codecs, retention and transaction journals
  remain measurable costs. Separate index/value storage is not free.
- A group's unused reservation can preserve locality for future work but retains
  capacity until trimming/reclamation. Small-map and large-map policies should
  remain justified by both footprint and execution measurements.
- Native std::BTreeMap lacks persistent identity, schema, rollback and ownership
  obligations. Its rows are a nonpersistent reference, not an IC backend comparison.
- Adversarial keys/spatial distributions, fragmentation, complex sharing, migration
  under load, actual dirty regions, peak heap and complete execution costs need
  broader qualification. This suite does not benchmark Motoko/mo:fast or
  ic-stable-structures.
