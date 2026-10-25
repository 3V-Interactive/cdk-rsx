# Why the adaptive-16 insertion screen regressed

The standalone adaptive-16 run `025616` is compared with the exact baseline
`022339`. Its 100,000-entry HashMap fresh insert costs 1,193,454 retained
instructions versus 684,337, and 1,192,322 stable instructions versus 768,058.
The partition-boundary insertion also regresses. These are one-trial screen
results; this note establishes which new structural operations occur, without
claiming instruction attribution to individual allocator functions.

The unchanged runner uses key `size` for `insert_new_single`, hence key 100000
for that case. Its frozen u64 hash is `7267073034085609490`. Nibble routing
reaches `[2, 1, 0, 3]`, a leaf containing keys 93778 and 93839. Those two distinct
hash groups fit a capacity-2 adaptive node. Inserting the third group therefore
requires capacity 4.

The baseline keeps the existing 392-byte node and rewrites it. Adaptive-16
allocates a new initialized 104-byte node, writes its parent's child link, and
frees the old 64-byte pool slot. Both also allocate the new 64-byte entry. The
committed memory counters independently match that difference:

| 100,000-entry fresh insert | Baseline `022339` | Adaptive-16 `025616` |
| --- | ---: | ---: |
| Private slots, net | +1 | +1 |
| Private slot bytes, net | +64 | +104 |
| Backing blocks, net | 0 | 0 |
| Pool reserved bytes, net | 0 | 0 |

The extra work is present in `replace_node`: private allocation, parent
publication and old-slot release. Store's `allocate_private` and
`release_private` update pool bitmaps, available-slab state, resource revisions
and aggregate accounting. The release also establishes the slot's resource,
slab and class before changing its free bitmap. These are actual additional
paths in this trace. Counter evidence shows no net backing-slab growth. It does
not exclude an allocation and reclamation cancelling each other, and does not
measure which metadata read/write contributes how many instructions.

The partition probe uses key 100123 with hash `10255392382711063537`. Its path
`[1, 15, 3]` ends at 16 groups and splits on the new seventeenth. Its ten child
groups have populations `[2, 1, 1, 3, 1, 1, 4, 2, 1, 1]` in child-index order.
The baseline reuses the existing 392-byte leaf as a branch and allocates ten
392-byte child nodes. Adaptive-16 allocates compact children, allocates a new
136-byte branch, publishes it and releases the old 392-byte leaf. That release
also returns its now-empty 4 KiB backing slab in this exact populated snapshot:

| 100,000-entry partition probe | Baseline `022339` | Adaptive-16 `025616` |
| --- | ---: | ---: |
| Private slots, net | +11 | +11 |
| Private slot bytes, net | +3,984 | +528 |
| Backing blocks, net | +1 | -1 |
| Pool reserved bytes, net | +4,096 | -4,096 |

The old leaf is the only slot released by that operation. The block decrease
therefore identifies its excess-empty-slab reclamation through
`release_private` → `free_member`; it is not an inferred cache effect. The
larger instruction cost buys immediate reclamation as well as compact
structure, but that tradeoff does not satisfy the desired fast single insert.

The geometry64 candidate changes the first trace to a depth-3 leaf with 22
groups; 22→23 stays in capacity 32. The old partition probe becomes 16→17 and
grows capacity 16→32 without splitting. Those mathematical traces are not
predictions of total IC instructions. Geometry64's larger root, node copying
and decoding remain costs to measure.

`insert-trace.py` emits every path and population into `insert-trace.json`.
Its shape model uses the frozen XXH64 u64 projection and checks the independent
upstream vector recorded by the benchmark lane. Supporting committed counters
are in `bench/results/2026-10-17-{022339,025616}/merged/memory-summary.csv`.
The strict comparison and final Wasm provenance remain owned by the measurement
lane. No production change is made by this analysis.
