# Small sequence gates after Map construction

The new cold backing region is the **first chunk slab**, not a remote pool control or a remote index. The baseline buddy allocator fits the first sequence chunk into a small hole in the already used root/metadata region. The fixed 4 KiB pool slab instead lands two 64 KiB regions from that root region. Fewer writes and successful slot reuse therefore do not guarantee lower IC instructions for these tiny calls.

This native diagnostic reproduces the mutation-gates fixture: one root, an opaque Workload child containing Map and Deque, sequential Map construction to 100,000 entries in 512-entry calls, followed by Deque construction to 256 entries. It imports the exact Workload implementation and memory definitions from the gate fixture. Each measured call opens its prepared snapshot and uses the normal Actor/scoped service API. The three prepared states are full, drained by 15, and completely drained. Both retained and stable placements are tested. Full sequence contents are checked before and after; all 12 before/after physical allocation pairs match all three actual PocketIC samples.

These are ordered backing requests, **not observed IC page faults or a causal instruction-cost breakdown**. The changed ranges strongly explain the qualitative IC pattern, but an IC instrumented or allocation-placement intervention is needed to prove how much of the delta comes from page handling. Native code has no Candid or Wasm runtime work.

## Results and access counts

Body instructions are from `../../mutation-gates/results.json`, three identical repetitions per case. Read/write counts cover the inner Workload operation, including scoped module field admission. The root/open phase is separately recorded in every CSV: 28 reads, no writes, 1,116 baseline bytes and 1,132 final bytes. It touches retained region 256 and stable region 0. Finalization generates no additional backing requests in these cases.

| Prepared state and operation | Placement | Baseline body | Final body | Baseline inner reads/writes | Final inner reads/writes | Baseline inner read/write bytes | Final inner read/write bytes |
|---|---|---:|---:|---:|---:|---:|---:|
| 256 entries, pop once | Retained | 190,554 | 270,815 | 7 / 2 | 7 / 2 | 649 / 56 | 681 / 56 |
| 256 entries, pop once | Stable | 352,524 | 352,780 | 9 / 2 | 9 / 2 | 665 / 56 | 697 / 56 |
| Drain 15, pop once | Retained | 367,344 | 361,783 | 21 / 16 | 17 / 10 | 1,246 / 514 | 1,235 / 176 |
| Drain 15, pop once | Stable | 367,895 | 522,873 | 23 / 15 | 19 / 10 | 1,262 / 506 | 1,251 / 176 |
| Drain 256, insert 256 | Retained | 198,228 | 361,259 | 17 / 15 | 19 / 10 | 723 / 562 | 1,571 / 432 |
| Drain 256, insert 256 | Stable | 359,643 | 522,407 | 19 / 16 | 21 / 10 | 739 / 570 | 1,587 / 432 |

Retained backing offsets below are relative to Store. Physical retained offset adds 16 MiB + 64 bytes, so Store offsets below 65,472 lie in physical 64 KiB region 256. Stable physical offsets equal Store offsets. Region numbers are reported separately for each backing.

## First pop: only the first chunk moves

The two writes are the head slot index in the 64-byte sequence header and the resource's metadata publication. There is no index access or pool control access on this path.

| Placement | Baseline value read | Final value read | New physical region |
|---|---|---|---|
| Retained | 33,520, 8 bytes, region 256 | 151,856, 8 bytes, region 258 | Retained 258 is read, not written |
| Stable | 30,448, 8 bytes, region 0 | 131,376, 8 bytes, region 2 | Stable 2 is read, not written |

The request counts are identical. Two resource descriptors are 16 bytes larger each in the final implementation, explaining its 32 additional inner read bytes. The retained IC body rises 80,261 instructions; the stable body rises only 256. This is consistent with backend-specific page handling, rather than a newly added allocator action or index traversal.

## Drained reuse: the reused slot is outside the warm region

The baseline creates one 512-byte physical allocation in a small, warm-region free hole. The final pool reuses an existing slot, with zero physical allocation delta. Its relevant ordered actions are:

| Action | Final retained Store offset | Final stable offset | Region |
|---|---:|---:|---|
| Read 256-byte stride pool control | 34,656, 64 bytes | 30,304, 64 bytes | Root region |
| Read 272-byte stride pool control | 33,888, 64 bytes | 30,048, 64 bytes | Root region |
| Read `C_ACTIVE` | 33,936, 8 bytes | 30,096, 8 bytes | Root region |
| Read chunk slab metadata | 151,648, 64 bytes | 131,168, 64 bytes | Retained 258 / stable 2 |
| Write slab free bitmap | 151,672, 8 bytes | 131,192, 8 bytes | Retained 258 / stable 2 |
| Read and clear `C_EMPTY` | 33,928, 8 bytes | 30,088, 8 bytes | Root region |
| Initialize chunk links and value capacity | 151,712, 16 + 256 bytes | 131,232, 16 + 256 bytes | Retained 258 / stable 2 |
| Update global slot counters | 208 and 216, 8 bytes each | Retained 208 and 216 | Retained root region |
| Write inserted value | 151,856, 8 bytes | 131,376, 8 bytes | Retained 258 / stable 2 |
| Publish sequence header and resource metadata | Header 30,560; descriptor 45,688 | Header 28,768; retained descriptor 45,688 | Root region |

Both pool control blocks and the global counters are already local to the root region. The extra read work includes looking through the two stride classes; unifying the 256-byte index and 272-byte chunk class could remove one control traversal. It cannot remove the cold chunk slab access, which dominates the qualitative regression. The baseline initializes a chunk at 33,376 retained / 31,328 stable, entirely in its warm region. Final body increases about 163,000 instructions despite no new physical allocation.

## Chunk boundary pop: fewer writes, a different region written

After draining 15, the next pop empties the first half-used chunk. In final stable placement:

- The old chunk value is read at 131,496; its links are read at 131,232.
- The next chunk's backward link is cleared at 131,504.
- The radix index entry is read/cleared at 135,456; its 256-byte index node is read at 135,328.
- The old slab is validated at 131,072 and its free bitmap is written at 131,192.
- Pool control validation stays at 29,952 in region 0; global counters stay in retained metadata.

All sequence chunk and index accesses above fit stable region 2. The baseline stable path performs more requests but all its payload, bitmap and allocator writes stay in stable region 0. Final therefore introduces a write to stable region 2; actual body instructions increase 154,978.

For retained placement, the final chunk and index also fit region 258. The baseline already dirties retained region 258 when it writes the global buddy free-list predecessor at offset 154,184, even though its first chunk and index are in region 256. This explains why simply counting final's remote region does not predict a retained regression: baseline already has a remote write here. Final actually improves the retained body by 5,561 instructions.

## Implication for the next experiment

Sharing an index/chunk allocation class may reduce control traversal and improve larger sequence locality. It is unlikely to fix these three tiny gates: the first chunk slab is allocated before the first index, and the index is already in the same 64 KiB region in the boundary case. The first-pop path never touches that index.

A fix for these gates must change **initial slab placement or initial pool granularity**, or reduce the cold-region cost elsewhere. Candidates include smaller first slabs that fit the same warm holes used by buddy allocations, or an explicit initial locality reservation near the collection header. Both have tradeoffs: small slabs add control/header overhead; reserving space for empty collections increases baseline memory. This diagnosis does not select or implement either policy. It also does not justify dropping pooling: the final implementation removes allocation/free work and wins other sequence workloads.

The pool class lookup, descriptor re-reads and per-slot statistics remain independent CPU/read-count opportunities. Measure them separately from placement so a reduction in requests is not mistaken for an IC performance guarantee.

## Evidence

`comparison.json` contains machine-readable phase counts and matched IC medians. Each `*-deque-*.csv` preserves request order, phase, exact backing and physical offsets, 4 KiB/64 KiB region ranges, and the first 96 requested/written bytes. `manifest.json` records fixture, production and executable hashes. Production Store and derive source hashes match before/after the run. No production code or Wasm was changed or rebuilt by this diagnostic.
