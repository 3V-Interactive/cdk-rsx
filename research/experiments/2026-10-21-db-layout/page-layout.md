# Stable Map page-layout experiment

Base: `9be1a6b3`. Worktree branch:
`experiment/db-layout-page-layout-20261021`.

## Research and design

Primary references:

- [SQLite file format](https://www.sqlite.org/fileformat2.html): table interior
  pages separate routing keys/child addresses from leaf payloads; a page's cell
  pointer array separates ordered navigation from payload placement. SQLite's
  index B-tree can instead carry payload in interior nodes.
- [WiredTiger B-trees](https://source.wiredtiger.com/11.3.0/arch-btree.html) and
  [data file format](https://source.wiredtiger.com/develop/arch-data-file.html):
  internal row-store pages carry routing keys and page addresses; leaf pages
  carry keys and values. Prefix compression reduces repeated key bytes. The
  architecture documentation cautions that it is not tied to every release.

Our fixed codecs and owning dynamic keys make a full B+tree conversion a
different ownership design: copied separator keys would need explicit retained
edges or another certified nonowning representation. There is no reason to
take that on merely to separate the search plane from inline values. Prefix
compression also needs a new generic key/comparator contract; encoded bytes are
not generally lexicographic keys.

The existing arena loads 4-KiB segments on a miss and lends initialized slices
directly for within-segment reads. A narrower key-first read followed by a
selected value/child read would add header/cache lookups without avoiding that
segment fill. Ordinary lookups therefore keep one complete-node scoped read.
The IC research lane reviewed this choice and the allocation-class boundary.

## Candidate A: byte-budget fanout

Replace the independent 31-key ceiling with a 2-KiB allocation budget for narrow
rows (key + value + child identity at most 64 bytes). Wider rows retain the
4-KiB budget and exceptionally large codecs retain the algorithm's three-key
minimum. Fanout remains odd, preserving the existing split/merge algorithm.

`Map<u64,u64>` changes from 31 keys / 1,016 payload bytes / 2,048 allocation
bytes to 61 keys / 1,976 payload bytes / the same 2,048 allocation bytes. A scalar
set changes from 31 keys / 768 payload bytes / 1,024 allocation bytes to 83 keys /
2,016 payload bytes / 2,048 allocation bytes. These are compiled geometries, not
complete-workload performance measurements. Denser nodes can reduce depth and
structural work but can increase per-mutation decoded/encoded working data.

No public API, owning carrier, Codec schema, generation check or workflow
behavior changes. `build.rs` already hashes `src/stable/map.rs` into
`COLLECTIONS_POLICY`, so checked root admission certifies the changed geometry;
no legacy reader or migration is added.

Validation uses the pinned `nightly-2026-10-15` compiler via `ver1/tools/env.sh`,
checksum freshness and the exclusively leased native target
`rrt/tmp/perf-round12/ownership-native`:

```sh
cargo metadata --manifest-path ver1/Cargo.toml --locked --offline --format-version 1
cargo metadata --manifest-path rrts/Cargo.toml --locked --offline --format-version 1
cargo test --manifest-path ver1/Cargo.toml --locked --offline -p cdk-rsx-collections -p cdk-rsx-stable
```

The native stable/collection test batch passes. Coverage includes mixed ordered
mutation, multi-level splits/rotations/merges, borrowed keys, range boundaries,
pop-first, bulk conversion, nested ownership, generation reuse, logical bounds,
invalid node headers/children, codec failures, and callback pin release. The
geometry test establishes slot bounds and the large-codec minimum. Logs and
resolved dependency metadata are under
`rrt/tmp/db-layout-20261021/page-layout/{native-a.log,*-metadata-a.json}`.

No Wasm or complete Heavy16 qualification is claimed here. The root lane owns
matched candidate measurements and lifecycle qualification.

## Candidate B: packed live prefix

This is a separate commit on A. It can also be applied without A to test packed
31-key nodes. Its recorded native run uses A's fanout (scalar capacity 61).

Replace the capacity-sized children plane and interleaved records with one
initialized prefix: the eight-byte header, live contiguous keys, live contiguous
values, then live child identities for branches. The fixed allocation size stays
the same; no extra leaf/interior type field, Storage call, pointer tag or variable
allocation policy is introduced. Structural writes allocate, initialize and copy
only this prefix. A scoped whole-node read validates the same allocation bounds
and live generation. Owned iterator/drain frames copy only the validated prefix.
Spare allocation bytes are never interpreted as rows or owning edges.

The count-dependent value offsets are saved by lookup only while its mutable
Map borrow protects the associated edit. Any structural count change rewrites
the complete live prefix. Existing-key replacement still decodes/writes exactly
the selected value. Split, merge, retirement and consuming-conversion ownership
algorithms are unchanged.

The literal format test establishes a three-row scalar leaf with 56 written
bytes, contiguous keys, then values. Its owned iterator frame uses one 56-byte
nonzeroed allocation, and the routing read still uses one loan. The corresponding
three-key branch writes 120 bytes including four child identities. At the
selected capacity 61 a full scalar leaf prefix is 984 bytes, versus A's
capacity-sized 1,976-byte write. At capacity 31 the equivalent prefixes are 504
and 1,016 bytes. These are local allocation/copy observations, not Heavy16
instruction results.

Both workspace metadata checks pass again. The same native test batch passes all
139 tests/doctests (`native-b.log`; build 0.86 seconds). The new format/observer
test also establishes that untouched capacity retains poison bytes, and invalid
headers fail before allocating an iterator frame. Existing ordering, range,
ownership, stale generation, bounds, corrupt-child, codec-error and pin-release
coverage runs against the packed format. The IC research lane reviewed offset
consistency, live-prefix bounds and Edit lifetime protection without finding a
functional blocker.

The source-qualified `COLLECTIONS_POLICY` changes from
`3729e3398d9d91d05b4ce48a5eaad78b35c8e92f79beec6032462d3525d559a2`
for A to
`492ab7f46ef2cf86ced73d9d510cb0411f0c45711da5a0c5b9e15203ba9d96db`
for A+B. This certifies both geometry and the changed packed interpretation;
there is no runtime format registry or predecessor reader.

Owner-page integration needs separate geometry measurement. A 64-byte owner
chunk prefix leaves 4,032 bytes: one rounded 2,048-byte scalar slot fits, compared
with three rounded 1,088-byte slots at capacity 31. Ordinary arena slabs fit two
2,048-byte slots. Thus A's denser fanout is not automatically a density win when
combined with the independently developed owner-page allocator. B keeps fixed
allocation sizes, so it does not create mixed leaf/branch group spans.
