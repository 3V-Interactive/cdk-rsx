# Database layout experiments: IC review

21 October 2026. Read-only review of neighboring IC sources and the four
prototype lanes. This note separates source hypotheses from independently checked measurements;
canonical build/run receipts own qualification. MAIN starts at `9be1a6b3`. The selected stable control is
`bb5712ad5a7ebeead54ff4753d3d64dca4cd1d76ef2d7143ea3beaf2178d3ca6`:
551,179,449,765 complete Heavy16 instructions and 93 complete rounds. Native
control `b3278537c633cd4e0db76c3e26dc0a681bd27197b37d3a3179d31887ad7a6e3b`
uses 105,264,785,076 instructions and 49 rounds. Both passed the five lifecycle
cases. Existing qualified receipts remain authoritative.

## IC constraints verified in local source

There are three distinct geometries: SDK cache segments default to 4 KiB,
logical stable access tracking uses 4 KiB pages, and deterministic native
access/dirty charges cover aligned 64 KiB regions. A nonempty `stable64_read`
uses the direct PageMap read only when **every** overlapping logical page was
untouched in that physical execution. One prior logical read/write makes the
whole request use native stable-memory copy. Mapping an adjacent page in the
same 64 KiB native region does not itself set this page's logical access bit.

The direct path avoids mapping the stable source into the native tracking
memory. It still copies the requested bytes into heap, pays `20 + length`
instructions for the stable replacement, and can trigger heap access/dirty
charges. Native access and dirtying each charge 16 × 5,000 = 80,000 instructions
at the current subnet defaults, once per affected region per physical execution.
A later read of an already mapped region may incur no new source-region fee.
These are source/default semantics, not a claim that an individual avoided API
call saves 80,000 instructions. New callbacks/messages begin new epochs; DTS
resumption preserves the existing execution epoch.

Verified files under read-only `/srv/shared/ic`:

- `rs/embedders/src/wasm_utils/system_api_replacements.rs:497`: wasm64 replacement,
  including zero-size return, logical bytemap test, marking, and direct/native copy.
- `rs/embedders/src/wasmtime_embedder/system_api/stable_memory.rs:30`: direct
  PageMap buffer read into a checked heap destination.
- `rs/memory_tracker/src/deterministic.rs:339`: native 64 KiB access/dirty charges.
- `rs/config/src/subnet_config.rs:142` and
  `rs/embedders/src/wasmtime_embedder/system_api_complexity.rs:100`: defaults.

The source checkout is explanatory material, not recovered build provenance for
either PocketIC binary. Full qualification remains on pinned old binary
`1fc9e6f58f7b329a0deb0c1944306a74625293fa56decf9df653ba8ec41fa45c`, API
42653, with the frozen v1 host in `rrt/tmp/explain-20261021/worktrees/cache-reuse`.
New binary `2e1dae35a83d8169533630c06fb0a7cb4086f71fa10fa60a5fd4137ea5f3672f`
and viewer 8091 supply separate diagnostics. Its retained trace budget does not
fit ordinary whole Heavy16 traces: use bounded windows and report truncation.
See [the earlier semantic audit](../2026-10-21-explain/ic-semantics.md).

## Transferable database mechanisms

| Primary source | Mechanism | Target-specific hypothesis |
| --- | --- | --- |
| [InnoDB file-space management](https://dev.mysql.com/doc/refman/8.4/en/innodb-file-space.html) | Small segments take individual pages before whole extents; each index separates leaf and nonleaf allocation. | A lazy 4 KiB owner chunk can reduce unrelated logical overlap. Contiguous disk placement is not an IC benefit by itself; unused owner reservations can enlarge the footprint. |
| [PostgreSQL replacement implementation](https://doxygen.postgresql.org/freelist_8c_source.html) | CLOCK skips pinned buffers and ages usage counts; strategy rings protect shared buffers from bulk access. | Cheap bounded admission/aging may reduce refills. IC has no multithreaded contention benefit; metadata updates and scans consume Wasm and heap charges. |
| [S3-FIFO authors' description](https://s3fifo.com/) and [InnoDB midpoint insertion](https://dev.mysql.com/doc/refman/8.4/en/innodb-performance-midpoint_insertion.html) | Probation separates one-use pages from reused data; lazy promotion avoids moving entries on every hit. | Header/payload accesses to one segment must not make every scan page hot. A miss-generation reuse heuristic is an adaptation requiring its own measurements. |
| [SQLite file format](https://www.sqlite.org/fileformat.html) | Separate leaf/interior formats, bounded fanout, cell pointers and payload overflow. | Omit unused child planes in leaves and consider dense key planes; avoid adding costly copies or lookups merely to imitate an on-disk format. |
| [WiredTiger page tuning](https://source.wiredtiger.com/develop/tune_page_size_and_comp.html) | Distinguishes in-memory pages, internal/leaf disk pages and allocation blocks, with workload-specific sizes. | Treat fanout, encoded bytes and allocation span separately. A larger charged region is not a reason to read 64 KiB. |
| [LMDB source](https://raw.githubusercontent.com/LMDB/lmdb/mdb.master/libraries/liblmdb/mdb.c) | The writer keeps allocation frontier/free-page working state and first reuses its loose pages; allocation metadata is published at commit. | Decode allocator anchor state once within its valid lifetime, with exact finish/discard rules. Preserve current LIFO reuse unless measurements justify another policy. |
| [MDBX internals](https://libmdbx.dqdkfa.ru/docs/en/deep-dive/internals.html) | FIFO/LIFO chooses eligible GC records; LIFO can keep a short hot reuse loop. Snapshot eligibility still gates reuse. | Reuse/locality is useful inspiration; IC atomic rollback and this Store's owner lifetimes supply different correctness boundaries. Do not import MVCC, WAL or journal machinery. |

These are design inferences, not claims that any database's published speedup
transfers to this single-threaded, metered workload.

## Initial implementation review targets

The current coherent cache keys physical stable segments, so different maps
sharing a resident segment already share its stable read. Its 4 KiB fills use
64 KiB pooled heap backing; clean segments can survive committed frames. Owner
isolation helps only when it changes actual miss/refill overlap or locality.
It can also remove useful packing. Cache misses still load 4 KiB when a
collection asks for fewer bytes; partial reads mostly change local copies and
decoding while resident.

- **Owner chunks:** lazy group identity, bounded partial-chunk bookkeeping,
  no extra group lookup for ordinary node reads, immediate empty-chunk reuse,
  and complete group retirement. Include the 16-byte arena header in alignment
  arithmetic: requesting 4,096 payload bytes would round to an 8,192-byte span.
  Reusing a group or chunk must invalidate stale generations and never allow
  cross-owner slot reuse while an owning handle remains live.
- **Cache policy:** bounded victim scans with pin checks, initialized pooled
  bytes, dirty flush before recycle, all-pinned scoped fallback, query discard,
  raw-write invalidation and complete transient teardown before KEEP. Count
  metadata and promotion work, not only hit ratio. Keep ghost metadata bounded
  if a ghost queue is introduced.
- **Node layout:** current `Map<u64,u64>` has 1,016 payload bytes plus a 16-byte
  arena header, rounded to a 2,048-byte slot. Omitting unused leaf children can
  cross a real size-class boundary. Validate node kind/count before deriving
  lengths; retain selected child validation, pure codec behavior, scoped pins,
  owning-key semantics and owned iterator frames. Larger fanout trades tree
  depth against structural decode/encode work.
- **Decoded allocator anchor:** stable bytes remain authoritative between
  committed frames; publish dirty anchor fields before final segment flush.
  Unscoped mutations publish synchronously. Discard, query completion, reopen,
  raw writes and KEEP must never expose stale cached generation/free-list state.
  Necessary dynamic bounds/generation checks remain after load validation.

Read-only draft reviews found no identified blocker in the cache policy,
decoded allocator anchor, or dense-prefix map layout. This is a source review,
not execution qualification. The cache author corrected an admission-quality
edge: after the main queue proves entirely pinned, an unpinned probation entry
is now evicted directly instead of being promoted after that queue was scanned.
Victim scans remain bounded, and a truly all-pinned cache still uses scoped
scratch. Clean cache and decoded allocator state survive committed writable
frames; queries/discard clear them. The allocator's one-time open read increases
from 80 to 1,352 bytes. Map kind/count validation precedes prefix sizing; mutable
map borrowing protects value offsets while an Edit exists, and iterator frames
continue to own their bytes. The collection source-policy hash includes the
changed interpretation.

Two findings would matter in a future owner-page integration; this round does
not integrate that candidate:

1. Grouped-slot generation must use the decoded allocator's single generation
   authority. Direct `GENERATION_AT` writes beside that cache would leave stale
   decoded state and could duplicate generations.
2. Owner chunks now have a 64-byte prefix and at most 4,016-byte slot payloads.
   A cap-31 scalar node rounds to a 1,088-byte grouped slot, three per chunk;
   a cap-61 node rounds to 2,048 bytes, only one per chunk after the prefix,
   versus two ordinary 2,048-byte arena slots per 4 KiB. The current packed
   format retains fixed allocation length within each map, so the earlier
   concern about different leaf/interior group spans no longer applies.

Performance selection requires complete matched Heavy16 work and settings,
exact artifact/source identities, instructions including tail, rounds/latency,
heap/stable size and page charges, zero traps/errors, and existing ownership and
lifecycle gates. Fewer heap-page instructions do not mean pure replica CPU
savings; subtracting heap fees still leaves stable/API/bulk costs. Reuse the
qualified controls, and record each lane's result before combining candidates.

## Matched results and independent checks

All ten candidates below independently match the control's complete configuration
object, old PocketIC binary hash, ordinary empty feature set and installed-module
build identity. This includes 16 canisters, the unchanged 500M cooperative budget,
batching/concurrency/callback limits, DTS and complete primary-plus-tail scope.
Memory figures are summed linear-memory capacity after drain, not live allocator
bytes; page fees can change while capacity stays identical.

| Candidate | Complete instructions | Included heap-page fees | Complete rounds | Admission latency p50/p95/max |
| --- | ---: | ---: | ---: | --- |
| Selected control | 551,179,449,765 | 68,119,920,000 | 93 | 37.2 / 46.2 / 48.6 s |
| Geometry A | 554,284,920,348 | 67,112,960,000 | 92 | 38.4 / 46.8 / 50.4 s |
| Inline allocator metadata | 536,259,108,689 | 68,009,600,000 | 91 | 36.0 / 46.2 / 50.4 s |
| Cache admission/CLOCK | 557,207,819,147 | 72,176,000,000 | 90 | 36.0 / 46.2 / 49.2 s |
| Packed prefix, cap 31 | 530,078,996,146 | 68,018,560,000 | 87 | 31.8 / 43.2 / 46.8 s |
| Packed prefix + geometry A | 528,816,307,239 | 67,484,160,000 | 94 | 38.4 / 46.8 / 50.4 s |
| Hot/cold allocator | 538,389,706,629 | 68,176,400,000 | 88 | 34.2 / 43.8 / 48.0 s |
| Packed prefix + hot/cold | 514,236,679,640 | 66,599,600,000 | 88 | 35.4 / 43.8 / 47.4 s |
| Owner pages | 557,534,319,460 | 68,484,880,000 | 90 | 36.0 / 45.6 / 49.2 s |
| **Packed prefix + inline metadata** | **514,077,364,944** | **67,071,600,000** | **85** | **31.8 / 41.4 / 43.8 s** |
| Packed prefix + fanout + hot/cold | 517,704,684,152 | 66,951,200,000 | 84 | 31.2 / 42.6 / 45.0 s |

Independent verification checks every source byte against exact Git blobs,
every output length/hash, all 16 compressed and decompressed trace hashes,
sequence uniqueness/order, every row's heap-page equation, per-cell and global
replicated sums, primary plus tail, 13 exact normalized work counters and
finished maintenance. All have 18 outputs and 603 build inputs except owner
pages (605 inputs). Every run completes 19,200 workflows / 594,000 steps /
202,800 attempts / 180,000 endpoint messages / 360,000 frames / 27,600 blocks,
with 1,024 canonical block samples and zero traps, rejects or reoffers.

Receipts are `rrt/tmp/db-layout-20261021/<run>-build/manifest.json` and
`<run>-heavy16/heavy16-audit.json`; each audit preserves full artifact/result
hashes. Abbreviations here do not replace those exact identities.

| Run | Exact source freeze | Installed artifact prefix | Independently checked raw rows |
| --- | --- | --- | ---: |
| `page-a` | `f606845b` | `eb9d295a` | 45,830 |
| `metadata` | `650d05ba` | `3f49eb85` | 45,689 |
| `clock` | `c9034dda` | `d224feb9` | 45,925 |
| `prefix` | `e553ec7d` | `caee0980` | 45,655 |
| `page-ab` | `b6cc99fb` | `72dc2df4` | 45,627 |
| `metadata-hot-cold` | `6944e48d` | `dc85be2b` | 45,724 |
| `prefix-metadata` | `be3435f8` | `dc2f6511` | 45,302 |
| `owner` | `43a4710d` | `71bd3fae` | 45,975 |
| `prefix-inline` | `9570bd50` | `35966b9b` | 45,310 |
| `prefix-fanout-metadata` | `a44164db` | `64719618` | 45,409 |

Prefix plus inline metadata is selected under the complete-instruction priority:
37,102,084,821 fewer instructions (**−6.73140%**), 85 versus 93 rounds, and lower
median/p95/maximum admission latency. Included heap fees fall 1,048,320,000;
the residual falls 36,053,764,821 and still includes stable/API/bulk costs.
Heap capacity stays 269,484,032 bytes; stable capacity falls 4,063,232 bytes to
288,620,544. Physical calls fall from 2,786 to 2,571. The exact selected branch
artifact is `35966b9b238d1157207344d98b4db43e17c228b88de274fd8fd8f7d3d187cbaa`;
result SHA is `d25269da3af9577854ed389b88806b10dc75555a2721e66e5317a95945c2ebb4`.

The hot/cold combination costs another 159,314,696 instructions and is slower
on all three latency metrics, though its stable capacity is 851,968 bytes lower.
The final added-fanout combination costs another 3,627,319,208 instructions;
its median is 0.6 seconds better but p95/maximum are 1.2 seconds worse.
The selected inline combination's separate populated probe regresses 1.9265%
on diagnostic `2e1…`; preserve that tradeoff in [probe notes](probe-results.md).
It does not override the requested Heavy16 priority. Component savings are not
assumed additive, and source changes alone do not attribute the residual bill
to pure CPU, copies or individual optimizations.

The owner candidate's native 64-slot query screen improves 288 to 120 provider
fills and 144 to zero repeated logical reads. Its 10 to eight unique 64 KiB
address regions are a footprint proxy, not measured native mapping/charges;
reads begin after reopen and there are no writes in that screen. Full default
256-slot Heavy16 instead regresses 1.15296%, with only 65,536 fewer stable bytes.
The populated probe's larger benefit remains useful scoped evidence, not a
generic full-workload win. CLOCK similarly regresses 1.09372% despite fewer
rounds. These prototype outcomes do not reject their database mechanisms in
general. No owner integration or new engine architecture is selected this round.

Read-only composition checks prove all six selected runtime/test files exactly
match `e553ec7d` plus `650d05ba`; hot/cold and added-fanout combinations likewise
match their frozen components. Owner `43a4710d` changes only current 40-byte
carrier consumers/checks relative to reviewed `75361d00`. Group/slot lifetime,
full/partial lists, stale identities, one-slot chunks, cache segment extremes,
resize and native-host rollback were reviewed; unused grouped class 127 is
rejected. No selected source-review blocker remains.

The standalone metadata artifact `3f49eb85` passed all five lifecycle checks;
independent result review confirms four drained cells, exact retry bytes, no
workflow/transport failures and expected rejection of KEEP with pending work.
Its result SHA is `670efa78769e64382ff3515a5a14632b00aa5a555bf6f815d388d269376537a5`.
Actual MAIN stable `82c14c8e` then passed the full 514,077,364,944-instruction
workload and all five lifecycle checks. Its 603 archived source inputs and 18
outputs were independently checked against the exact selected source. All 25,599
replicated rows match the selected branch after excluding global sequence IDs;
query row distributions differ but their aggregate fees/instructions match and
are excluded from the billed result. Observed complete cycles differ by 92.
Native `5db03f36` also passes all five lifecycle checks; its protection receipt
matches 14 audit vectors, 67 workload vectors and 25,091 replicated rows excluding
sequence IDs against the accepted control. These projections do not claim every
raw query row is identical. Exact receipts are linked from `selected-main.json`.
