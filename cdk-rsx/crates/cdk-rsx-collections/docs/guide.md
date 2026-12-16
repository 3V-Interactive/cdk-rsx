# Collections

Import native retained carriers from `cdk_rsx_collections::nyxus` and stable
carriers from `cdk_rsx_collections::hylix`. They operate inside their owning
module's actor frame. [Conventions](../../cdk-rsx-store/docs/authoring.md) defines access and attachments;
[engines](../../../../docs/engines.md) explains storage selection.
Experimental fixed-width stable collections are in the separate
`cdk-rsx-collections-minima` crate.

## Nyxus

These are the current native carriers:

| Carrier | Representation and operations |
| --- | --- |
| `Map<K, V>` | `std::collections::BTreeMap<K, V, Nyxus>`; get, insert, remove, entry, range, iteration |
| `Set<T>` | `std::collections::BTreeSet<T, Nyxus>`; membership, insert, remove, range, iteration |
| `Vec<T>` | `std::vec::Vec<T, Nyxus>`; push, pop, indexing, reserve, split |
| `Queue<T>` | `std::collections::VecDeque<T, Nyxus>`; double-ended operations and iteration |
| `Box<T>` | Unique retained allocation |
| `Rc<T>`, `Weak<T>` | Concrete retained shared ownership and weak references |
| `String` | Retained UTF-8 buffer |
| `SharedSlice<T>`, `SharedString` | Immutable shared header and payload in one allocation |
| `SharedBytes`, `SharedText` | Checked immutable byte/UTF-8 ranges retaining a shared byte allocation |

`NyxusGraph` comes from a separate crate; see [graphs](#graphs) for its use cases
alongside the Minima layouts.

Map and Set use the key's `Ord`. Guarded access uses ordinary Rust container
operations and lifetimes, without per-row encoding or a Store argument. Range
iterators provide no persistent snapshot; client pagination should carry owned
keys and bound the work per call.

Elements recursively satisfy `NyxusData`, which excludes transient allocations,
borrowed/static references, code pointers, futures, guards and hidden module
attachments. Nest admitted carriers as needed. `NyxusData` does not certify
cross-binary layout or interpretation; [upgrade admission](../../cdk-rsx-store/docs/upgrades.md) does.

Convert transient input explicitly. `nyxus::Vec::from_transient` moves admitted
elements into a newly retained buffer; retained `String` implements conversion
from text. `from_std` accepts the corresponding container already using the
Nyxus allocator. Relabeling a Global allocation is not a valid conversion.
Serde/Wire serialization encodes values separately from their native layout.

`SharedSlice::<u8>::from_reader(len, fill)` lets a reader initialize its one final
header-and-payload allocation directly. The callback receives uninitialized
bytes and returns a valid initialized slice covering exactly that destination;
a foreign or short span traps before publication. Empty bytes skip the callback.
Constructors trap on allocation or fill failure, so perform expected business
checks first. `SharedString::from_utf8(shared_bytes)` checks UTF-8 and adopts that
same immutable allocation; invalid input is dropped and returns `Utf8Error`.

`SharedBytes::whole(shared_bytes)` adopts an existing byte owner;
`copy_from_slice` and `from_reader` construct one directly. Its private descriptor
contains the thin `SharedSlice<u8>` owner and two `u32` range words (16 bytes on
wasm64). `slice(start..end)` checks a range relative to the current span and
returns `Option<SharedBytes>` without allocating or copying bytes. Clones retain
that same allocation. `as_slice` borrows only the selected range.
`SharedText::from_utf8(span)` validates only that span and adopts it without a
copy; text `slice` also checks UTF-8 boundaries. Both are ordinary `NyxusData`
carriers, whose physical graph includes the actual shared allocation header and
whose interpretation policies include initialization, bounds and final Drop.

For sequential packet admission, a transient `SharedBytesBuilder::new(capacity)`
allocates and zero-initializes one bounded byte owner.
`append_from_reader(len, fill)` writes directly into its unused tail and returns
`Option<SharedBytes>` that can be queued immediately; `append_copy(bytes)` does
the same for an existing slice. Capacity refusal calls no reader and publishes
nothing. Later appends cannot touch published ranges, even while a caller holds
their borrowed slices. Failed fills reinitialize only their unpublished range;
they leave earlier spans untouched. Keep this exclusive builder synchronous;
it is not `NyxusData` and exposes no complete owner or mutable projection.

Every span, including an empty one, pins its complete backing allocation.
Dropping a builder or intermediate span does not free bytes still retained by
another span; the last owner frees the complete original allocation. Consume and
drop packet spans as work completes. Explicitly copy a small long-lived subset
with `SharedBytes::copy_from_slice(span.as_slice())` or
`SharedText::from(text.as_str())` when keeping its packet alive would waste space.
Span lengths and builder capacities exceeding `u32::MAX` trap before allocation.

Retained `Rc` provides ordinary reference counting without tracing collection.
Strong cycles and forgotten owners can leak. Module ownership belongs in
`ChildSlot`/`ChildMap`; transient service `Rc` and `ModuleRef` are separate from
these retained data carriers.

## Hylix

Hylix uses fixed `Codec` descriptors and recursive `HylixValue` ownership:

| Carrier | Representation and access |
| --- | --- |
| `Map<K, V>`, `Set<T>` | Offset-based B-tree; lookup, mutation, ordered ranges and iteration |
| `Vec<T>`, `Queue<T>` | Stable sequence/ring storage; indexed or double-ended operations |
| `Blob`, `String` | Owned stable bytes and UTF-8 text; copy into transient output explicitly |
| `Cell<T>` | Unique mutable record with `read()` and writeback `edit()` guards |
| `Shared<T>` | Counted durable owner with decoded reads |
| `SharedCell<T>` | Counted mutable record with read/edit guards |

Map ordering uses `hylix::Key`; the ordinary `Ord` implementation covers suitable
scalar keys, and custom keys can compare immutable stable payloads through the
borrowed storage provider. Such comparison must not reenter its storage context.

`Map::range`, `Map::range_keys` and `Set::range` borrow non-`Copy` endpoints.
Use `map.range(&low..&high)` with existing Hylix strings in a read or write
frame. The iterator never retires the endpoints. Keep their owners and move or
retire them after use. Borrowing a freshly allocated raw temporary would still
abandon its owner. In a write frame, use scoped owners for temporary endpoints.

```rust
use cdk_rsx_collections::hylix::{Map, String, ownership};

fn count_names(names: &Map<String, u64>) -> usize {
    ownership::scope(|owners| {
        let low = owners.string("a");
        let high = owners.string("z");
        names.range_keys(&*low..&*high).count()
    })
}
```

Full ranges (`..`) and copied keys (`1..=5`) work directly. For a generic
helper that forwards bounds by value, require `R: hylix::KeyRangeBounds<K>`.
For arbitrary `R: core::ops::RangeBounds<K>`, take `bounds: &R` and pass
`(bounds.start_bound(), bounds.end_bound())`. Custom `Copy` key codecs that
represent stable resources still require explicit ownership management.

### Continue a read-only page after a text key

A `Map<hylix::String, V>` supports point lookup with `&str`. Its range
endpoints use the stored key type. A read-only query cannot allocate a
temporary stable string to seek from a client cursor. For short identifiers
with a fixed byte bound, an inline key makes the cursor independent of the
old row. Choose the representation when defining the table.

```rust
use cdk_rsx_collections::hylix::Map;
use core::ops::Bound::{Excluded, Unbounded};

type Code = [u8; 24];

fn key(text: &str) -> Option<Code> {
    if text.is_empty() || text.len() > 24 || text.as_bytes().contains(&0) {
        return None;
    }
    let mut code = [0; 24];
    code[..text.len()].copy_from_slice(text.as_bytes());
    Some(code)
}

fn page(map: &Map<Code, u64>, after: Option<Code>) -> (Vec<Code>, Option<Code>) {
    let bounds = (after.map_or(Unbounded, Excluded), Unbounded);
    let mut keys = map.range_keys(bounds).map(|k| *k);
    let rows: Vec<_> = keys.by_ref().take(16).collect();
    let next = keys.next().and_then(|_| rows.last().copied());
    (rows, next)
}
```

Validate inserts and incoming text cursors with the same `key` function.
Reject an invalid cursor before calling `page`. Reserving zero for padding
keeps prefixes ordered (`A` before `AA`) and prevents aliases. Continue
after the last **returned** key, even if it has since been deleted. Each
call reads the current map. Changes before the cursor require a new scan.
For an existing table, changing its key representation requires migration.

`Map::range_keys(bounds)` streams borrowed keys without decoding or validating
their values. It retains checked node headers, allocation identities, key order
and range bounds. Use ordinary `range`, `keys` or explicit value reads when
value-codec validation is required; those existing paths retain their behavior.

Reads return decoded transient `Read` values, rather than references into stable
memory. Row `Edit` guards publish to the arena on Drop; all guards must end inside
the actor frame. Replacing an owning field still needs retirement or transfer.
Named `Codec` structs also expose typed `FIELDS` spans for projected access;
projection retains the enclosing module borrow and does not infer ownership.
See the [collection source](../src/hylix/mod.rs)
and [ownership examples](../tests/hylix_ownership.rs). For a named row with
owned fields, open `cdk-rsx docs cdk-rsx-collections tests/hylix_named.rs`.
In the [populated example](../tests/hylix_named.rs), `from_owned_fields`
bundles the plain count, shared blob and owned blob inside the ownership
scope. The same scope transfers the assembled row into the map with `insert`.

### Transfer owners explicitly

Insertion consumes a durable owner; removal/pop returns that owner. Move it into
another durable field or call `hylix::retire`. Use `hylix::replace` to retire a
displaced field. Ordinary Rust Drop and decoded read snapshots are inert; they
do not reclaim stable allocations. Abandoning a raw removed owner can leak.

Prefer `ownership::scope` for construction, remove/pop, field take/replace and
sharing. Its branded `Owned` values cannot be cloned, encoded or escape the
lexical scope. Unused owners retire; insertion and replacement transfer them.
Inside an active write frame, with the actual mutable record field:

```rust
use cdk_rsx_collections::hylix::{Blob, Queue, ownership};

fn replace_backlog(backlog: &mut Queue<Blob>, input: &[u8]) {
    ownership::scope(|owners| {
        let mut next = owners.queue();
        next.push_back(owners.blob(input));
        next.replace(backlog);
    });
}
```

This helper cannot infer ownership from an arbitrary decoded alias or repair an
abandoned enclosing raw record. Forgotten temporary owners or writers reject
frame finalization instead of silently publishing a leak. Raw Codec operations
remain trusted storage infrastructure, never client-handle decoding.

`share()` creates another counted durable edge; `snapshot()` creates a borrowed
view. Shared owners have no ordinary `Clone`. `SharedSnapshot` can be cloned but
cannot be persisted. Use `SharedCell<T>` for shared mutable state. Its counted
owners and payload share one allocation, and final retirement rejects live
guards. [Upgrades](../../cdk-rsx-store/docs/upgrades.md#convert-within-each-owner) owns named `OwnedRecord`
and consuming map transforms.

### Resume a bounded blob upload

Keep the editor and published `Blob` in the owner's versioned Hylix record.
An optional draft holds a fresh upload ID, declared length, next offset and
`hylix::Vec<Blob>` of accepted parts. Bound the total length so publication
fits in one update. Authorize the editor before every write and check the
upload ID on writes to an existing draft.

1. In the bounded Wire chunk endpoint, require the exact next offset and a
   nonempty part of length `min(part_limit, remaining)`. Append with
   `Blob::from_slice` and advance the offset in the same write frame.
2. After KEEP, the root reopens the arena and binds the existing owner.
   Read the saved offset and resume with the same upload ID.
3. When all bytes are present, build the final blob with `Blob::from_reader`.
   Use one part-sized scratch buffer and fill it from the corresponding draft
   part with `Blob::read_range`. Publish with `hylix::replace`, which retires
   the previous blob, and retire the draft and its parts with
   `hylix::retire(draft.take())` in the same write frame. Cancel retires only
   the draft.

[Provider format and reopen](../../../../tests/canisters/hylix-probe/src/root/mod.rs) ·
[Installed archive trial](../../../../research/experiments/2026-11-28-ai-agent-app-trials/round-2/xx6-archive.md)

## Minima

[Minima](../../cdk-rsx-collections-minima/docs/guide.md) keeps scalar control and move-only descriptors in rooted
Nyxus Data, with fixed-width payloads in private stable blocks. Its explicit
provider/workspace API is separate from Hylix's Codec/context API.

Its mutable and frozen exact relationship collections use that same boundary.
See [graph choices](#graphs) below, and [graphs](../../cdk-rsx-graph/docs/guide.md) for their shared
traits and persisted traversal cursors.

Choose collections by their exact, approximate, mutable or frozen contract,
then compare equivalent logical work with [matched measurements](../../../../docs/benchmarks.md).
Include build, mutation, scratch, retirement and whole-block costs as applicable.
The [crate API](../../cdk-rsx-collections-minima/README.md) owns the current
complete collection list, signatures, algorithm variants and caller contracts.

Collections reserve whole exclusive 64 KiB blocks and use build-known fixed
layouts. Frozen structures require rebuilding for changed content. Approximate
filter positives need exact confirmation; summaries estimate rather than
enumerate their original keys. Workspace and provider loans are synchronous. Rooted
ownership, Drop and admission belong to [Minima](../../cdk-rsx-collections-minima/docs/guide.md). Use
[profiling](../../../../docs/profiling.md) to attribute complete endpoint costs to an exact build.

## Graphs

These exact directed graphs store labelled, weighted relationships between
logical record IDs. All fit private root-owned memory. Nyxus keeps native
adjacency in retained heap; Minima keeps payloads in stable blocks. Their APIs
are separate; [the graph guide](../../cdk-rsx-graph/docs/guide.md) owns signatures, ownership and limits.

| Collection | Good at; main tradeoff |
| --- | --- |
| `NyxusGraph` (`cdk-rsx-graph-nyxus`) | Hot retained graphs, synchronous neighbor processing, traversal and batched mutations. Degree-adaptive edge buffers bound local payload shifts; rank metadata, directory growth and allocation remain work. |
| Minima `PagedGraph` | Mutable stable adjacency with inline small neighborhoods, shared slabs and trees for hubs. Layout transitions and reverse maintenance add work. |
| Minima `DeltaGraph` | Local changes use bounded base/change segments. Consolidation and segment metadata contribute costs beyond edge payloads. |
| Minima `PackedGraph` | Global B+tree organization and sorted bulk construction. It stores a source ID with each edge. |
| Minima `FrozenGraph` | Compact immutable CSR/CSC snapshots and sequential adjacency processing. Changed edges require a replacement build. |

### Selection and measurement

Minima has persisted bounded BFS and ID-emitting intersection cursors; mutation
invalidates them. Nyxus lends sorted neighbor IDs for application-owned
algorithms; it has no persisted traversal cursor. Read the [graph API](../../cdk-rsx-graph/docs/guide.md) before
choosing a query or result shape.

Compare layouts using the same graph, reverse-index policy, requests and returned
results. Include population/build cost, mutation patterns, hub degree, sparse
vertices, output bounds and retirement. Minima workspace and native traversal
scratch belong to the complete operation cost. Whole-block allocation and
retained directory capacity can dominate small graphs. The
[measurement guide](../../../../docs/benchmarks.md) defines how to preserve artifact identities,
page charges and per-operation limits without implying a universal engine ratio.

## Independent structures

An independent native collection can use `cdk-rsx-engine-nyxus`'s explicit
allocator and implement its data contract. Supply complete physical and
interpretation recipes, including private allocations, initialization and drop
behavior. These are statically compiled release inputs; Store does not depend on
concrete collections or discover plugins at runtime.

The current library exports no native HashMap, radix tree or spatial tree.
Consult [status](../../../../docs/status.md) before choosing an experimental Hylix pattern and
[testing](../../../../docs/sdk-testing.md) when changing a collection contract.
