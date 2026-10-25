# IC review of the new collection qualification

This phase follows optimization commit `3c6aacb`. Its new collection measurements
are separate from the frozen 014045 optimization report. The
[memory cost model](2026-10-17-ic-memory-cost-model.md) and
[collection source review](2026-10-17-new-collections-papers.md) provide the
background for the new actual Wasm results.

The completed [022339 matrix](../../archive/benchmarks/results/2026-10-17-022339/merged/api.json.gz)
contains 8,820 samples: 2,940 cases, three trials each, with exact repetition of
both instruction intervals. Raw SHA-256:
`5af6edcd490df6e8cfcde890573e8324f98213689f72e5ebfddf1997279fd9d1`.
The [summary](../../archive/benchmarks/reports/bench-2026-10-17-022339-summary.md) presents the main results;
the [generated report](../../archive/benchmarks/reports/bench-2026-10-17-022339.md) has every case and memory
counter. The phase is accepted after the
[independent data, provenance and qualification review](2026-10-17-new-collections-review.md).
This is the first absolute baseline for the four new families, not a before/after
algorithm comparison.

## SDK reply bounds and the IC are separate limits

The first full 100k Hash survivor verification query exceeded the SDK reply
envelope, despite its estimated reply fitting the IC transport limit. The
[021407 smoke receipt](../../archive/benchmarks/results/2026-10-17-021407/execution.json) records
the failure for HashMap and HashSet in both backings; the
[first worker log](../../archive/benchmarks/results/2026-10-17-021407/workers/worker-0001/run.log)
identifies `reply exceeds 128 KiB envelope limit` from `api_check`. Current
IC documentation specifies a 5-billion instruction query budget and a 3-MiB
nonreplicated query reply limit; replicated replies have a 2-MiB limit.
[IC resource limits](https://docs.internetcomputer.org/references/resource-limits/)

RSX deliberately sets both argument and reply envelopes to **128 KiB** in
[memory.rs](../../../ver1/crates/cdk-rsx/src/memory.rs). `encode_reply` enforces that
bound after Candid encoding, and the raw reply wrapper enforces it too. The IC
limit alone therefore cannot establish that an SDK endpoint accepts a reply.
The initial target review missed this SDK constraint; no IC memory or collection
correctness failure is established by this rejected reply.

The replacement verifier requests original keys in batches of 512 through the
existing query endpoint. It independently checks exactly 32 missing keys,
unchanged values for every survivor, and the exact remaining collection length.
This work is outside benchmark timers. It preserves the SDK limit and exact
verification without adding a product paging API. The
[corrected 022147 smoke](../../archive/artifacts/2026-10-17-new-collections/hash-smoke-summary.json)
passes all 174 samples for 100k HashMap/HashSet in both backings. Its four
clear-32 cases each complete 196 bounded queries. This validates the verifier
against the actual SDK envelope; it is not the full collection matrix.

## Reading the first performance matrix

Hash `contains` and value-returning `get` are distinct probes. Fixed-width keys
use one initialized header-plus-key read, while a successful `get` subsequently
reads its value. Combining the first read can postpone a stable mapping charge
to the value read rather than eliminate it. Full-hash misses avoid entry reads.
Hash lookup currently materializes leaf hash groups in a temporary vector;
this is a source-backed profiling boundary, not a measured bottleneck.

Radix exact lookup routes directly inside each tagged, initialized node range.
Dense nodes copy a larger range on stable memory, while retained borrowing may
touch only the relevant header and selected child. Its fixed 32-key diagnostic
corpus is distinct from the main numeric population. Bloom follows directory
links then reads one 40-byte epoch/bit block; repeated batch probes can change
stable source-page history. Logical Bloom clear retains physical capacity.

Compare cold single calls with batches using the same fixture and key trace.
Body and inner intervals describe different scopes; neither includes every SDK
and Candid operation. Committed capacity and Store allocation counters are not
dirty-page counts or transient memory peaks. Page-loop APIs executed inside one
update share access history; separate messages do not. Do not infer Map/Hash
speed ratios from unmatched traces, or attribute a total instruction difference
to tracking regions without ordered physical-access evidence.

## Measured 100k findings and next profiling targets

The figures below are body instructions, including Store scope entry/exit but
excluding transport and host verification. They describe each recorded fixture;
no cross-collection speed ratio is implied.

| Operation | Retained | Stable |
| --- | ---: | ---: |
| HashMap contains existing key | 430,064 | 195,310 |
| HashMap get existing value | 430,708 | 275,782 |
| HashMap get 32 existing values | 6,897,893 | 3,561,492 |
| HashMap insert one new key | 684,337 | 768,058 |
| RadixMap get existing value | 343,249 | 273,696 |
| RadixMap get 32 existing values | 5,142,632 | 3,372,786 |
| RadixMap insert one new key | 1,160,918 | 1,088,846 |
| Bloom contains inserted key | 181,218 | 181,740 |
| Bloom probe 32 inserted keys | 435,680 | 428,173 |
| Bloom insert one new probe | 340,936 | 421,369 |

Metadata-only `len` or `capacity` calls across these families cost about 97k
retained and 178k stable. That common access floor is already a substantial
part of many sparse operations; it is not hash or trie search work. Its exact
physical-charge attribution requires an ordered Store trace. Batches share this
scope and IC access history, so their totals do not predict 32 separate calls.

Three concrete follow-ups emerge without changing the shared allocator policy:

1. **Trace the selected value read.** Stable HashMap `get` costs 80,472 more
   than `contains` on the matching hit, versus only 644 retained. Source reads
   fixed header/key together, then reads the value from the same entry. This
   fits the stable overlap/promotion mechanism, but no ordered new-collection
   trace yet proves the charged site. Trace that boundary before changing a
   global cache or blaming the hash algorithm.
2. **Measure Hash node occupancy.** At 100k, both Hash collections have
   153,766 private slots using 27,476,272 bytes. Their scalar entries occupy
   64-byte slots; private directory/bucket nodes occupy 392 bytes. The counters
   decompose exactly into 100,000 entries plus 53,766 private nodes. Pool
   reservation is 28,631,040 bytes and total Store allocated-block bytes are
   28,651,264. This is concrete node-representation overhead, not unexplained
   Store metadata. Sparse node occupancy and temporary leaf-vector decoding
   are the next collection-specific profiling targets. HashMap and HashSet
   have identical allocation here because both entries fit the same size class.
3. **Separate Radix value placement from routing.** Full key-only traversal
   costs 311,494,504 retained / 329,222,273 stable; full key/value traversal
   costs 946,239,817 / 978,656,944 on the same numeric fixture. Routing uses
   private nodes, but every value is a separately admitted ordinary `BlockId`
   allocation. The 33,853,952 allocated bytes are consistent with 25,600,000
   bytes for 100k minimum-256-byte value allocations, 8,232,960 reserved node
   pool bytes and 20,992 other allocated bytes. Profile value admission and
   small-value representation before modifying the allocator shared by every
   collection. The traversal difference also includes value decoding and
   output processing; it is not a pure admission measurement.

Bloom uses 225,536 Store allocated bytes after population, including 204,800
reserved pool bytes. Its 4,688 blocks provide 1,200,128 bits, with 583,763 set
bits for this fixture. The epoch words and sparse directory explain why actual
storage exceeds raw bit capacity. Logical clear costs 175,881 / 256,828 body
instructions and leaves allocation/capacity attached. These counts are not an
exact key cardinality or a promised false-positive probability. None of these
observations justifies a new implementation during this qualification round.
