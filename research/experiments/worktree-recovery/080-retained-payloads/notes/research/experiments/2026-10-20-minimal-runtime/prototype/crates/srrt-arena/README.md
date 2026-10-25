# Explicit retained data foundation

`srrt-arena` keeps native standard-container algorithms and separates allocation
domains. Ordinary std containers use Global (the transient runtime); these thin
facades always carry the ZST `Retained` allocator:

```rust
use srrt_arena::{Map, Rc, RetainedData, String, Vec};
#[derive(RetainedData)]
struct Data { rows: Map<String, Rc<Vec<u64>>> }
let mut data = Data { rows: Map::new() };
data.rows.insert("items".into(), Rc::new(Vec::from([1, 2, 3])));
```

Vec/Map/Set/Queue transparently wrap std Vec/BTreeMap/BTreeSet/VecDeque with
Retained; Rc/Weak/Box use their corresponding concrete retained std types.
String preserves UTF-8 over retained Vec<u8> because std String fixes Global.
Constructors, later growth, nested insertions, clone, split and drop all use the
stored allocator. No global allocation mode switch, Slot, resource/edge graph,
collection codec, per-entry identity or delayed collection sweep is introduced.

The shared-allocation experiment adds `SharedSlice<T>` and `SharedString` for
immutable arrays/text. A thin owner points to one actual `repr(C)` allocation
header containing a private strong count, length and zero-length element array;
a checked trailing allocation stores the elements. Clone shares that owner,
without a second Vec allocation, mutable aliases, weak owners or resurrection.
The full physical walk covers the real header and element type. Its dynamic-tail,
count, initialization and destruction algorithms additionally require the exact
`SHARED_ALLOCATION_RECIPE_SOURCE` in the accepting catalog's source policy.
Fourcans policy v3 includes that file. This is a source-owned collection recipe,
and does not admit std's currently unsupported private Rc DST representation.
The focused source fixture is [shared-allocation](../../../../2026-10-20-minimal-upgrades/shared-allocation/README.md).
Native checks and compilation alone do not establish an IC performance benefit;
the complete matched workload selects this experiment.
Native backing runs are System-owned pinned pages under a process-global lock;
Wasm uses the existing platform Heap over Owner::Store page runs. Neither safe
API can reset a live Heap. An optional GlobalAlloc adapter exists for dedicated
probes; this crate does not select it as an application's Global allocator.

`RetainedData` is an unsafe recursive data contract with a derive for records and
enums. Global-owned containers, references, raw pointers, callbacks, trait
objects, cells/borrow guards, futures and opaque unreviewed types are excluded.
A hidden associated constant makes the marker non-dyn-compatible, so a typed Rc
cannot accidentally carry a vtable. Plain public Cell/RefCell/UnsafeCell are
excluded because they could mutate through a read view. Checked private module
infrastructure needs its own audited implementation and scope capability.
Ordinary Rust strong cycles and forgotten values remain ordinary leaks.

The whitelist is not an upgrade ABI certificate. The separate certificate must
cover concrete user and std layouts, allocator private representations, class
algorithms and page-provider assumptions. `allocator_layout_types()` supplies
Heap, Slab, PageHeader and FreeBlock; PageHeader would be missed by following
only the stored Heap pointer graph. ALLOCATOR_RECIPE_SOURCE pins the matching
class/free-list algorithms. The allocator owns bootstrap+64..80 and bootstrap+256..4096;
module directory and ABI guard bytes belong to the separate module runtime.
Unsafe `reopen()` requires that early/raw certificate and a quiescent handoff
before private Heap interpretation. Magic/size/compiler hashes alone are not
sufficient.

Serde serializes values and decodes recursively into retained facades; outputs
remain ordinary transient serializer buffers. This is a transport adapter,
not an image/export format, schema conversion or preservation of Rc sharing.
Do not cast/relabel a Global buffer as Retained; explicit conversions move its
admitted elements into a newly allocated retained buffer.

The native screen passes 28 checks: 10 Heap algorithm tests, 3 allocator
contract tests, 4 container tests and 11 negative compile fixtures. It checks changed
alignment, zero sizes, in-place zeroed growth, allocation failure preserving the
old block, cross-thread native allocator identity, nested growth/split/serde,
shared Rc/Weak/drop behavior, UTF-8 and borrowed-string hash consistency. No
Wasm build, actual IC recovery/rollback/KEEP or Heavy16 result exists for this
new foundation. Module/lifecycle integration and physical ABI certification are
separate work, and no performance improvement is claimed yet.

The only admitted external scalar is exact-version ic_principal 0.1.5 Principal:
its reviewed inline Copy representation contains len:u8 and bytes:[u8;29]. Tests
preserve every byte/length from empty through maximum 29. This explicit data-only
admission does not substitute for the Principal physical ABI certificate. The
Wasm bootstrap also asserts that the absolute Heap/marker addresses satisfy the
compiled alignments, so an incompatible future Heap alignment fails compilation.
