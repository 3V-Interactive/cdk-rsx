# Shared Store and CDK optimization implementation

16 October 2026. All production changes and evidence are inside `icrustmem`;
neighboring repositories were read-only. The goal is competitive performance with
mo:fast while preserving one rooted, upgradable graph and concise module APIs.
The [mo:fast reference](2026-10-16-mo-fast-optimization-reference.md) explains the
compiler/runtime mechanisms and the conditions for a meaningful comparison.

This work changes common Store, codec and platform machinery. Collection search,
split and spatial algorithms remain unchanged. Format 6 replaces the previous
prototype outright: no compatibility reader, migration adapter or optional old
runtime is provided. Frozen application V1/V2 contracts still demonstrate the
intentional root upgrade model.

## Implemented mechanisms

| Layer | Change | Boundary preserved |
|---|---|---|
| Persistent allocator | Live-start bitmap replaces buddy-ancestor walks during access; 512 bytes fit in existing arena metadata. | Allocation/free/group/reclaim paths maintain authority; stale interior headers and reused incarnations remain invalid. |
| Store caches | First entry inline, bounded tree spill, cached immutable arena/page/owner locations, targeted block invalidation. | No payload cache or authority beyond its lifetime; dynamic namespace/owner/liveness checks remain. |
| Borrowed reads | Retained byte lending, reusable scope-local stable scratch and bounded whole-block decoding. | Size rejection precedes copying; nested reads cannot overwrite a borrowed buffer; references cannot escape. |
| Publication | Explicit `write_blocks` batches payload windows and optional metadata; common revision-only publication avoids full descriptor encoding. | Validate before writing, invalidate cursors before returning, preserve allocation/graph metadata; IC alone supplies rollback. |
| Initialization | Ordinary allocations accept an initialized prefix and zero the remaining requested payload once. | Every readable byte is initialized. Grouped allocations still use their existing initialization path. |
| Codecs | Stack encoding for declared fixed encodings up to 128 bytes; `EncodedBytes` stores owned encodings up to 32 bytes inline. | Exact stored bytes, codec bounds and reference visitation remain unchanged; large encodings retain owned vectors. |
| Stable adapter | Capacity read once per exclusive acquisition, updated after successful growth. | Failed growth preserves capacity; safe host access remains exclusive. |
| Transient allocator | Segregated bins and boundary tags, in-place realloc, and a free top extent outside the bins. | Fixed 14 MiB region, alignment/reuse/coalescing, async lifetimes and binary-startup reset boundary remain. |
| Application access | `MemoryContract` generates private typed field views, extended by `MemoryField`. | Exact versions, field privacy, query/write capabilities and current handle replacement remain enforced. |

The normal application operation is now, for example:

```rust,ignore
let listings = self.memory.listings()?;
let mut listing = listings.get(&id)?.ok_or(Error::NotFound)?;
listing.featured = featured;
listings.put(id, listing)
```

This selects decoding; it does not yet perform fixed-offset field access. The
canonical record framing is still scanned, and stable memory currently fetches
the complete record. Full-record `get`/`edit` remain useful for intentional
snapshots or mutations. Custom collections implement `MemoryField`; there is no
hardcoded collection-name whitelist. The old closure selector and redundant
Store lending method were removed.

Cell, Deque/Queue, HistoryRing, AppendLog, Map/Set, NodeStore, Blob and RTree adopt
these common primitives where appropriate. Ring eviction/append and Log pruning
carry one metadata/header state; discarded reference-free values skip decoding.
Map indexes and spatial nodes lend bounded bytes. Blob selects its index header
and requested slot rather than reading its whole directory node. Map mutation
keys use inline owned bytes. NodeStore inherits Map/Cell improvements.

A batch is not a complete-operation transaction. Splits, allocation, freeing and
reference adjustments can publish their own revisions. There is no undo buffer,
journal, destructor commit or second rollback mechanism.

## Why we ran two implementation passes

The first full IC cohort exposed a regression that native counters did not:
Map construction became 9–13% more expensive and NodeStore construction 25–29%
more expensive, despite substantially fewer backing requests. Sequence operations
and many reads improved. The complete intermediate evidence is retained in the
[phase-one report](../../archive/benchmarks/reports/bench-2026-10-16-163407.md); it is not the final result.

Two concrete causes warranted correction:

- Generic narrow-write publication encoded both old and new metadata and scanned
  for byte differences, even when only the revision changed. The final publisher
  uses known typed changes: revision-only writes are direct, allocation linking
  patches its known revision/head range, and general descriptor persistence
  encodes once. Saving bytes is useful only when its CPU cost is justified.
- The initial segregated allocator repeatedly removed, classified and reinserted
  the large remaining free extent during short-lived allocation. An actual IC
  probe measured immediate small allocation/free pairs at 833 instructions versus
  265 in the earlier favorable head-fit case. Keeping the free top extent out of
  the bins reduced that case to 274. Interior free space still uses bounded bins;
  this does not restore the old linear allocator. Mixed-lifetime and realloc
  cases are recorded separately in the
  [probe evidence](../../archive/artifacts/2026-10-16-store-implementation/allocator-probe/README.md).

The shared inline byte container additionally eliminates most per-key heap
allocations in Map mutation. It increases transient entry width, so the resulting
allocation count alone is not proof of an instruction or peak-memory win.

## Native structural evidence

The unchanged `store_trace` fixture uses native `System` allocation and an already
open Store with warm location caches but fresh access scopes. It excludes setup,
Store reopening and verification. It counts requests, including lent ranges;
these are not IC instruction counts, copied bytes or observed page faults.

| Operation | Backing reads before → final | Written bytes before → final | Heap allocations before → final |
|---|---:|---:|---:|
| Cell scalar get | 18 → 4 | 0 → 0 | 4 → 0 |
| Cell scalar set within capacity | 17 → 3 | 240 → 16 | 3 → 0 |
| Deque append within existing chunk | 32 → 6 | 352 → 72 | 3 → 1 |
| Map get in 10k entries | 77 → 16 | 0 → 0 | 8 → 1 |
| Map 32 gets in one scope | 1,579 → 359 | 0 → 0 | 147 → 16 |
| Map scalar replacement | 78 → 17 | 736 → 512 | 70 → 13 |

Map replacement requests 4,960 allocation bytes in the final trace versus 10,856
before; phase one requested 4,560 but performed 65 allocations. Allocation bytes
are cumulative requested sizes, not peak live heap or copied bytes. Reallocations
are counted separately in the CSV.

[Before trace](../../archive/artifacts/2026-10-16-store-implementation/store-trace-before.csv),
[final trace](../../archive/artifacts/2026-10-16-store-implementation/store-trace-final.csv),
[source fixture](../../../ver1/crates/cdk-rsx-bench/src/bin/store_trace.rs).

## IC measurements and qualification

The [final matched report](../../archive/benchmarks/reports/bench-2026-10-16-164814.md) compares the original
preserved baseline with the final implementation, not only the intermediate
attempt. It contains 336 Map/control observations and 846 other-collection
observations, with three trials per case. Every observation passed content or
result verification. All 168 upstream-control observations retain identical
instruction counts. Workloads, compiler, server, counters and control sources
remain fixed; source freezes cover building and measurement.

Selected changes in body instructions per unit at 100,000 entries (or payload
bytes for Cell) are:

| Operation | Retained | Stable |
|---|---:|---:|
| Map construction | -14.4% | -10.9% |
| Map insertion | -14.8% | -15.9% |
| Set construction | -25.6% | -22.4% |
| Deque construction | -26.7% | -26.8% |
| AppendLog construction | -28.3% | -28.4% |
| HistoryRing overwrite | -34.6% | -37.9% |
| NodeStore construction | -7.3% | -4.0% |
| RTree point hit | -22.3% | -18.5% |
| Cell growth | -49.3% | -48.2% |
| Blob 256-byte range | -22.4% | -19.6% |

Of 338 distinct RSX cases, 336 improved. The two regressions are stable NodeStore
removal: +1.0% at 10,000 entries and +3.5% at 100,000. These remain visible in the
report; no uniform performance claim follows. Native inspection shows NodeStore
removal delegates to Map, while its monotonically allocated node IDs produce a
different tree occupancy from the shuffled-key Map workload. Instrumenting
rebalance/free counts and touched regions is the next attribution experiment;
the wrapper is not proven to cause the regression. Source inspection also found redundant free-path
work: `free_member` validates an allocation before `free_raw` validates it again,
and grouped release resolves group metadata again. Passing a private checked
allocation proof and reusing scoped group access are shared follow-up candidates.
They must preserve liveness/control checks and be measured before adoption.

Dated reports retain full instruction, memory and historical-reference tables.
The whitepaper records mechanisms and limitations, without these new benchmark
numbers.

The final source passed `ver1/tools/check.sh` (688 successful native test
executions across overlapping configurations, 61 rejected build fixtures and
three rejected wasm64 fixtures), `ver1/tools/run-examples.sh` and
`ver1/tools/wasm-retain/smoke.sh`. Current proof flags and artifact hashes are in
the archived [application report](../../archive/artifacts/2026-10-16-store-implementation/final-apps.json)
and [low-level IC report](../../archive/artifacts/2026-10-16-store-implementation/final-ic.json).

Targeted reviews and tests cover forged interior headers, all metadata fields,
wrong/retired handles, duplicate reference pins, disposal during Ring overwrite,
revision overflow, bounded malformed-node reads, nested scratch, private/query
field access, encoded-byte boundaries, allocation fragmentation and realloc
failure. The rebuilt applications also passed async cleanup/quiescence checks;
the low-level upgrade suite proved DTS isolation and whole-execution rollback
across both arenas.

## Remaining work and experimental direction

These changes do not make the Store equivalent to direct managed-object access.
Ordinary primitives still perform cache lookups; complex mutations still decode
owned node representations; grouped allocation still initializes before payload
publication. Stable node reads can copy bounded unused capacity. A richer checked
resource/block capability and genuinely selective record I/O remain candidates.

Logical locality diagnostics show why counting fewer requests is insufficient.
For 32 separate reads of one interleaved 10k-entry Map with 16-byte values and
allocation groups, requests fell from 2,432 to 512 while the union of requested
64-KiB regions remained 39. The sum of each operation's region footprint remained
190. These native source-region unions do not establish actual replica faults or
charges. Metadata includes allocation headers sharing payload regions, so the
categories cannot be summed as independent costs. See the mo:fast reference for
the IC-region investigation. A new isolated
[region probe](../../archive/artifacts/2026-10-16-store-implementation/region-probe/README.md)
ran 378 verified calls on the exact benchmark PocketIC 16 binary. In that probe,
a retained region's first read adds 80,000 instructions over repeat reads; its
first write adds 160,000 over repeat writes. An initial eight-byte stable read
per region follows the inexpensive first-access path, but rereading those same
addresses maps the regions: 64 regions cost 4,909 instructions initially and
5,124,909 on repeat within the same execution.

That result makes bounded header/payload coalescing a concrete experiment. It
does not prove a current Store attribution or make a 64-KiB page cache free:
copying, destination tracking, scratch capacity and invalidation have costs.
Stable first-access tracking distinguishes 4-KiB pages; arena magic and live bits
occupy different such pages, even when they share a 64-KiB region. Merely reading
both does not establish the repeated-address effect. Allocation headers and
nearby payloads often share one 4-KiB page and deserve a controlled combined-read
comparison. Dense authority metadata and host acquisition remain further
experiments, not implemented layout changes.

Future experiments should prioritize measured shared costs: hot metadata locality,
scoped resource proofs, host acquisition overhead and direct byte views. Any
centralized metadata layout needs the same stale-handle authority and locality
measurements across independent modules and both backings. An allocator or
compiler plugin is an option when evidence supports it; neither a general Rust
GC nor changes to IC async execution are prerequisites for this work.

Archived mo:fast numbers are targets, not a controlled head-to-head: PocketIC
versions, storage lifetime, setup and counter boundaries differ. Matching or
beating them requires a fresh comparable cohort and sustained cleanup-inclusive
workloads, not interpreting a native counter reduction as parity.
