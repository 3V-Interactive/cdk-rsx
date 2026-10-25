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
