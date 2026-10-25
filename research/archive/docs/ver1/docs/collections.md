# Collections

Import Nyxus containers from `cdk_rsx_collections::nyxus`. They allocate through the explicit
Nyxus allocator and require recursively admitted `NyxusData` elements.
They live directly in owner-private Data and use ordinary Rust operations under
a module read/write guard; there is no Store read/write parameter per operation.

| Carrier | Implementation and ordinary operations |
| --- | --- |
| Map | BTreeMap with Nyxus nodes: get, insert, remove, entry, range, iteration |
| Set | BTreeSet with Nyxus nodes: membership, insertion, removal, ranges |
| Vec | retained buffer: push, pop, indexing, iteration, reserve, split_off |
| Queue | retained VecDeque: front/back operations and iteration |
| Box | retained owning allocation |
| Rc / Weak | concrete retained shared ownership; no tracing collection |
| String | retained UTF-8 buffer |
| SharedSlice / SharedString | immutable shared header+tail in one allocation |

Map is currently a B-tree, not the previous custom B+tree. Custom Ord is the key's
ordering; changes to ordering/hash semantics need reviewed conversion/reindexing.
A physical ABI certificate covers private nodes and payload layouts. `NyxusData`
alone does not establish cross-upgrade layout compatibility.

Global-owned std containers are transient. Explicit conversions allocate/carry
values into the right domain; relabeling a pointer's allocator is not allowed.
Containers may nest when every element is admitted. Module attachments belong in
ChildSlot/ChildMap, not ordinary data containers. Services and views are transient.

Independent collection crates use `cdk-rsx-engine-nyxus` and complete ABI recipes;
Store does not depend on the built-in structures. Native hash/radix/spatial
structures and former fallible encoded cursor APIs are not yet ported.
See [status](status.md) and [conventions](../../convention.md).

## Hylix collections

`cdk_rsx_collections::hylix` supplies Map, Set, Vec, Queue, Blob, String, Cell,
SharedCell and Shared over the exclusive `cdk-rsx-engine-hylix` arena. Hylix
records and collection descriptors implement fixed `Codec` and `HylixValue`
contracts. Store's Hylix adapter lends access within the same module tree and
actor scopes as Nyxus; its small kernel anchors still use retained memory.

Map and Set use offset-based B-tree nodes. Queue and Vec use stable ring buffers;
Blob and String own separately allocated bytes. Cell supplies scoped decoded
reads and writeback edits. Shared adds explicit counted ownership. These are new
implementations, not the removed encoded-object engine or an encoded retained
backend. Stable memory operations copy records into transient heap buffers.

Insertion transfers an owner; removal/pop returns one. Move the returned value
into another durable owner or explicitly retire it. Use `share()` for another
persisted Shared edge and `hylix::replace` for a displaced field. Read snapshots
are inert and ordinary Drop does not free stable values. Abandoning an owner
therefore leaks its allocation. Mutable guards must end inside their actor frame;
forgetting a guard traps rather than allowing delayed publication in another
frame. Raw Codec use is trusted infrastructure, not a client-input interface.

The [Hylix probe](../../../../../ver1/canisters/hylix-probe) demonstrates construction,
ownership, nested access and conversion. [RRts](../../../../../rrts/README.md) exercises
the complete workflow/transport workload. Correctness gates pass; the initial
stable workload is substantially slower than native RRT. See the
[cost and qualification reports](../../../../experiments/2026-10-20-stable-runtime/README.md)
before treating this experimental API as performance-qualified.
