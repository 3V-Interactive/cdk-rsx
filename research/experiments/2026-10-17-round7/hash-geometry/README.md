# Fixed Hash leaf geometry: analytical screening

Baseline `cf3cede`. This is source research, **not a Store allocation snapshot,
Wasm build, IC benchmark or accepted layout**. The first geometry candidate after
inline singleton payloads retained fanout 16 and tried fixed capacity 64. Its
mixed ordinary screen now motivates one additional fixed capacity 32 candidate.
Wider branch fanouts remain analytical controls, not measurement candidates.

## Reproduction and inputs

Run `python3 -B shape-model.py > results.json` in this directory. The
[model](shape-model.py) pins baseline source hashes and its own hash in
[raw results](results.json). It projects the complete XXH64 seed-zero algorithm
for an eight-byte little-endian `u64`, matching current `StableHash<u64>`.
The saved `100123` vector matches the earlier independently checked upstream
vector; the prior broader hash verification is recorded in the
[reference receipt](../../2026-10-17-new-collections/integration/hash-reference/receipt.json).

Populations are distinct keys `0..n`, for `n = 100, 10,000, 100,000`. The ordinary
Hash catalog uses shuffled ordinals from this same set. This script's separately
seeded shuffle is an insertion-order invariant check, not a replay of the
benchmark's allocation history. Every profile compares a recursive partition
model with incremental insertion in ordinal and shuffled order. They must agree
on the complete logical directory and full-hash sets, not just node counts.
The model routes low hash digits first, groups duplicate full hashes, and checks
the partial final digit for six-bit routing. It does not model entry chains.

The hypothetical inline layout uses an eight-byte header for at most 32 groups,
or sixteen bytes for 64 groups so kind/count and a 64-bit inline mask fit. Every
branch and leaf uses the same extent:

`max(header + 8 * branch_fanout, header + 24 * leaf_capacity)`.

Private slots use the current `max(64, align8(extent))` stride. A 4,096-byte slab
has 3,968 bytes after its two 64-byte headers. Modeled private-node slab bytes are
`ceil((node_count - 1) / floor(3968 / stride)) * 4096`. This excludes the ordinary
root, pool controls, entry slots, Store metadata, allocator fragmentation,
allocation addresses, temporary split/scratch peaks, actual backing capacity
and IC accessed/dirty regions. No compact-branch or adaptive-capacity layout is
silently included.

## Fixed sixteen-way profiles versus current geometry

Mean depth counts branch edges; a successful node search reads one additional
leaf. These are averages over all modeled stored hashes, not the frozen single
lookup's path or charged regions.

| Entries | Fanout / leaf groups | Total nodes | Mean branch depth | Mean groups/leaf | Uniform node bytes | Modeled private-node slab bytes |
| ---: | --- | ---: | ---: | ---: | ---: | ---: |
| 100 | 16 / 16 | 17 | 1.000 | 6.25 | 392 | 8,192 |
| 100 | 16 / 32 | 17 | 1.000 | 6.25 | 776 | 16,384 |
| 100 | 16 / 64 | 17 | 1.000 | 6.25 | 1,552 | 32,768 |
| 10,000 | 16 / 16 | 4,010 | 3.000 | 2.68 | 392 | 1,642,496 |
| 10,000 | 16 / 32 | 3,480 | 2.883 | 3.08 | 776 | 2,850,816 |
| 10,000 | 16 / 64 | 273 | 2.000 | 39.06 | 1,552 | 557,056 |
| 100,000 | 16 / 16 | 53,767 | 3.971 | 2.02 | 392 | 22,024,192 |
| 100,000 | 16 / 32 | 7,686 | 3.082 | 13.93 | 776 | 6,295,552 |
| 100,000 | 16 / 64 | 4,369 | 3.000 | 24.41 | 1,552 | 8,945,664 |

The larger leaf avoids prematurely distributing 17 groups among sixteen mostly
empty children. It still splits locally at 65 groups and never rehashes the
whole collection. All fitting inserts use preallocated capacity; there are no
2/4/8/16/32/64 promotion allocations. Node reads/writes are larger, small maps
reserve more bytes, and individual splits move more group descriptors. These
costs require ordinary population, insertion, scan and clear controls.

### Why capacity 32 is now worth a measured comparison

The [capacity-64 screen](../../../archive/artifacts/2026-10-17-round7/hash-inline64/comparison/instructions.csv)
shows large-table gains alongside real regressions: 100-entry retained HashMap
single miss increases by 80,130 instructions (81.11%); stable 100k single hit
increases 2.28%. These are one candidate trial against three baseline trials,
not an attribution of the regression to a particular region.

Capacity 32 halves the node extent to 776 bytes, fits five nodes per slab and
reduces modeled 100-entry node slabs from 32 KiB to 16 KiB. At 100k its mean
branch depth is only 0.0817 above capacity 64, with lower modeled node-slab bytes.
However, at 10k it has 3,480 nodes and 2.85 MB of node slabs versus capacity 64's
273 nodes and 0.557 MB. Its 100k mean leaf occupancy is **13.93**, not 24: buckets
above 32 groups split again. The compromise merits one screen, with 10k and small
cold-point cases retained as adverse controls. Nothing in this model proves that
the smaller layout fits into the same charged retained region.

## Why not increase all dimensions together?

| Entries | Fanout / leaf groups | Total nodes | Mean branch depth | Modeled private-node slab bytes |
| ---: | --- | ---: | ---: | ---: |
| 10,000 | 64 / 64 | 3,802 | 2.000 | 7,786,496 |
| 100,000 | 64 / 64 | 4,161 | 2.000 | 8,519,680 |
| 100,000 | 256 / 64 | 51,599 | 2.000 | 211,345,408 |

Fanout 64 removes another large-table level, but at 10k splits into many nearly
empty leaves without improving depth over 16/64. Fanout 256 amplifies that
problem at 100k and forces a 2,064-byte uniform node: only one fits per slab.
These examples show why branch fanout, occupancy and growth threshold must be
chosen together. No 64/64 or 256/64 trial is requested now. The raw file also
includes 64/32 as an intermediate analytical control.

## Independent verification

The read-only `generic_helpers` reviewer independently checked current hashing,
the split invariant and pool formula, regenerated the saved JSON, checked its
source/model pins, and reproduced all six 100k branch/leaf/depth results using a
separate calculation. It checked partial six-bit routing and duplicate hashes.
Review passed on 17 October 2026. No compiler or Store/IC execution was involved.

Logical insert-only shape is order-independent here; group ordering, allocation
order and actual page placement are not. Therefore neither that verification
nor the table predicts IC instruction savings. See the
[Round 7 research rationale](../../2026-10-17-collection-notes/2026-10-17-round7-ideas.md).
