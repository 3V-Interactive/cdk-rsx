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

The separate `stable` module supplies an offset-backed B-tree Map/Set, ring
Queue, contiguous Vec, immutable Blob/String, unique Cell and immutable Shared.
These use the one `cdk-rsx-stable` arena supplied by a Store frame. Native
containers above retain their ordinary direct operations.

Stable carriers implement fixed `Codec` plus explicit `StableValue` ownership.
Their normal Rust destructors are inert. Insertion consumes an owned carrier;
removal returns its ownership. Retire removed values which are not moved, and
use `stable::replace` when replacing an owning field. Shared `snapshot()` returns
a clonable read view which cannot be persisted; `share()` explicitly creates
another durable owning reference. Owning Shared deliberately has no Clone.

`get` returns a transient decoded `Read<T>` guard; `get_mut` returns `Edit<T>`
which writes its fixed row on Drop, independently of Store's deferred module
record publication at frame end. Neither exposes a reference into stable
memory or a consuming snapshot conversion. Cell additionally checks aliased
shared/exclusive loans by allocation identity. The inline-loans experiment keeps
four simultaneously live identities inline, adds dynamic overflow as needed,
and releases empty overflow before KEEP. Map nodes are bounded initialized
records, and iterators keep only one decoded node per level. Stable ownership,
schema interpretation and comparator contracts remain compiled release inputs;
these collections do not recreate the removed Store object engine.
