#!/usr/bin/env python3
"""Render Newstack's Minima collection index from qualified saved results."""
import argparse
import json
from fractions import Fraction
from pathlib import Path

from sdk_links import sdk_url

ROOT = Path(__file__).resolve().parents[1]
REPORT = ROOT / 'research/benchmarks/minima/optimization-2026-10-22-round4.json'
BATCHES = ROOT / 'research/experiments/2026-10-22-minima-round-four/batch-queries.json'
OUTPUT = ROOT / 'research/benchmarks/minima/collections-2026-10-22.md'

# One paragraph per family. API signatures and complete contracts stay in the
# crate README; this catalog owns only the short selection descriptions.
CATALOG = [
    ('FixedVec', 'indexed.rs', 'Packed mutable fixed-width records with direct indexed reads, contiguous writes and scans. Useful for dense tables and histories without per-entry headers. A value fits one 4 KiB node; grouped reads require sorted indices.'),
    ('SlotArena', 'slot_arena.rs', 'Reusable records addressed by collection-bound generational IDs, so stale handles cannot name replacement records. Useful for entities and graph objects. Each slot has a 16-byte header; removal preserves generation history and blocks remain until arena retirement.'),
    ('BitmapSet', 'bitmap_set.rs', 'Exact bounded integer membership using one bit per ID, with cardinality and paged ranges. Useful for dense permissions or visited sets. Allocation extends through the highest inserted ID; removal does not shrink that span, making sparse large IDs expensive.'),
    ('FrozenHashMap', 'frozen_hash.rs', 'Bulk-built exact key/value lookup in at most two 4 KiB buckets, with original-order grouped results. Useful for read-heavy catalogs. Duplicate keys reject, construction has finite reseed/growth limits, and changing contents requires rebuilding.'),
    ('FrozenHashSet', 'frozen_hash.rs', 'Exact frozen membership using the two-bucket hash layout without stored values. Useful when membership is the whole answer. It shares bounded construction and rebuild requirements with FrozenHashMap; grouped probes also pay for scratch and sorting.'),
    ('FrozenSortedMap', 'frozen_sorted.rs', 'Frozen ordered dictionary with node-based search and scans that stream leaves after seeking once. Useful for ranges and sorted traversal. Keys must be unique; grouped queries share leaf reads, but scattered small batches can cost more than scalar calls.'),
    ('FrozenPrefixSums', 'prefix_sums.rs', 'Exact range totals over an immutable nonnegative u64 sequence, using at most two endpoint prefix nodes regardless of range length. Useful for accounting summaries and histograms. Sorted endpoint batches share reads; total overflow rejects and point updates require rebuilding.'),
    ('BlockedBloomFilter', 'bloom_filter.rs', 'Additive approximate membership using compact 32-byte split blocks. Useful when definitely-absent answers avoid expensive exact lookups. Positives still need exact confirmation and deletion is unsupported; hashing, false positives and batch preparation determine whether the filter pays off.'),
    ('MinimaHll', 'hll.rs', 'Mergeable approximate distinct counting without retaining original keys. Useful for stream cardinalities when an exact set is unnecessary. Precision trades register space against statistical error; membership, enumeration and deletion are unavailable, and merges require matching contracts and seeds.'),
    ('CountMinSketch', 'count_min.rs', 'Positive weighted frequency estimates for supplied keys, using four rows of 2,048 counters in one stable block. Useful for bounded frequency summaries. Collisions can overestimate; there are no decrements, key enumeration or automatic heavy-hitter discovery, and merges add counts.'),
    ('BlockedCountingBloom', 'counting_bloom.rs', 'Deletable approximate membership in 512-byte counter blocks. Useful for changing datasets whose negative probes save exact reads. Every insert/remove must mirror an authoritative exact-set transition exactly once; a positive never authorizes deletion, and counter overflow rejects.'),
    ('CuckooFilter', 'cuckoo_filter.rs', 'Compact deletable membership using four 16-bit fingerprints per bucket and two candidate buckets per lookup. Useful when deletion and small fingerprints matter. Exact-set coupling is mandatory; bounded relocation may return unchanged Full before nominal capacity is reached.'),
    ('FrozenBinaryFuse', 'binary_fuse.rs', 'Verified immutable membership filtering with three 16-bit fingerprint cells and coalesced reads. Useful for sealed datasets. Building needs the complete unique key set and bounded scratch; positives require exact confirmation, so its build/space/query tradeoff must beat the alternatives for the workload.'),
    ('FrozenRibbon', 'ribbon.rs', 'Static retrieval of assigned fixed bytes for known build keys, using a short contiguous coefficient band instead of retaining every key. Useful for immutable asset attributes or categories. Unknown keys return arbitrary bytes, so membership is separate; this is standard Ribbon rather than BuRR compression.'),
    ('RatelessIBLT', 'rateless_iblt.rs', 'The RatelessEncoder and RatelessDecoder owners reconcile immutable sorted u64 snapshots with bounded progress across calls. Useful when the difference size is unknown. Authenticate snapshot/version identity and expose differences only after Complete; a work budget counts algorithm events, not instructions.'),
    ('MementoFilter', 'memento.rs', 'Approximate point and bounded integer-range membership using quotient runs and compressed keepsakes. Useful for rejecting empty intervals before exact tree access. Geometry and maximum query-range length are fixed, and authoritative exact state must authorize mutations; this variant has no fluid expansion.'),
    ('SetSketch', 'set_sketch.rs', 'Mergeable distinct-count and Jaccard-similarity estimates using independent exponential registers. Useful for comparing communities, inventories or document sets without scanning their members. Updates are direct O(M); seeds/configurations must match, and membership, deletion and key enumeration are unsupported.'),
    ('BreadcrumbFilter', 'breadcrumb.rs', 'Mutable approximate membership with fingerprint counts and fingerprint enumeration through primary/overflow mini-filters. Useful when these extra fingerprint operations are needed. Counts may combine colliding keys and cannot recover original keys; an authoritative exact multiset must authorize every mutation.'),
    ('QSketch', 'qsketch.rs', 'Estimates the sum of positive immutable weights over distinct keys, so repeated observations do not add weight. Useful for deduplicated content-size totals. Its pure per-key weight rule must stay fixed across calls, upgrades and merges; updates are direct O(M), without deletion.'),
    ('OmniSketch', 'omni_sketch.rs', 'Append-only multidimensional summary for approximate equality conjunctions across configured attributes. Useful for ad hoc selectivity estimates without a counter for every attribute combination. Record IDs must be unique and their attributes immutable; merges require disjoint inputs, and rare conjunctions can have large relative errors.'),
    ('DDSketch', 'ddsketch.rs', 'Mergeable relative-error quantiles over a configured positive numeric interval plus exact zero, supporting repeated observations and positive integer weights. Useful for latency or size distributions. Sorted quantile batches share a scan; negative/nonfinite/out-of-range values reject and bins never collapse.'),
    ('ExaLogLog', 'exaloglog.rs', 'Dense distinct counting with maximum/history registers and a likelihood estimator, including compatible union. Useful as a measured alternative to HLL. This variant has no sparse mode or precision reduction; smaller statistical representations do not automatically reduce complete IC costs or the block allocation floor.'),
    ('FrozenZor', 'zor.rs', 'Static approximate membership using peeling/intervention with a mandatory exceptional-key auxiliary. Useful for evaluating construction and lookup tradeoffs against fuse/Bloom filters. The auxiliary preserves admitted keys and its storage/probes must be counted; positives still require exact confirmation.'),
    ('AerisFilter', 'aeris.rs', 'Bounded adaptive integer-range filtering that refines confirmed false positives. Useful when repeated unsuccessful queries justify learning. Refinement needs complete authoritative backing keys and a committed update; removals need the pre-removal set, and fixed slot/hash limits can reject unchanged.'),
    ('ExternalGraphSketch', 'graph_sketch.rs', 'Buffered vertex cutset sampling cancels internal edges and probabilistically extracts an edge crossing a cut. Useful for sampled graph queries without adjacency lists. Mirror exact-authorized simple-graph transitions, flush before extraction, and treat NoSample as inconclusive rather than an empty-cut proof.'),
    ('FrozenPhobic', 'phobic.rs', 'Minimal perfect indexing assigns each frozen build key a distinct position in a dense array, using compressed placement seeds. Useful for addressing separate fixed records. Unknown keys can map to occupied positions, so membership is external; directories and bounded construction remain part of cost.'),
]

# Exact saved labels keep work/count/variant selection reviewable. These are
# representative cases, not a substitute for the complete per-function matrix.
CASES = [
    ('FixedVec', 'One distant get', 'fixed-vec-distant-1-scalar'),
    ('FixedVec', 'Scan up to 4,096 records', 'fixed-vec-scan-4096'),
    ('SlotArena', 'One distant get', 'slot-arena-distant-1-scalar'),
    ('SlotArena', '128 distant grouped gets', 'slot-get-many-distant-128'),
    ('BitmapSet', 'One distant membership probe', 'bitmap-distant-1-scalar'),
    ('BitmapSet', '32 distant grouped probes', 'bitmap-distant-32-grouped'),
    ('FrozenHashMap', 'One distant get', 'frozen-hash-distant-1-scalar'),
    ('FrozenHashMap', '256 distant grouped gets', 'frozen-hash-distant-256-grouped'),
    ('FrozenHashMap', 'Build/verify/drop 8,192 entries', 'frozen-map-build-verify-drop-8192'),
    ('FrozenHashSet', 'One distant probe', 'frozen-hash-set-distant-1-scalar'),
    ('FrozenHashSet', '256 distant grouped probes', 'frozen-hash-set-distant-256-grouped'),
    ('FrozenHashSet', 'Build/verify/drop 8,192 keys', 'frozen-set-build-verify-drop-8192'),
    ('FrozenSortedMap', 'One distant get', 'frozen-sorted-distant-1-scalar'),
    ('FrozenSortedMap', '32 distant grouped gets', 'frozen-sorted-distant-32-grouped'),
    ('FrozenSortedMap', 'Scan up to 4,096 records', 'frozen-sorted-scan-4096'),
    ('FrozenPrefixSums', 'One distant sum, up to 4,096 values', 'prefix-sums-distant-1-scalar'),
    ('FrozenPrefixSums', '128 distant grouped sums, each up to 4,096 values', 'prefix-many-ranges-distant-128'),
    ('BlockedBloomFilter', '100 scalar probes, 512 KiB filter, 99% misses; filter only', 'bloom-512k-100-99miss-scalar-only'),
    ('BlockedBloomFilter', 'Same work, grouped; filter only', 'bloom-512k-100-99miss-batch-only'),
    ('MinimaHll', 'P12 estimate', 'hll-p12-estimate'),
    ('MinimaHll', 'P16 estimate', 'hll-p16-estimate'),
    ('CountMinSketch', 'Add 1,000, default batch policy', 'count-min-add-1000-default'),
    ('CountMinSketch', 'Merge matrices', 'count-min-merge'),
    ('BlockedCountingBloom', '100 grouped probes, 99% misses; filter only', 'counting-100-99miss-batch-only'),
    ('BlockedCountingBloom', 'Insert 32, scalar API loop', 'counting-insert-32-scalar'),
    ('CuckooFilter', '100 scalar probes, 99% misses; filter only', 'cuckoo-100-99miss-scalar-only'),
    ('CuckooFilter', 'Insert 32, scalar API loop', 'cuckoo-insert-32-scalar'),
    ('FrozenBinaryFuse', '100 grouped probes, 99% misses; filter only', 'binary-fuse-100-99miss-batch-only'),
    ('FrozenRibbon', '32 retrievals', 'ribbon-query-32'),
    ('RatelessIBLT', 'Progress call, work budget 32', 'rateless-progress-32'),
    ('MementoFilter', '32 ranges, each 16 integers wide', 'memento-range-32'),
    ('SetSketch', 'Estimate cardinality', 'set-sketch-estimate'),
    ('SetSketch', 'Observe 32 duplicate keys', 'set-sketch-duplicate-32'),
    ('BreadcrumbFilter', '32 fingerprint counts', 'breadcrumb-count-32'),
    ('QSketch', 'Estimate weighted cardinality', 'qsketch-estimate'),
    ('QSketch', 'Observe 32 duplicate keys', 'qsketch-duplicate-32'),
    ('OmniSketch', '32 two-predicate conjunctions', 'omni-sketch-conjunction-32'),
    ('DDSketch', '32 quantiles, shared scan plus preparation', 'ddsketch-query-32'),
    ('ExaLogLog', 'Estimate distinct count', 'exaloglog-estimate'),
    ('ExaLogLog', 'Observe 32 duplicate keys', 'exaloglog-duplicate-32'),
    ('FrozenZor', '32 membership probes', 'zor-query-32'),
    ('AerisFilter', '32 ranges, each 16 integers wide', 'aeris-range-32'),
    ('ExternalGraphSketch', '32 prefix cuts, 64-vertex path', 'graph-cutset-cut-32'),
    ('FrozenPhobic', '32 perfect-index lookups', 'phobic-query-32'),
]


def render():
    data = json.loads(REPORT.read_bytes())
    batches = json.loads(BATCHES.read_bytes())
    assert data['status'] == batches['status'] == 'PASS'
    families = {row['family'] for lane in data['lanes'] for row in lane['rows']
                if not row['family'].startswith('control:')}
    assert families == {row[0] for row in CATALOG} == {row[0] for row in CASES}
    rows = {}
    for lane in data['lanes']:
        for row in lane['rows']:
            m = row['metrics']
            assert row['label'] not in rows
            rows[row['label']] = (row['family'], Fraction(m['instructions']['after']['mean']),
                                  Fraction(m['heapPageFees']['after']['mean']), m['instructions']['percent'])
    batch_families = {3: 'FrozenHashMap', 4: 'FrozenSortedMap', 10: 'FrozenHashSet'}
    for row in batches['rows']:
        if row['grouped']:
            m = row['metrics']
            rows[row['label']] = (batch_families[row['kind']], Fraction(m['instructions']['after']),
                                  Fraction(m['heapPageFees']['after']), m['instructions']['percent'])
    lines = ['# Minima collection index and recorded instruction costs', '',
             'One-paragraph selection guide for all 26 families, followed by representative costs and optimization leads. '
             'This is a **22 October 2026 snapshot**, measured at `' + data['candidateSource'][:8] + '`; it does not qualify later source. '
             'Newer complete mutation/build costs are in the [second write report](writes-2026-10-22-round2.md). '
             f'Current signatures and complete caller contracts belong to the [crate API]({sdk_url("ver1/crates/cdk-rsx-collections-minima/README.md")}); '
             f'[Minima]({sdk_url("docs/minima.md")}) owns memory, workspace, Root and upgrade rules.', '',
             '## Choose a collection', '',
             'Every populated owner reserves exclusive aligned 64 KiB stable blocks, even for a smaller payload. '
             'Descriptors/control stay in rooted Nyxus Data. Logical payload size, paper asymptotics and error formulas do not establish physical allocation or IC cost.', '',
             '| Collection | Purpose, benefit and main limit |', '| --- | --- |']
    for family, source, paragraph in CATALOG:
        lines.append(f'| [{family}]({sdk_url(f"ver1/crates/cdk-rsx-collections-minima/src/{source}")}) | {paragraph} |')
    lines += ['', '## Instruction cost snapshot', '',
              '**k = 1,000; M = 1,000,000 instructions; figures rounded.** Each row is the mean complete endpoint '
              'over 32 fresh update calls after warmup, including request/reply, preparation, sorting, verification and cleanup. '
              'Persistent fixtures are populated in earlier calls; temporary build/verify/drop rows include their construction. '
              'Counts describe work within one call, not per-item averages.', '',
              '**Heap fee** is the recorded heap-page access/write charge. **Other = complete − heap fee** still contains '
              'stable-memory admission, helper/API/copying, protocol and computation costs; it is neither CPU-only nor a bare collection-operation cost. '
              'No no-op cost is subtracted. **Δ** is this row’s round-four change versus its matched previous control, '
              'not a predicted remaining saving. Grouped hash/sorted rows compare with the old scalar fallback; builder verification uses equivalent work through bulk APIs.', '',
              'Core/sketch population is 100,000; supplemental operation rows use a separately populated fixture. Paper fixtures generally use 2,048 keys; graph uses 64 vertices, '
              'and Rateless reconciles `[0,96)` against `[32,128)`. Configurations differ, so rows are not interchangeable competitors. '
              'Filter-only rows exclude the exact confirmation an application may still need. Source '
              '[paper configuration](../../../bench/minima-papers/src/lab/memory/v1.rs) and '
              '[workload descriptions](../../../bench/minima/README.md) define the variants.', '',
              '| Collection | Measured work per call | Complete | Heap fee | Other | Δ |',
              '| --- | --- | ---: | ---: | ---: | ---: |']

    def cost(value):
        return f'{float(value / 1000000):.3f}M' if value >= 1000000 else f'{float(value / 1000):.1f}k'

    for family, work, label in CASES:
        actual, complete, heap, delta = rows[label]
        assert actual == family and complete >= heap, label
        delta = float(delta)
        change = ('+<0.001%' if delta > 0 else '-<0.001%') if 0 < abs(delta) < .001 else f'{delta:+.3f}%'
        lines.append(f'| {family} | {work} | {cost(complete)} | {cost(heap)} | {cost(complete - heap)} | {change} |')
    lines += ['', '## Where to look for further gains', '',
              '- **Page-dominated point probes:** FixedVec, BitmapSet, SlotArena and frozen-index single gets leave only tens of thousands of other instructions in these fixtures. Investigate scratch/control/startup page placement across the full call before optimizing a small search loop. These fees are fixture costs, not an unavoidable engine minimum.',
              '- **Substantial other-instruction work:** frozen build/verify/drop, SetSketch/QSketch duplicate updates, range-filter loops and conjunction queries deserve profiles of allocation, copying, repeated reads and numerical work. The remainder is a starting point for attribution, not a removable budget. The attempted SetSketch cutoff cache and Omni intersection rewrite already lost; consult the [rejected experiments](../../experiments/2026-10-22-minima-round-four/README.md) before repeating them.',
              '- **Batch policy and locality:** grouped Bloom probes reduce repeated work; CountMin benefits from choosing sparse versus dense writes. Grouping is not universally faster: the recorded 32-distant sorted batch regresses, HLL scalar observations can beat its batch path, and counting-Bloom mutation batches can lose. Measure the actual access pattern and include sorting/scratch.',
              '- **Lookup versus total application cost:** static filters, Ribbon and PHOBIC need separate exact membership where applicable; include avoided or required exact lookups, build/replacement work, false positives and footprint. Rateless progress costs do not measure a completed reconciliation, and graph sampling does not implement a full graph algorithm.', '',
              '[All existing cases and exact metrics](optimization-2026-10-22-round4.json), '
              '[per-function CSV](../../experiments/2026-10-22-minima-round-four/functions.csv), '
              '[all new grouped/scalar query cases](../../experiments/2026-10-22-minima-round-four/batch-queries.csv), and '
              '[qualification and limits](optimization-2026-10-22-round4.md) retain the complete evidence. '
              'The [result catalog](README.md) links other rounds. Regenerate this snapshot with '
              '`python3 tools/minima-collection-index.py`; use `--check` to verify it without modifying files.', '']
    return '\n'.join(lines)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    args = parser.parse_args()
    expected = render()
    if args.check:
        if not OUTPUT.exists() or OUTPUT.read_text() != expected:
            raise SystemExit('Minima collection index is stale; run tools/minima-collection-index.py')
        print('Minima collection index matches qualified inputs')
    else:
        OUTPUT.write_text(expected)
        print(OUTPUT.relative_to(ROOT))


if __name__ == '__main__':
    main()
