# Minima qualified v3 control — 21 October 2026

V3 is the qualified original-family record for the separate sketches extension. It
passes the source-reviewed host checks and independent result/profile audits:
**159 series, 5,088 distinct committed physical updates, 17 bounded complete
profiles and five actual lifecycle stages**. V2 passes the same gate. The
separate sketch family is recorded in the [selected report](benchmark-2026-10-21.md).
[Selected records](v3-control.json) and
the [complete paired span comparison](span-v2-v3.json) accompany this report;
the final packet preserves all original rows, traces, receipts and sources.

## Method and artifact boundary

The normal v3 prepared Wasm is
`4908a1d81374ae4c627709edbf66b05f70e72fc53d49f994588eddfbc439a17e`;
its result JSON is
`686929893203d538bcc287adec8fc299e76a6b61b79d0596a777f66ac17904d4`.
Selected code was committed as `dedf367a`; canonical manifests recorded the
earlier Git HEAD plus exact uncommitted source hashes. The canonical archive,
rather than that earlier Git label alone, identifies the compiled source. V2 normal
Wasm is `445b5e3cf4ccb8c581970c7e284eb74521e3915686d3e09d6567efc6e4bd2c48`.

One normal SDK actor contains Minima plus Hylix/Nyxus controls, with 100,000
records populated in prior committed calls. Hylix uses the disclosed virtual
mapping from the same stable block authority; that mapping overhead and all
SDK wrapper costs remain measured. Each timed series has one prior warmup and
32 fresh physical updates with varied starts. Fresh updates reset IC access
tracking; **they do not reset live Hylix cache/history**. The matrix includes
single/repeated/neighboring/distant hits, misses, scans, mutation, Bloom-plus-
exact lookup, and HLL duplicate/new updates. It is not a universal workload mix.

Complete endpoint means are the primary numbers below. Body Counter0 is a
separate diagnostic interval, not pure CPU. No universal no-op subtraction is
used. Per-row host batch elapsed time and cycle debit are retained; this single
local harness is not a controlled wall-latency study. The checked custom
PocketIC 16.1.0 executable is pinned by hash, computation
catalog and listed IC working-source hashes; this is narrower than full
source-to-binary reproducibility. See the packet's independent review notes.

## Reads in the qualified v3 actor

Instructions per complete one-item distant update, averaged across 32 updates:

| Collection/control | Whole endpoint mean | Body Counter0 mean |
| --- | ---: | ---: |
| FixedVec | 976,932.375 | 406,446 |
| SlotArena | 977,103.375 | 406,617 |
| BitmapSet | 896,554.375 | 326,679 |
| FrozenHashMap | 901,556.656 | 331,070.281 |
| FrozenHashSet | 980,889.656 | 411,014.281 |
| FrozenSortedMap | 911,134.375 | 340,648 |
| Hylix Map | 1,205,427.969 | 627,841.219 |
| Hylix Vec | 1,179,432.313 | 603,599.938 |
| Hylix Set | 1,203,617.750 | 626,711.375 |
| Nyxus Map | 1,002,362.125 | 431,875.750 |

These support useful specialized reads at this population and layout. Frozen
indexes lack general point mutation, and indexed/bitmap/slot APIs have different
domains. They are not interchangeable mutable-map benchmarks. A selected fresh
FixedVec profile has one 8-byte source read and 28 stable API instructions;
dynamic retained metadata and heap/wrapper charges still leave roughly 0.9–1.0
million instructions per complete call. The historical raw tree's 16k adjusted
reference is not a whole-SDK measurement.

## Minimum-span changes from v2 to v3

Grouped operations now fetch one smallest useful covering span within each
logical source page; HLL's populated scalar path avoids redundant allocation
admission. Public operations and existing runtime/engine paths are unchanged.

| Timed row | V2 endpoint mean | V3 endpoint mean | Change |
| --- | ---: | ---: | ---: |
| FixedVec, 32 distant grouped | 1,128,942.719 | 1,001,844.719 | −11.258% |
| Bloom + exact, 99% misses / 100 grouped | 1,152,279.563 | 1,090,898.719 | −5.327% |
| HLL P12, 1,000 duplicate scalar | 1,976,896.375 | 1,788,886.375 | −9.510% |
| HLL P14, 1,000 duplicate batch | 1,565,336.844 | 1,577,083.063 | +0.750% |
| HLL P14, 1,000 new batch | 1,745,998.469 | 1,757,669.000 | +0.668% |
| HLL P16, 1,000 duplicate batch | 1,621,051.313 | 1,634,527.531 | +0.831% |
| HLL P16, 1,000 new batch | 1,858,029.969 | 1,870,904.219 | +0.693% |

HLL's 1,000-key scalar rows improve 8.426–9.510%; the four P14/P16 batch
regressions above are retained tradeoffs with unchanged observed heap fees.
The sum of this deliberately weighted matrix falls 0.699%, which is not a
production forecast. Grouping still includes hashing/preparation/sorting and
can lose where reuse is low. V2's distant scalar FixedVec32 was already cheaper
than full-node grouping; the span change addresses that measured overfetch.

Bloom remains conditional: in v2's 100-key rows, all-hit filtering regresses
about 11.6% versus exact-only lookup; at 99% misses it saves about 66.7%.
The 3,200 miss-heavy inputs trigger 61 exact lookups, including 29 false
positives. V3 improves that grouped row, but neither filtering nor grouping
is an all-workload win. Compare actual misses, surviving exact lookups and
false positives, not only the filter's narrow byte count.

## HLL accuracy and reserved storage

At true cardinality 100,000, the recorded estimates are 99,874.502 (P12),
100,762.961 (P14) and 100,300.474 (P16). Nominal relative standard errors are
1.625%, 0.8125% and 0.40625%. Those statistical references and the finite native
seed ensembles do not promise exact cardinality or a deterministic error bound.
Update, batch and full-sketch estimate costs are separate measured operations.

The dense register arrays use 4/16/64 KiB; each nonempty sketch reserves a whole
64 KiB block. The recorded source layout reserves FixedVec 13 blocks, SlotArena
37, Bitmap 1, FrozenHashMap 28, FrozenHashSet 14, FrozenSortedMap 25, Prefix 13,
Bloom 2 and each HLL 1. These are reserved payload blocks, not live-record bytes
or complete footprint. Retained Root/authority/directories, free high-water and
physical block zero are separate; totals include Hylix's virtual blocks.

## Recovery, profiles and limits

Both v2 and v3 pass same-Wasm KEEP, incompatible-contract upgrade rollback,
trapped replacement rollback, committed replacement through KEEP/original-value
restoration, and HLL new-batch/duplicate idempotency through KEEP. Slot reuse
generations change across retirement. Post-KEEP samples cover representative
boundary/interior values, not an exhaustive 100k-record walk. The independent
auditor rechecks the recorded runner's receipts rather than performing a second
installation.

All 17 bounded profiles have complete arithmetic, no unexplained charges and
zero same-input unprofiled/profiled instruction deltas. Their source/helper and
page-fee claims apply to those executions. V1 preserves 146 completed rows and
a stack-truncated large sorted diagnostic; it never reached lifecycle checks.
No completeness gate was relaxed to turn that failure into a pass.

The existing fourteen runtime/Store/ABI/engine directories are unchanged from
the supplied base. New Minima crates and fixture code therefore do not require
relabeling an old Heavy16 run as a fresh benchmark. The selected v5 sketches
extension passes its own family-specific qualification; it does not repeat
the original 159-row matrix in the extended actor.
