# V1 measurement report

These measurements exercise the implemented kernel and collections. They are
evidence for specific operation traces, not a production throughput promise or
a general claim that this implementation beats Motoko or other persistence libraries.

## Native measurements

The recorded matrix contains 32 rows, each with 1 discarded warmup(s) and
5 fresh-state samples. The table below uses the median. Timing includes the
CountingMemory instrumentation and native transaction journals; it excludes
setup and post-operation verification. Build inputs stayed unchanged during the
recorded build/run. Read/write bytes are requested byte ranges, not IC page
counts or instructions. See the [methodology](../../../docs/benchmarks.md),
[raw samples](native/samples.csv), [full summary](native/summary.csv),
[environment and executable hash](native/environment.md), and
[source fingerprints](native/source-after-run.sha256).

These native results predate the wasm64 platform conversion. Their recorded
snapshot remains available; the platform crate changed afterward, while the
native benchmark and core storage/collection code stayed unchanged.

| Workload | Median µs/useful operation | Read calls/op | Read bytes/op | Write bytes/op |
| --- | ---: | ---: | ---: | ---: |
| Singleton map get, fresh view | 0.308 | 17.000 | 668.000 | 0.000 |
| 1,024-entry map get, fresh view | 0.639 | 45.000 | 3632.000 | 0.000 |
| 1,024-entry map get, shared view | 0.344 | 3.044 | 3072.419 | 0.000 |
| 10,000-entry map get, fresh view | 0.759 | 60.000 | 4635.000 | 0.000 |
| Map insert, separate transaction | 3.699 | 128.307 | 6758.238 | 1213.116 |
| Map replace | 3.004 | 139.000 | 7096.750 | 825.750 |
| Map delete | 7.004 | 253.668 | 12982.067 | 1897.233 |
| Deque push/pop | 0.630 | 76.749 | 2454.681 | 607.861 |
| History-ring append/evict | 1.345 | 163.012 | 5513.107 | 1329.607 |
| Complete paginated R-tree query | 7.125 | 575.977 | 23742.219 | 0.000 |
| Complete eight-entry map lifetime | 13.888 | 1138.000 | 33324.000 | 6480.000 |

The complete-lifetime row includes creation, eight puts, retirement and finished
reclamation. It is not a single map-operation latency. The deque row divides by
both pushes and pops; the R-tree row divides by complete queries, including all
four-result continuation pages.

## Findings

1. **Descriptor and block checks matter.** An early exploratory 1,024-entry get
   requested 428 reads/8,113 bytes. Validation-preserving descriptor-page caching,
   avoiding repeated arena checks, and immutable-view metadata caches reduced
   the current fresh-view trace to 45 reads/3632 bytes. The initial run was exploratory and does not
   have the final source provenance, so its timing is not a controlled regression
   comparison. The final fresh/shared-view rows are measured from one binary.

2. **Independent compact roots work well for this local-key trace.** One thousand
   eight-entry maps read 668 bytes per lookup, compared with
   3632 for one 8,000-entry map holding identical logical values.
   Both produce the same checksum. These lookups start with an available handle;
   an extra parent lookup, global ordering or a different key distribution can
   change the outcome. The result supports compact small maps, not a universal
   ranking of independent and shared trees.

3. **Control writes do not scale with unrelated payload size.** Resolving a parent
   map's `(Cell<u64>, Blob)` handles and updating its scalar child requests exactly
   3738 read bytes and 408 write bytes with either a 1 KiB or a 1 MiB blob.
   The bytes inside that immutable blob are never requested by the timed mutation.
   This validates this handle-based layout; it does not imply automatic field
   projection for arbitrary serialized Rust records.

4. **Reclamation pays its full cost and reuses storage in the churn trace.** After
   warming one map lifetime, 256 further complete lifetimes preserve the exact
   allocated-block count, allocated bytes and logical/physical high-water marks.
   Final live and retired counts are zero; 16,384 allocated bytes remain for the
   reusable descriptor directory. No growth occurred in the timed churn window.

5. **Batching is not automatically faster.** The insert-batch rows reduce commit
   metadata writes, but larger native journals and host allocation behavior can
   offset that saving. Use measured execution budgets, not an assumption that
   the largest batch is best.

## Matched IC samples

The separate [PocketIC harness](../../../tests/ic/README.md) runs the same kernel/map
format over retained main-memory and public stable64 adapters. Both current
variants are wasm64 and use the pinned nightly/compiler recorded in the JSON. The
[recorded JSON](../../../tests/ic/measurements.json) contains exact workload details,
compiler/server/profile data, Wasm artifact hashes and raw counters. These are
**1 measured execution per workload**, without confidence intervals. They are
entrypoint-body `performance_counter(0)` differences, including reopen and the
operation loop, but excluding final reply/tail and possible post-return costs.
They are not cycle charges or whole replicated execution measurements.

| Workload | Useful operations | Retained instructions/op | Stable64 instructions/op |
| --- | ---: | ---: | ---: |
| `ordered_insert_empty_map` | 256 | 80,099.1 | 94,829.8 |
| `bench_read_hot` | 1000 | 11,651.8 | 11,643.6 |
| `bench_read_varied` | 1000 | 12,501.3 | 12,508.4 |
| `bench_update_hot` | 1000 | 65,169.8 | 79,544.4 |
| `bench_update_varied` | 1000 | 68,466.6 | 82,841.4 |

The inspected read samples are effectively tied. Retained writes use fewer
sampled instructions in this profile, but that is a narrow result: both paths
still use the same encoded layouts, checked byte-access API and codec work.
This does not measure a future generated direct-field retained representation,
and cannot establish that every collection or workload should use retained memory.

The [earlier wasm32 samples](ic-wasm32-2026-10-15.json) are retained as historical
measurement evidence. Do not interpret their difference from this table as a
controlled wasm32/wasm64 comparison: the compiler, generated code, growth path
and platform profile changed. IC wasm64 metering also has different costs; see
the [implementation research](../../../research/wasm64.md). The current read samples
are within 0.1%; retained insert/update samples use about 15.5–18.1% fewer counted
instructions than the same wasm64 kernel over stable64.

## Remaining costs and gaps

- The buddy allocator's block header changes payload packing. A 16,384-byte blob
  chunk plus its 96-byte allocation header consumes the next 32 KiB size class.
  The explicitly chosen 16,384-byte-chunk benchmark exposes this overhead; payload
  sizes that fit the allocator class should be measured separately. The new
  `Blob::new` default chooses 16,000-byte chunks, which fit a 16 KiB block with
  that header. This benchmark intentionally retains the explicit 16,384-byte
  stress profile; its allocation figures do not describe the new default.
- The first small collection grows a roughly 1 MiB arena. Collections then share
  it; the reported physical capacity is not a per-map requirement.
- Metadata checks, leaf copies/decoding, reference bookkeeping and native journals
  remain substantial costs. Retained backing alone does not remove this machinery.
- Native std::BTreeMap rows are deliberately nonpersistent and have no journal,
  schema or ownership obligations. Their timing is a reference, not an IC comparison.
- Cold query behavior, long/variable keys, complex sharing graphs, adversarial
  spatial distributions, fragmentation, migration under load and real whole-message
  costs still need broader qualification. The native harness does not measure
  peak heap, actual dirty regions, cycles, Motoko/mo:fast or ic-stable-structures.

The next performance work should follow measured profiles while preserving owner,
stale-handle, rollback and reclamation checks. A smaller native number obtained by
removing those obligations would not be a valid improvement to this design.
