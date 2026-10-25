# NodeStore deletion: reproducible structural replay

This artifact compares the frozen `old-205256` benchmark source with the
`local-buddy-packed-delete` candidate. It models the B+ tree topology and the
number of keys processed by complete node loads/saves. **It does not attribute
IC instructions, backend reads/writes, bytes copied or page faults.**

Run from the repository root:

```sh
python3 research/artifacts/2026-10-16-node-delete-replay/replay.py
```

The deterministic output is recorded in [results.json](results.json).
[source-identities.json](source-identities.json) identifies both archived source
trees, relevant source members, geometry and raw benchmark files by SHA-256.
The script verifies these hashes without extracting files, then checks its freed
block counts/bytes against all three recorded trials in both placements. It
requires those existing local benchmark archives; it performs no build or IC run.

Both cases start from a fresh population of 100,000 nodes inserted in order.
`remove-single` removes ordinal 50,000. `remove-batch` removes 32 evenly spaced
ordinals, exactly `i * 99_999 // 31`, in ascending order. NodeStore's monotonic
serial keys can have gaps; replacing them with insertion ordinals preserves
comparisons and tree topology.

| Geometry | Original | Candidate |
|---|---:|---:|
| Leaf capacity | 32 | 32 |
| Fixed `u64` branch capacity | 32 | 128 |
| Branch index payload capacity | 896 B | 3,392 B |
| Branch buddy allocation | 1,024 B | 4,096 B |
| Store allocation header | 96 B | 64 B |
| First arena data offset | 28,672 B | 25,088 B |

The candidate's Store geometry has 32 arenas per authority band, a 512-byte Store
header and a 16 KiB live-bit prefix followed by the 8 KiB buddy table for arena 0.
The replay records this context but does **not** model placement or page costs.

| Modeled work | Single original | Single candidate | Batch original | Batch candidate |
|---|---:|---:|---:|---:|
| Fully decoded branch keys | 178 | 414 | 5,010 | 12,305 |
| Encoded branch keys | 113 | 285 | 3,513 | 8,370 |
| Full branch loads | 11 | 6 | 291 | 185 |
| Branch saves | 5 | 3 | 166 | 93 |
| Leaf merges | 1 | 1 | 31 | 31 |
| Branch merges | 2 | 1 | 40 | 31 |
| Freed blocks | 4 | 3 | 102 | 93 |
| Freed allocation bytes | 3,584 | 5,632 | 88,576 | 174,592 |

The last two rows match the independently measured allocation counter deltas
in every trial. They count a leaf index and payload slab for each leaf merge,
and an index allocation for each branch merge. Completed sorted-insert leaves
retain a grown 512-byte slab in the original; the candidate reserves that same
allocation size. The replay does not model general payload reallocation.

Sequential insertion leaves many nodes at their minimum occupancy. Removing a
key can therefore merge both its leaf and an ancestor. The candidate's packed
descent avoids materializing unchanged ancestors, but it cannot take that
shortcut when a child underflows. Although it performs fewer full branch loads
and frees, each wide branch contains more keys to decode and rewrite. This is a
specific collection-layer explanation worth profiling, **not proof that these
key counts account for the entire measured instruction regression**.

The replay follows these functions in the archived `map.rs` sources:

| Function | Original line | Candidate line |
|---|---:|---:|
| `insert_entry` | 949 | 998 |
| `delete` | 1,048 | 1,107 |
| `rebalance` | 1,109 | 1,191 |
| `save_with_slab` | 1,335 | 1,417 |

`NodeStore::remove` is unchanged at `nodes.rs:245`: namespace equality followed
by `Map::remove`. The benchmark probes and deletion cases are at
`runner/src/api_cases/node_store.rs:87` and line 331 in both archived snapshots.

The model counts full branch `load` materialization and branch `save`
serialization. Packed binary-search comparisons, node-header reads, codecs for
values, reference bookkeeping, allocator validation, descriptor publication,
Store caches and IC memory instrumentation are outside its scope. It implements
only these two non-root-collapsing deletion fixtures. All IC instruction numbers
in the output come separately from the raw benchmark files, not from the model.
