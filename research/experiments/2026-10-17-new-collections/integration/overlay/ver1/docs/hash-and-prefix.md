# Hash tables, byte prefixes and approximate membership

These collections use the same Store resource and scoped field interfaces as
Map and the other collections. They need no new root hooks, runtime registry or
storage slots. Choose retained or stable placement in the owning module's
constructor. Its business methods use generated fields without passing Store.

| Collection | Key contract | Useful operations |
| --- | --- | --- |
| `HashMap<K, V>` | `K: StableHash + Eq`; bounded codecs | Exact lookup, insert/replace/edit, removal, unordered streams, bounded clearing |
| `HashSet<K>` | Same hash/equality contract | Exact membership, insertion/removal, stored-key lookup, unordered streams, bounded clearing |
| `RadixMap<V, MAX_KEY>` | Byte strings of at most `MAX_KEY` bytes | Exact lookup, byte-ordered ranges, prefix search, longest stored prefix, ordered streams, bounded clearing |
| `BloomFilter<K>` | `K: StableHash` | Approximate membership, insertion, input batches, configuration/statistics, logical clearing |

The existing `Map<K, V>` remains the ordered B+ tree for arbitrary `Ord` keys.
Hash maps do not provide key-ordered ranges. Radix order is unsigned byte order,
including empty keys and binary zero bytes. Use `text.as_bytes()` for UTF-8
paths. Big-endian fixed-width unsigned integers preserve numeric order as byte
keys; little-endian codec bytes generally do not.

## Declare memory and use it

```rust,ignore
// catalog/memory/v1.rs
#[derive(Persistent, MemoryContract)]
pub struct Memory {
    pub(in crate::catalog) records: HashMap<u64, Record>,
    pub(in crate::catalog) names: RadixMap<u64, 128>,
    pub(in crate::catalog) pinned: HashSet<u64>,
    pub(in crate::catalog) seen: BloomFilter<u64>,
}
```

Construct empty fields with `HashMap::new(write)?`, `RadixMap::new(write)?`,
`HashSet::new(write)?`, and `BloomFilter::new(write, expected_items)?` inside the
module's existing `ModuleRef::new_in` constructor. Parent memory stores only
the module's opaque `MemoryHandle`.

```rust,ignore
impl<A: MutAccess> CatalogView<'_, A> {
    pub fn add(&self, id: u64, name: &str, record: Record) -> Result<()> {
        self.memory.records()?.put(id, record)?;
        self.memory.names()?.put(name.as_bytes(), id)?;
        self.memory.pinned()?.insert(id)?;
        self.memory.seen()?.insert(&id)?;
        Ok(())
    }
}
```

Views remain small scoped capabilities. Iteration owns its traversal state only
when requested. Iterators return owned `Result` items, release Store borrows
between steps and work with ordinary Rust adapters. Mutating a traversed
collection invalidates its update-scope iterator. Mutation callbacks such as
`edit` hold the writer; compute from their supplied value instead of calling
another bound service from inside that callback.

Values may be opaque child-module handles. Moving a child from one collection
to another uses `take` and `put` inside one root scope. Its service remains
usable while temporarily detached; local variables do not keep it alive after
the scope ends. The complete [native composition fixture](../crates/cdk-rsx-collections/tests/new_collections_app)
has a declarative root, a Catalog using all four collections and a private Note
module. The [test](../crates/cdk-rsx-collections/tests/new_collections_composition.rs)
moves a Note from HashMap into RadixMap, reopens the Store and verifies retirement
after its final persistent attachment is removed.

## Upgrade collection values

An unchanged collection handle moves into the new module memory as an ordinary
field. When its value representation changes, import `UpgradeCollections` and
use `cx.rebuild_hash_map(old.records, convert_value)?` or
`cx.rebuild_radix_map(old.paths, convert_value)?`. Their `_with` forms also pass
the existing `UpgradeContext` to the converter for nested child upgrades.
They use the same bounded continuation, placement and alias-preservation engine
as the other collection adapters. Progress stores a logical source key and
reconstructs traversal after reopening; it never serializes trusted private
allocation addresses or rescans the entire prefix for every item.

These helpers preserve keys. They do not silently change key equality, hash
projection or the Radix key bound. Such representation changes need an explicit
conversion with defined duplicate-key behavior. An unchanged HashSet can be
carried forward directly; it has no value-conversion helper because it stores
only keys.

## Stable hashing is part of persisted data

`StableHash` supplies a deterministic hash and a `HASH_SCHEMA`. Built-in integer,
byte-array, bounded-string and bounded-byte keys use fixed XXH64 with seed zero
without a temporary allocation. Scalars use their fixed little-endian codec
representation; byte arrays and bounded bytes/text use their payload bytes,
without codec length framing. These built-in projections are frozen separately
from the default canonical-codec projection. The complete
collection contract includes both the key codec and hash mapping. Changing that
mapping requires rebuilding the collection; changing executable code alone must
not silently redirect saved keys into different buckets.

For a derived key whose equality compares its complete encoded value:

```rust,ignore
#[derive(Persistent, PartialEq, Eq)]
struct AccountKey { owner: [u8; 32], subaccount: u64 }
impl cdk_rsx_collections::StableHash for AccountKey {}
```

The default implementation hashes canonical codec bytes. If equality ignores
some fields, supply a matching projection and its own `HASH_SCHEMA`. Equal keys
must hash equally. `Option` and tuple implementations compose child hashes, so
a custom child's equality projection remains intact. Hash collisions do not
alias keys: HashMap still compares complete keys with `Eq`. XXH64 is not a
cryptographic or collision-attack-resistant hash. Its fixed algorithm is distinct
from Rust's implementation-dependent `Hash` byte stream or `DefaultHasher`.

## Bloom membership is a hint

`contains` returning false means the key has not been inserted since the most
recent clear. A true result may be a false positive; use an exact map or set when
membership changes application behavior. `insert` reports whether it changed any
bits, not whether the key was new. Repeated insertion is idempotent, and individual
keys cannot be removed.

The constructor records the expected capacity, rounded block count and seed.
The requested bits per item determine that block count; the default requests
twelve bits per expected item. That is a sizing choice, not a
guaranteed false-positive rate: distribution and occupancy matter, and inserting
beyond the expected capacity increases false positives. There is no exact item
count because keys are not retained. The filter cannot be resized or rehashed
without the source keys.

Carry an unchanged filter forward during a module upgrade. If its hash contract
or shape must change, build a new filter from an authoritative map, set or other
source of keys. Bits alone cannot recover its members or reconstruct another
hash mapping. A seed is part of the saved filter configuration, not an implicit
per-process random value.

`clear` advances a logical epoch. It resets membership while keeping its backing
pages for reuse; its speed must not be described as reclaiming all allocated
memory. Detaching the complete filter retires its resource through ordinary Store
reclamation. HashMap, HashSet and RadixMap `clear(budget)`
instead remove bounded numbers of entries and release their stored references.

The benchmark catalog measures the public methods in actual wasm64 canisters,
including committed large-map point operations, traversal and Bloom occupancy
controls. Compare complete canister-body costs and retained/stable memory figures;
algorithm names or native CPU timings alone do not establish IC performance.
