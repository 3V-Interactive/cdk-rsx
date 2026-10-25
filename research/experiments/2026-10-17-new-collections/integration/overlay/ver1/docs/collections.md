# Collections in application code

Persistent handles live in `memory/vN.rs`. The owning service accesses them
through generated fields such as `self.memory.entries()?`. Parents attach opaque
module handles and call public service methods; richer collection operations do
not expose a child's record or require forwarding through the root.

```rust,ignore
impl<A: MutAccess> InventoryView<'_, A> {
    pub fn set_featured(&self, id: u64, featured: bool) -> Result<()> {
        self.memory.listings()?.edit(&id, |listing| {
            listing.featured = featured;
            Ok(())
        })?.ok_or(Error::NotFound)
    }
}
```

This is the pattern used by [Shop Inventory](../canisters/shop/src/inventory/mod.rs).
An edit has one explicit publication boundary. The supplied value is owned;
the API does not hand out persistent `&mut` references or save changes in `Drop`.

## Choose a stream or a page

Collection streams implement `Iterator<Item = Result<T>>`. They return owned
decoded items, so standard Rust adapters work while storage failures remain
visible:

```rust,ignore
let entries = self.memory.entries()?;
let first_ten = entries.iter()?.take(10).collect::<Result<Vec<_>>>()?;
let total = entries.values()?.try_fold(0u64, |sum, item| -> Result<u64> {
    Ok(sum + item?)
})?;
let mut keys = entries.keys()?;
while let Some(key) = keys.try_next()? {
    // Work with one key; no value payload is requested.
}
```

Use `range(lower, upper)` for a lazy Map range, and `read_page(..., limit)` for an
allocated result page. Use `iter_rev` or `range_rev` for descending order;
reversing does not require buffering the full map. Sequence and log streams use
`iter`/`iter_from`, with bounded `read_page` where batched reads are useful.
[Workflow](../canisters/workflow/src/workflows/mod.rs) shows an ordinary fallible
history iterator converted into a bounded response.

After exhaustion or its first error, an iterator is finished. `try_next` exposes
`Result<Option<T>>`; standard `next` exposes `Option<Result<T>>`. Avoid dropping
errors with `filter_map(Result::ok)`. A reported remaining count is not a guarantee
that every future read succeeds, so fallible sequence iterators are not
`ExactSizeIterator`.

Each step releases its short Store borrow. Iterators carry the same authority as
their view, cannot leave the root scope and cannot cross `await`. A mutation of
the iterated collection invalidates continued update traversal. Query traversal
can reuse admission under the immutable proof for that exact scope. For work
across messages, save an owned logical key or position and start another stream;
this does not preserve a snapshot.

## Available operations

The links below describe the application API; Rustdoc gives exact signatures.

| Structure | Application operations | Source |
| --- | --- | --- |
| [Map / Set](map.md) | Lookup, ordered endpoints, forward/reverse ranges and pages, key/value streams, conditional mutation, bounded clear/retain, construction/copy; Set algebra | [Map](../crates/cdk-rsx-collections/src/binding/map.rs), [Set](../crates/cdk-rsx-collections/src/binding/set.rs) |
| [HashMap / HashSet](hash-and-prefix.md) | Exact hash lookup, mutation, unordered streams and bounded clearing | [Hash map](../crates/cdk-rsx-collections/src/binding/hash.rs), [Hash set](../crates/cdk-rsx-collections/src/binding/hash_set.rs) |
| [RadixMap](hash-and-prefix.md) | Byte-ordered lookup, ranges, prefix and longest-prefix search, streams and bounded clearing | [Radix view](../crates/cdk-rsx-collections/src/binding/radix.rs) |
| [BloomFilter](hash-and-prefix.md) | Approximate membership, insertion batches, configuration and logical clear | [Bloom view](../crates/cdk-rsx-collections/src/binding/bloom.rs) |
| [Cell](cell.md) | Get, set, replace returning old value, callback edit | [Cell view](../crates/cdk-rsx-collections/src/binding/cell.rs) |
| [Deque / Queue](sequences.md) | Both endpoints, indexed get, pages/streams, bounded prefix truncation | [Sequence views](../crates/cdk-rsx-collections/src/binding/sequence.rs) |
| [HistoryRing](sequences.md) | Capacity, absolute sequence lookup, append/evict, pages/streams | [Sequence views](../crates/cdk-rsx-collections/src/binding/sequence.rs) |
| [AppendLog](log.md) | Append, absolute position lookup, pages/streams, bounded prefix pruning | [Log view](../crates/cdk-rsx-collections/src/binding/log.rs) |
| [NodeStore](nodes.md) | Typed IDs, membership, lookup/edit/remove, pages and streams | [Node view](../crates/cdk-rsx-collections/src/binding/nodes.rs) |
| [Blob / BlobBuilder](blobs.md) | Size/stats, bounded byte reads/seek, incremental append and sealing | [Blob views](../crates/cdk-rsx-collections/src/binding/blob.rs) |
| [RTree](spatial.md) | Insert, ordinary/budgeted removal, bounded intersection pages | [Spatial view](../crates/cdk-rsx-collections/src/binding/spatial.rs) |

This table groups capabilities; it is not a claim that all structures have the
same algorithm, lifetime or pagination model. `NodeId` is a logical non-retaining
link; a module handle retains another resource. Blob reads copy into a supplied
byte buffer rather than returning a per-byte fallible iterator. RTree queries
bound both result count and node visits because an empty result may require
substantial traversal.

The [reviewed API inventory](../../bench/api-coverage.json) lists each public
scoped method and iterator operation with its benchmark classification. The
[coverage checker](../../bench/tools/check-api-coverage.py) compares that list
against declarations in `binding/*.rs`, then requires measured case coverage at
every selected size and placement. New public methods cannot silently inherit a
passing coverage result.

## Bound work and preserve ownership

`Map::get` searches an index. Predicate `find`, `any`, `all` and folds scan items;
their worst case is the complete collection. `take(limit)` bounds returned steps,
while a dedicated page may amortize its reads differently. Full constructors,
`extend`, transformations and set algebra process the complete supplied input.
Supply finite inputs and application budgets appropriate to stored value sizes.

Map/Set `clear(limit)` and `retain(lower, limit, predicate)` make work explicit.
Clear preserves collection identity, removes at most the requested count and
uses ordinary reference accounting. Retain counts inspected entries, including
ones kept, and returns its last inspected key and continuation status. Saving
that key and resuming after it is a new traversal of current state.
Map/Set clear batches a leftmost-leaf prefix before publishing and rebalancing,
while still releasing every removed reference occurrence and preserving the
suffix. It does not provide a constant-time reset. A whole-content reset remains
a [separate proposal](../../research/2026-10-16-bulk-clear-investigation.md).

Mutation callbacks (`edit`, `upsert`, `retain`, `filter_map`) run while holding
the write capability. They must not call bound memory or services; compute from
the supplied values and immutable configuration. A read-helper callback runs
between short reads and may call another service, but must respect invalidation
of the source traversal. Validate business rejection before persistent writes;
the IC owns rollback and Store adds no local journal.

Map/Set `try_extend` accept fallible scoped iterator items. Inputs advance outside
the destination's short writer borrow; an input error traps so earlier writes do
not survive alone. Bounded `copy_into`/transformation methods write into an
already attached, distinct target and return progress keyed by the last scanned
source key. They preserve target placement and can span root scopes with an
explicit application policy for source changes.

Copying a handle aliases the same collection. An explicit `copied()` or transform
allocates an independent structure while nested handles still share their child
identities. Attach new handles in persistent memory before the root scope ends.
Removed children can move to another attachment within that same scope; local
copies or iterator items do not pin them afterward. Physical reclamation can be
completed in bounded later work.

## Measure the API

From the repository root:

```sh
bash bench/run.sh
```

The default uses eight independent PocketIC workers. Set `BENCH_JOBS` to another
positive count, such as `BENCH_JOBS=64 bash bench/run.sh`; concurrency is bounded
by the selected collection/placement/size cohorts. Every worker uses isolated
state and the same compiled artifacts.

The API suite runs actual scoped operations in wasm64 canisters on PocketIC,
covering retained/stable placement and several populated sizes. Its output
includes result checks, instruction intervals, before/after memory snapshots,
API coverage, source/artifact provenance and a dated Markdown report. See the
[benchmark guide](../../bench/README.md) for the current case inventory, controls
and output paths, and [measurement units](benchmarks.md) before interpreting
memory figures. Native kernel microbenchmarks answer different questions.

The denominator is scoped persistent collection operations, selected constructors
and representative Rust adapters. Zero-storage capability projection, installation
constructors not timed separately, codec/upgrade/identity helpers and deliberate
failure paths have explicit exclusions in the inventory. Constructor setup memory
is still visible, and failures are exercised by correctness qualification; neither
is mislabeled as an isolated successful-operation timing.
