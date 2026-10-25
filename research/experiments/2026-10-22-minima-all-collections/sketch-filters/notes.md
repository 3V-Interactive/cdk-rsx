# Original Minima sketches and filters: candidate notes

Baseline: `dd497158`, incorporating the accepted 21 October Minima changes.
Owned scope: BlockedBloomFilter, CountMinSketch, BlockedCountingBloom,
CuckooFilter, FrozenBinaryFuse and MinimaHll, plus exact shared hash helpers.
No SDK, Store, stable layout, seed, public effect or ownership changes are planned.

## Hypotheses

1. Exact fixed-width XXH64 paths can remove dynamic stripe/tail work for common
   0/2/4/8/16-byte keys. Count-Min can reuse the seed-independent eight-byte
   lane round across its four separately seeded hashes. Cuckoo can hash its
   two-byte fingerprint directly. Every resulting hash must remain identical.
2. A zero Count-Min row proves the minimum is zero. A scalar estimate may stop
   at that row; nonzero estimates and updates still access all four rows.
3. Bloom construction can hash bounded chunks, sort by block and read/write
   each touched logical source page once per chunk. Preparation remains work.
4. Counting-Bloom mutation patches need 39 address bits and 16 value bits:
   block count is below 2^31, each block holds 256 counters. Packing into u64
   halves transient mutation scratch without truncation or extra checks.
   Fresh insertion batches already hold their exact zero-based next values.
5. Binary-fuse construction can encode and write only actual fingerprint cells,
   without clearing a complete workspace before overwriting it.
6. HLL can avoid reads of genuinely newly allocated zero registers and narrow
   short-precision spans. Existing allocated images remain authoritative.
7. Cuckoo's bounded BFS may replace repeated linear visited-bucket scans with
   an exact transient set while preserving enqueue order and the 64-probe cap.
8. Count-Min merge already finds each source page's nonzero bounds. Read only
   that destination span; skip zero source pages because adding zero cannot
   overflow or change a counter. Preserve destination values in span gaps.

No native timing or byte-traffic screen qualifies an IC speedup. Actual complete
matched endpoint instructions, page fees, APIs and memory remain pending the
root operator's Wasm build lease and benchmark runs.

## Native evidence

The exact hash/early-zero candidate passes all 230 library tests (one existing
ignored screen). This includes the independent Count-Min matrix oracle,
existing filter vectors, full/overflow/fault cases, all 65,536 two-byte inputs
under four seeds, common-width/general hash comparisons and prepared-word
comparisons. Added Count-Min cases use public positive updates to place the
first zero at each of the four possible rows and assert the exact read prefix.
Pinned locked/offline full-workspace metadata also passes. Tests used jobs=8,
content freshness and the warm native target under its exclusive flock lease.
`hash-native.log` records the run. This is correctness evidence, not an IC result.

Logs are retained outside disposable worktrees under
`playground/minima-all-20261022/results/sketch-filters/`.

The independent IC reviewer passed the exact hash helper source review. It
confirmed the length additions, little-endian lane/tail order, wrapping
arithmetic, avalanche and seed independence of only the prepared lane round.

The first I/O-suite compile correctly rejected an added test using unsupported
HLL precision 4. The admitted precision remains 8..=16; the test was corrected
to precision 8 and its 256-byte prefix. `io-native.log` preserves this failed
test-authoring attempt. `io-native-v2.log` has 235 passes and one stale expected
initial register-read assertion. After correcting that expectation without
changing production source, `io-native-v3.log` records all 236 library tests
passing (one existing ignored screen) in 15.22 seconds. This run covers the
complete source through `6ed851ae`; the native flock lease is released.

New I/O cases compare grouped/scalar Bloom bits across the chunk boundary,
assert 8-byte patch roundtrips at every address/value boundary, leave unused
workspace bytes intact on first counting/fuse builds, check fresh/short HLL
merge spans and exact register/estimate equality, and compare cuckoo's exact
visited table against the former linear enqueue order through the probe cap.
Existing reference, seeded ensemble, exact-set, overflow/full, storage fault,
retirement/reuse and reopened-provider tests pass alongside them.

The additional Count-Min merge-span candidate passes the full suite with
237 passes and one existing ignored screen in 15.13 seconds, recorded by
`merge-native.log`. Its single-key source reads all sixteen source pages and
only four eight-byte destination spans, reducing requested read bytes from
131072 to 65568 and destination reads from sixteen to four in this native
fixture. These are API traffic counts, not complete IC instructions or page
fees. The exact independent 8192-counter matrix, final-counter overflow
rejection, unchanged source and untouched scratch suffix are checked.

## Operation coverage for matched actual calls

| Collection | Existing operations needing matched coverage | Specific new path and limit |
| --- | --- | --- |
| BlockedBloomFilter | scalar/grouped hit and miss probes; new/duplicate insert; complete `from_keys` | Include hash preparation and sorting. Build at 1/32/4096/4097+ keys to expose the bounded chunk crossover and 32 KiB maximum heap preparation. |
| CountMinSketch | scalar add/estimate; sparse/dense add batches; empty/populated additive merge | Include both sparse and saturated matrices, zero in each possible estimate row, duplicate/colliding positive updates, final-counter overflow rejection and caller-owned versus convenience scratch. |
| BlockedCountingBloom | scalar/batched hits/misses, insertion and exact-set-coupled removal | Include first allocation, existing image, 1/32/1024 keys, collisions, counter overflow/underflow rejection and reused scratch. Maximum proposed-counter backing falls from 128 to 64 KiB. |
| CuckooFilter | hit/miss, direct insert, relocation insert, unchanged Full, exact-set-coupled removal | Shared exact short hashes affect ordinary operations. The optional exact visited table is only exercised when both roots are full; compare high occupancy and all 64 probes, including sparse occupancy controls. |
| FrozenBinaryFuse | complete build/replace and scalar/batched hits/misses | Include tiny/partial and full-node fingerprint arrays. Count work limits, verification, seed attempts, allocation, preparation and the peak old/new replacement ownership. |
| MinimaHll | scalar/batched new and duplicate observations, estimate, merge, clear/reuse | Include empty/populated/overlap/idempotent merges, usual precisions 12/14/16 and a short precision 8. Newly acquired physical zero blocks skip reads; existing images do not. |

All complete IC results must retain heap access/dirty charges, stable helper
versus native behavior, API calls and bytes, reserved 64 KiB blocks, live
allocation and stable high-water separately. Source-page grouping is per logical
4 KiB granule; no destination alignment or stable cache was introduced.

## Implementation bounds

- Counting-Bloom admits fewer than 2^31 filter blocks. Each has 256 counters,
  so every address is below 2^39. Shifting by sixteen leaves all address bits
  below bit 55. Counter values occupy exactly the low sixteen bits. The existing
  1024-key batch bound also bounds each combined contribution, since each key
  selects distinct banks. No per-record width checks or truncated addresses.
- Bloom allocates its fresh private payload once before constructing chunk one.
  Those physical blocks are initialized by the existing authority. Later chunks
  always read the relevant spans and retain all previous bits. Duplicate keys
  remain counted as insertion calls. No full bitset is staged on the heap.
- HLL's zero path requires zero owned blocks before `ensure_nodes`, which claims
  and initializes its complete one-block image. Clear releases the whole block;
  tests exercise dirty-block reuse and compare exact register images. Truncated
  logical prefixes of still-owned blocks never enter this shortcut.
- Cuckoo retains insertion order, multiplicity, exact-set deletion preconditions
  and the 64-distinct-bucket cap. Its optional visited table is exact, transient,
  and half full at most; u32::MAX cannot be a live bucket index. No fingerprint
  is evicted before a successful relocation path is found.
- Count-Min's source-derived destination spans are also its eventual write
  spans. Every changed source counter and every unchanged destination gap in
  those spans is staged and overflow-checked before any write. Outside each
  span the source is zero, so the destination remains unchanged without a
  read. The existing 64 KiB scratch and one node workspace are unchanged.

## Rejected and deferred ideas

- No hash changes, probabilistic visited sets, eviction, replacement fingerprints,
  overflow saturation, local journals, stable caches or exact-set deletion shortcuts.
- Do not allocate an unbounded full Bloom bitset on the heap for construction.
- Do not stage a full multi-megabyte counting-Bloom image just to join sparse
  writes; measure compact proposed-counter staging first.
