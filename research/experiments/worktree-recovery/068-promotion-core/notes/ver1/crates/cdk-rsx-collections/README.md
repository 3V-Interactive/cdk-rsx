# Native retained collections

These native facades explicitly carry `cdk_rsx_memory::Retained`:

```rust
use cdk_rsx_collections::{Map, Rc, RetainedData, String, Vec};
#[derive(RetainedData)]
struct Data { rows: Map<String, Rc<Vec<u64>>> }
let mut data = Data { rows: Map::new() };
data.rows.insert("items".into(), Rc::new(Vec::from([1, 2, 3])));
```

Derives require a direct `cdk-rsx-memory` Cargo dependency. Vec/Map/Set/Queue use
std Vec/BTreeMap/BTreeSet/VecDeque with Retained; Rc/Weak/Box use corresponding
concrete retained std types. String preserves UTF-8 over a retained Vec. Growth,
clone, split and destruction keep the explicit allocator. Serde serializes values
and decodes retained containers; transport output remains transient and serde
does not preserve Rc sharing.

`SharedSlice<T>` and `SharedString` share immutable bytes/elements in one
source-owned header-and-tail allocation. They expose no mutable alias, weak
owner or raw constructor. The actual header/element physical graph plus checked
allocation/initialization/count/drop recipe must be certified together.
`COLLECTIONS_POLICY: [u8;32]` hashes these exact algorithms on the build host;
include it in every accepting closed catalog, together with Memory's
`ALLOCATOR_POLICY`, module semantics and concrete physical roots.

Collections depend on Memory, not Store. They have no value slots, resource-edge
graph, codec, per-entry identity or collection sweep. Store accounts only opaque
module ownership. RetainedData trait and derive are reexported for authoring;
allocator lifecycle stays in Memory.

This replaces the previous encoded/native object-handle collection engine with
the selected minimal-runtime implementation at `e2e6dd70`. StableMemory remains
a Platform byte provider. Stable collection integration is pending; this crate
does not claim stable containers or retain placement/compatibility APIs.
