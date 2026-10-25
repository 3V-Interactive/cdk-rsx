# Direct retained collections

**Representation policy:** "retained collections" always means this native
family. Encoded collections placed in retained memory are deprecated, and their
construction path will be removed after existing consumers migrate. The target
API supports native retained collections and encoded stable collections only;
there will be no encoded-retained compatibility option. Owning and variable-size
native values are implemented in the prototype and have passed a dedicated
[actual IC lifecycle qualification](../../rrt/research/qualification/native-safety-ic.json).
RRT uses native retained collections and has
[matched application qualification](../../rrt/research/takt-native-heads-final-2026-10-19.md).
Earlier reference-free benchmark results do not measure these owning-value extensions.

One Store owns both representations. A memory record can select them by type:

```rust,ignore
use cdk_rsx_collections::{retained, stable};
use cdk_rsx_store::{MemoryContract, Persistent, Retained};

#[repr(C)]
#[derive(Clone, Copy, Retained)]
struct Entity {
    position: [i32; 3],
    health: u32,
}

#[derive(Persistent, MemoryContract)]
struct Memory {
    entities: retained::Map<u64, Entity>,
    history: stable::Map<u64, Event>,
}
```

Put this contract in the owning module's `memory/v1.rs`, with its usual opaque
`MemoryHandle`. `Event` uses the ordinary `Persistent` codec. `Entity` needs no
codec: its native layout is compiled into the retained collection's contract.
Both collections have `new(tx)` constructors. The type chooses the backing even
when the containing module has a different default placement.

The module's transient service still declares `memory: Memory<Mem::Memory>` and
derives `Bindings`. Its methods use the same generated field projections:

```rust,ignore
let entities = self.memory.entities()?;
entities.insert(id, Entity { position: [0, 0, 0], health: 100 })?;
let entity = entities.get(&id)?;
```

`retained::Map` is an ordered B-tree. `retained::HashMap` is an unordered table
with open addressing and backward-shift deletion. `retained::Vec` is a dense
indexed sequence. Native Deque and HistoryRing provide queues and bounded
histories; AppendLog gives monotonic positions and bounded prefix pruning over
the same queue engine. Cell stores a mutable native value, and Bytes owns immutable raw bytes.
These are separate implementations from the encoded
collections; changing the backing of an encoded Map does not select these layouts.
Both families use the same module definitions, scoped services, ownership graph
and root upgrades. Native collections can contain typed owning handles, including
child modules and other native collections.

## Native values and contracts

`Retained` describes fixed native slots: integers, floating-point values, booleans,
arrays, unit, typed owning handles and `#[repr(C)]` records of eligible fields.
Derive it with `Clone, Copy`. Raw pointers, untyped ResourceId values and ordinary
allocator-backed containers do not qualify.

`#[derive(Native)]` supports application records and enums through generated,
opaque native slots. Option uses an explicit tag. Bounded text, bytes and vectors
keep their declared bounds and own native payload storage; short byte/text fields
fit inline and empty vectors allocate no payload resource. Native Cell accepts
these application values. For hot metadata, use a compact fixed record with
handles to immutable payloads so changing a counter does not reconstruct the
payload. No value Codec runs on native payload access. Materializing a dynamic
application value can still copy its bytes.

For wide domain records, use `retained::NativeMap<K,T>` with `T: Native` and a
reference-free key. It keeps a compact ordered index and pooled value slots under
one owning collection, avoiding a separately identified Cell per entry:

```rust,ignore
#[derive(Native)]
struct Message {
    author: u64,
    text: BoundedString<256>,
}

// In the owning module's memory/v1.rs:
// messages: retained::NativeMap<u64, Message>,
let messages = self.memory.messages()?;
messages.put(id, Message { author, text })?;
let saved = messages.get(&id)?;
```

`get`, `insert` and `remove` return detached domain values; `put` discards the old
value and `replace` updates only an existing key. Ordered `range` and `keys` take
explicit bounds and a limit; `keys` skips value materialization. This map does
not expose the inline Map's borrowed `with_reader`/`with_writer` API. The complete
native slot must fit Store's compiled private-slot bound; immutable large fields
can use ValueSlot's Cell fallback. `IndirectMap<K,V>` is the lower-level variant
for already-native `V: Retained` slots.

Entries have key identity, not independent mutable handles: removing and reusing
a key creates a new logical entry, and `replace` does not distinguish those
generations. Use independently identified Cells when other owners must retain
mutable aliases. Both map forms retain nested owning handles and participate in
the root's complete upgrade contract and bounded reclamation.

`BoundedNat<N>` uses a 40-byte native slot with up to 32 magnitude bytes inline;
larger actual values own native byte storage. A large bound does not allocate
that capacity for a small number. Numeric slots preserve the full declared
unsigned range and have a different contract from byte strings and other bounds.
They use no value codec on native access.

BoundedBytes/String stay owned values: lifting and Clone still copy their bytes.
A private hint can reuse unchanged external native bytes when lowering in the
same Store opening, after the normal identity, owner, liveness and revision
checks. It owns no edge and is absent from codecs and native slots. Retired,
reused or reopened origins fall back to the authoritative owned bytes. Custom,
constructor and migration access adapters conservatively copy. Trusted raw
mutators of NativeBytes must publish a revision even when their observers are
owned deep clones; unsafe no-revision writes cannot preserve that guarantee.

Library code can store an immutable value's `Native::Slot` directly in a native
collection, avoiding a separate Cell resource. The existing scoped memory
capability supplies `lower(&value)` before insertion and `lift::<T>(slot)` after
reading; it never exposes Store to application clients. End collection arena
borrows before resolving or allocating payloads. Attach newly lowered owning
slots before the write scope ends, like newly constructed module handles.

`cdk_rsx_store::retained::ValueSlot<T>` provides an immutable typed slot
for this pattern. Native slots up to 384 bytes are embedded; larger slots own a
normal Cell. Concrete Native/Retained derives and scalar slots select exact
backing bytes or a 32-byte fallback handle. Generic and custom Retained
implementations use the conservative 384-byte default. Selection is static and
adds no runtime tag or consumer feature flag. `memory.service(&slot).get()` lifts
the application value. Publish replacements through the containing collection or
head so owning aliases are tracked. The slot has no independent mutable identity.
ABI2 includes the selected buffer extent/alignment, policy and child contract;
old fixed-capacity images are rejected without a legacy reader.
Takt also uses this representation for private immutable prepared requests.
That replaces its old Cell<Request> field and changes the recursive root
contract. The [qualification](../../rrt/research/persistent-request-origin-mapper-2026-10-19.md)
proves old-layout rejection and fresh-layout changed-binary KEEP with exact
65,536-byte request arguments. No old-layout reader or prototype conversion is
provided. Public request limits and encoded-envelope admission are unchanged.

For library-defined byte storage, `retained::dynamic::ByteSlot<N, TEXT, INLINE>`
allows a compiled inline capacity; the default is 32 bytes. Larger values use
native byte resources. Changing inline capacity changes the retained contract,
not the maximum accepted payload. Capacity must fit the external resource identity
and be a multiple of eight; invalid capacities fail build-time validation.
Reactor uses 256 bytes for bodies and the compact default for route identifiers,
with widened private records behind IndirectMap. Choose such policies from
matched workloads: increasing inline capacity also enlarges short records.

The derive records field names, offsets, total size, alignment and nested ABIs.
Typed handles include the native identity layout and complete child contracts.
Collection contracts also include their private geometry. Reordering fields can
change the native ABI even when an ordinary `Persistent` wire codec is unchanged.
The root's saved-contract check rejects that change unless the declared upgrade
uses the old and new contracts explicitly. There is no runtime schema traversal
or per-element validity scan on lookup.

Values use unaligned native loads and fieldwise stores. Fieldwise writes leave
initialized padding intact instead of copying uninitialized Rust padding into
the byte arena. Only initialized live slots may be read. Cold upgrade-continuation
decoding validates tags and field representations first; ordinary native reads
rely on the initialized-slot invariant. The direct
representation is a little-endian ABI, not arbitrary Rust heap persistence.
Custom `unsafe impl Retained` code is a trusted layout implementation boundary.
Native graph anchors use `retained::graph_anchor::<T>()`, separately from encoded
codec type anchors. Keep that distinction when implementing a custom native
descriptor for a type that also has an encoded representation; intentionally
forwarding the same complete descriptor needs no second identity.

The HashMap currently uses the existing `StableHash` contract for its keys.
Integer keys hash directly. A custom key's default `StableHash` may invoke its
codec; implement its deterministic hash directly when that cost matters. Values
and Vec/ordered Map elements need no codec.

## Fast scoped loops

Individual `get`, `insert`, `remove` and indexed Vec methods admit the resource
and return owned `Copy` values. For a hot loop, keep one synchronous admission:

```rust,ignore
entities.with_reader(|rows| {
    let mut total = 0;
    for id in ids {
        if let Some(entity) = rows.get(&id) { total += u64::from(entity.health); }
    }
    Ok(total)
})?;

entities.with_writer(positions.len(), |rows| {
    for (id, position) in positions {
        rows.insert(id, Entity { position, health: 100 })?;
    }
    Ok(())
})?;
```

The writer's `additional` allowance reserves room for that many net new entries
before lending memory. Map enforces this scoped bound; HashMap and Vec may accept
more when physical capacity remains, but callers must not rely on exceeding the
allowance. `0` is appropriate for edits/removals that do not add entries. Readers
and writers cannot escape the callback, call another bound service while the
backing is borrowed, or cross `await`. End the callback before calling another service.
Expected business errors belong before persistent mutation. A write callback
failure traps through Store; the IC rolls back the execution.

## Segments, growth and lifetime

The shared allocator continues to own every block. Native collections keep
private directories of segment addresses and address slots/nodes after
one scoped resource admission. The capability does not scan every segment, read
unrelated allocation headers, allocate a per-node scratch buffer, or call a value
codec. Selected segment/node bounds still protect native memory access.

The admitted root directory may be a bounded, coherent transient copy, separate
from the actual retained arena containing nodes. The author callback receives
a `RetainedRegion` with bounded windows into the arena and a separate
root-directory slice. Store indexes up to 32 disjoint control ranges in a sorted
array; immutable callbacks hold Rc snapshots. Managed writes, root
replacement, direct payload edits and frees maintain the copies. No backing
pointer or borrowed view survives a callback, and empty reads are not cached.
This changes neither collection layout nor ownership. Only root directories at
most 4 KiB are copied, within a 16 KiB payload budget plus bounded bookkeeping.
Larger directories use direct reads; many-module working sets may evict controls.
The measured independent-lookup saving is not guaranteed at those scales. Fresh
Store open/KEEP starts with an empty cache. The selected combination's
[qualification](../../research/experiments/2026-10-18-retained-upgrades/selected-qualification.md)
is separate from the earlier isolated cache benchmarks.

Map keeps separate pools for leaves, branches whose children are leaves, and
higher branches. Each pool starts with one node, grows geometrically, then uses
its normal segment size. Small nested maps do not allocate a full 32–64 KiB pool
on their first insert. Leaves omit child slots; grouping upper routing levels limits
their spread among the more numerous bottom branches. A count/height header
preserves pool selection across splitting, root collapse and free-slot reuse. Private Map links store
32-bit compressed retained offsets plus a pool tag. Reads decode a node address
directly; only allocation follows the segment directory. Nodes round to four-byte
strides and newly allocated segments must fit the link domain (below 8 GiB,
covering the 6 GiB wasm64 profile). Native access still bounds the selected extent
and node count. Pool geometry, count/height encoding and the links are part of the persisted
collection contract; changing from indexed links or two pools requires a new
physical format. The earlier format-4 three-pool layout has matched measurements
and incompatible-format rejection evidence in that qualification. The format-5
small-pool extension has native regression coverage; fresh IC measurements are
pending. Map and Vec append segments as they grow. A directory may grow independently of
its payload. HashMap groups hashes, keys and values into small tiles within each
segment, reusing one selected-segment proof for a successful lookup. The tile
geometry is part of its compiled native contract. HashMap and Vec iterators reuse
the current segment bounds within their immutable scope. HashMap grows its capacity
and rehashes into new segments; this can temporarily retain old and new tables. Growth happens outside a borrowed view.
Neither native offsets nor typed references escape as public handles.

The backing capability describes an address range without borrowing that entire
range as a Rust slice. Each node or segment window is separately bounded by its
size, address range and lifetime, respecting Rust's slice validity requirements.
Growth remains excluded while a view is borrowed. Native contracts and the
platform's saved wasm64 ABI and geometry are checked across upgrades before
an existing graph can be opened.

Logical mutations update owning edges after the native arena borrow ends.
Rotations, rehashes and physical slot moves preserve edges. Batched changes
cancel unchanged references, attach new children, then release old ones.
Reference-free values skip this bookkeeping. Owning `clear` must release its
children and is not constant time; use bounded removal for large collections.

`clear` resets logical contents for reuse; it is not a promise to shrink the
Wasm high-water mark. Detaching the last persistent collection handle schedules
ordinary Store retirement and bounded physical reclamation. Module handles,
aliases, stable/retained crossings and trap rollback remain one ownership domain.
There is no second Store, native tracing GC, local journal or startup graph scan.

## Upgrades

Unchanged native collection handles are adopted directly. Retained bytes survive
the controlled KEEP upgrade while startup rebuilds transient services. Changing
a native value layout is explicit:

```rust,ignore
use cdk_rsx_collections::retained::UpgradeRetained;

let entities = cx.rebuild_retained_map(old.entities, |entity| Ok(Entity {
    position: entity.position,
    health: entity.health,
    level: 1,
}))?;
```

The successor memory version owns the target `Entity` and imports the frozen
predecessor. The adapter uses the existing bounded continuation, alias and cutover
engine; source reads and target inserts are batched. Only upgrade continuation
state uses a private native-slot encoding. Normal collection access does not.
The source remains available until cutover and cleanup, so a value rebuild can
temporarily need both representations. This is not a consuming migration.

This first implementation supplies the ordered Map conversion adapter. Changed
HashMap/Vec element layouts still need an authored `CollectionConversion` adapter;
unchanged handles can be adopted. Owning continuation values retain their child
references across pauses. A changed native Cell payload still requires an
authored conversion; Native does not infer migration semantics.

The saved recursive contract includes the native element ABI and collection
geometry, including HashMap/Vec directory and segment layouts. These checks run
at the existing root/admission boundaries; signatures are computed at build
time. A business-method change alone does not change them. Physical platform
and Store formats have separate startup guards, before their memory is adopted.
Changing `Ord`, equality or custom hashing semantics may require a rebuild even
when native bytes and signatures match: executable behavior cannot be inferred
from a layout contract. Library authors must advance the relevant explicit format
version when changing representation rules not captured by compiled geometry.

For encoded stable maps, import `stable::UpgradeStable` and use
`cx.rebuild_stable_map` or `cx.rebuild_stable_hash_map`. Their `_with` variants
also support nested child conversions. These forward to the existing conversion
engine and preserve the stable wrapper, placement and shared aliases.

## Evidence

The reproducible PocketIC comparison lives in
[`bench/retained-native`](../../bench/retained-native/README.md). It separates
complete scoped operations from admitted hot loops, uses the same native
algorithm on ordinary heap buffers, and includes Rust standard collections and
encoded retained/stable controls. IC region tracking still applies to direct
retained loads and stores; direct access does not imply universal heap parity.
The [IC review](../../research/2026-10-18-retained-native-ic.md) records the
target-specific and safety gates. Dated reports carry measured results rather
than this architecture guide.
The [18 October results](../../bench/retained-native/benchmark-2026-10-18.md)
include all three population sizes, memory, ordinary calls, warm loops and
actual KEEP, native layout conversion, rollback and lifetime qualification.

The [selected combined experiment](../../research/experiments/2026-10-18-retained-upgrades/selected-qualification.md)
records 791 native tests, ten actual IC upgrade artifacts and twelve matched
100k-entry cohorts. It keeps normal public calls, admitted loops and the separate
entry diagnostic distinct, and records the stable-write/population and HashMap-clear
tradeoffs. These are source-specific measurements, not a universal performance guarantee.

The [owning-value safety fixture](../../rrt/bench/native-safety/README.md) runs
five canonical wasm64 artifacts on PocketIC 16. It covers a 1,100,001-byte
segmented payload, out-of-line bounded strings/vectors, bool/Option/enum slots,
opaque child aliases in native Map/Cell/Deque, movement and partial detachment,
a late endpoint trap, unchanged KEEP and subsequent writes. A same-size nested
u64-to-i64 ABI change is rejected atomically; an explicit root/child V1-to-V2
conversion to u128 preserves shared child identity and survives another KEEP.
BoundedNat replacements between inline and external magnitudes survive KEEP
and roll back on traps; a changed bound is rejected despite equal slot sizes.
A record used in both stable encoded and native retained storage rejects a
native field reorder even when its encoded contract and native size stay equal.
Separate SDK tests cover recursive native Cell/Slice descriptors and mixed
encoded/native graph identities; the IC fixture uses a nonrecursive mixed record.
The saved source and artifact receipts bound this correctness evidence. It is
not a throughput measurement or qualification of all possible native layouts.
