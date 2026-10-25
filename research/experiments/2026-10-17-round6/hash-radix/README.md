# Radix parent-slot publication

Baseline: `0ad1dd5`, full benchmark `2026-10-17-045958`. This is one isolated
collection candidate; canonical source and builds belong to the measurement lane.

## Selected opportunity

The existing insert path saves a changed node, then calls `replace_link` even if
the saved node kept its original link. That helper loads and decodes the parent,
assigns the same child, re-encodes the full parent and writes it. Removal has the
same redundant parent update after an ordinary save. If the child moved, only its
eight-byte parent slot needs to change. Parent occupancy, prefix, value and other
children are unchanged.

The candidate captures the admitted parent link, exact child-slot offset, sorted
child index and complete old child link during descent. Equal replacement links
skip publication. Different links use one eight-byte private write. Removal still
loads and edits the whole parent when deleting a child changes its occupancy or
requires compression. A changed root still publishes `meta.aux[0]` normally.

Sparse slots use `HEADER + capacity + index * 8`; dense slots use
`HEADER + edge * 8`. Capturing that offset avoids confusing the sorted vector
index with a dense edge byte. Comparing the complete tagged link preserves the
node layout class as well as its address.

The lifetime proof is the existing exclusive synchronous write traversal. A
descendant may be resized or freed, but cannot move its live ancestor or change
that ancestor's child-slot layout. No application callback or borrowed backing
slice survives these edits. Private child links are structural pointers within
one resource, not public ownership edges. Existing value-reference accounting is
unchanged. The child write/free and final metadata publication still invalidate
cursors even when no parent write is necessary.

This changes no persisted format, allocation policy or public API. It is separate
from the allocator lane's batch release work. The expected benefit is fewer
decoded vectors, bytes and requests. Skipping the only write to a parent region
can also avoid dirty-region work, but a narrow write to an already-read region
still has the IC's region-scale first-write cost. Measurement must establish the
actual instruction effect.

## Evidence and qualification

The baseline 100000-entry Radix fixture reports these whole-body instructions:

| Operation | Retained | Stable |
| --- | ---: | ---: |
| Get one existing key | 338791 | 107895 |
| Insert one new key | 749916 | 839430 |
| Insert 32 new keys | 3754002 | 3908703 |

These identify the current workload; they do not predict candidate savings.
HashMap already fuses small fixed header/key/value point reads, so repeating that
earlier optimization would add no new candidate. Hash cursor reads remain a
separate future opportunity and are outside this patch.
Specifically, the cursor currently reads the entry header, key and value in
separate requests. Its fixed-width entry reader could use one exact initialized
prefix, preserving key-only traversal and variable-width fallbacks. That would
require its own diagnostic and correctness/performance gate; it is not included
in this candidate.

The baseline-compatible [native diagnostic](diagnostic/radix_parent_diagnostic.rs)
counts successful backing requests/bytes for unchanged-child insertion,
child widening, unchanged-child terminal removal and child collapse in both
placements. Logical checks and final memory statistics are outside the counted
interval. It measures traffic, not IC instructions or physical pages.

The unchanged diagnostic passed on the baseline. Retained same-link insertion
made 16 reads/1386 bytes and 9 writes/368 bytes; terminal removal made 4
reads/552 bytes and 5 writes/272 bytes. Stable placement had the same aggregate
traffic split across the two backings. The
[baseline log](../../../archive/artifacts/2026-10-17-round6/baseline-diagnostics/baseline.log)
also records widening/collapse and final memory. Candidate measurements remain
pending.

Focused tests cover sparse and dense ancestor positions, child class promotions,
same-link saves, long compressed prefixes, collapse/root replacement, duplicate
references, cursor invalidation, reopen and rollback. The ordinary IC screen is
the unchanged complete 306-case Radix catalog at 100, 10000 and 100000 entries in
both placements. Its fixed 32-key auxiliary prefix/range corpus remains a required
control because earlier changes exposed placement-sensitive costs there.
The captured removal path grows from 16-byte tuples to 32-byte records, bounded
by at most 4096 edges (131072 heap bytes). It adds no recursion or backing-pointer
retention. The existing maximum-depth native test removes internal and deepest
keys; IC qualification must account for that path as well.

The exact two-file patch `4fdbf06a…` passed independent source and focused-test
review. Candidate native execution and IC results are pending. No measured
candidate claim is made here.
