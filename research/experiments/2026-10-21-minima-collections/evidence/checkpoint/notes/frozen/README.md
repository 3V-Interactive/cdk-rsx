# Frozen candidate handoff

Implementation commit: `b14abf6a` (three owned files only), based on foundation
`a1661f57` (local cherry-pick `1862946d`) and original base `c2e3b59e`.

Implemented in the separate `cdk-rsx-collections-minima` crate:

* `FrozenHashMap<K,V>` and `FrozenHashSet<K>`: two distinct full 4 KiB bucket
  choices, complete fixed keys, bucket-local `FixedKey::Ord` binary search,
  primary-first assignment, finite reseed/grow budget and independent one-time
  input coverage/choice/order verification before payload allocation.
* `FrozenSortedMap<K,V>`: packed leaves followed by a bottom-up child-maximum
  directory, point lookup and bounded synchronous ordered streaming. Leaves are
  contiguous, so a scan with no start reads exactly one node per leaf.

Both are move-only Nyxus descriptors over the foundation's collection-exclusive
64 KiB blocks. Borrowed workspace is last in each operation. Key/value contracts
and engine/collection source policies are dependencies of each type contract.
No private allocator engine, overflow chains, fingerprints, migration/adapters
or multimap candidate were added.

## Validation

Pinned compiler, full dependency metadata, locked offline:

```sh
export CARGO_TARGET_DIR="$PWD/ver1/target"
source ver1/tools/env.sh
cargo metadata --manifest-path ver1/Cargo.toml --offline --locked --format-version 1
cargo test --manifest-path ver1/Cargo.toml -p cdk-rsx-collections-minima --offline --locked
```

The target is exclusive to the assigned frozen worktree. This is a focused
native build, not a full SDK or canister build. Cargo formatting passed.

`native-tests.log`: **3 unit + 6 integration + 2 compile-fail doctests passed**.
The tests use independent BTreeMap/BTreeSet key/value oracles, full counts and
instrumented Storage. They check exact one/two-node hit bounds, exactly two
nodes for misses, no writes during lookups, full aligned fetch spans, disjoint
collection blocks, foreign-owner rejection, zero-width set values, all byte
patterns, a custom descending Ord contract, directory/leaf shape, sorted scan
limits/early stop and duplicate/input-limit rejection before payload allocation.

An adversarial key set gives 511 keys the same two choices for two 255-entry
buckets. Exhausted construction returns Capacity without growing or allocating
payload, and an existing map remains readable. A second seed or one allowed
growth step succeeds and every original key/value is checked. The transient
placement verifier separately rejects missing, repeated and illegal entries.
Compile-fail doctests prove excessive record width and singleton directory
fanout are rejected at const evaluation.

## Public API for the shared harness

```rust
FrozenHashMap::<K,V>::build(storage, entries, HashBuildConfig::default(), ws)
hash.get(storage, &key, ws)
hash.stats() // entries,buckets,bucket_capacity,primary_entries,attempts,growth_steps
FrozenHashSet::<K>::build(storage, keys, HashBuildConfig::default(), ws)
set.contains(storage, &key, ws)
FrozenSortedMap::<K,V>::build(storage, entries, SortedBuildConfig::default(), ws)
FrozenSortedMap::<K,V>::from_sorted(storage, entries, SortedBuildConfig::default(), ws)
sorted.get(storage, &key, ws)
sorted.scan(storage, Some(&start), limit, |key,value| true, ws)
```

Both expose `len`, `is_empty`, `block_count`, and consuming `retire`. Sorted also
exposes `height`, `node_count` and `leaf_count`. The parent integration must add
the module declarations/reexports to the shared crate lib; the local lib change
was intentionally omitted from the candidate commit to avoid ownership overlap.

See [research.md](research.md) for primary-source links and measurement scenarios.
Native read counts are algorithmic evidence only. **PocketIC instruction,
charged-page, lifecycle, rollback and KEEP evidence remains with the parent
shared benchmark**; no IC performance improvement is claimed here.

## Limits and selection criteria

Construction keeps finite transient input and index arrays and sorts off the hot
path. The simple primary-first placement algorithm may reject a key set that a
more expensive relocating solver could place. It fails safely and can reseed or
grow only inside its configured finite bounds. The deterministic hash is not a
cryptographic or adaptive-adversary defense; lookup and builder bounds remain
explicit for adversarial keys. Large values must fit inline in one node, and
the sorted directory requires at least two children per node.

Whole-block rounding can dominate tiny tables. Retain either candidate only
when matched actual-IC costs and capacity show a useful advantage. Hash cannot
stream sorted entries; sorted remains the exact ordered baseline. A separate
fixed multimap was omitted because it had no demonstrated advantage over
composite fixed keys or a purpose-built later layout.
