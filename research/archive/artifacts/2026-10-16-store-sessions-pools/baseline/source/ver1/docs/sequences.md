# Indexed queues and bounded history

Rooted resources use automatic lifetime accounting: deleting the final saved
handle queues reclamation at commit. Shared aliases survive; Rust-local handle
copies are not pins. The explicit lifetime APIs below also serve raw unrooted
kernel owners.


`collections::sequence::Deque<T>` is a typed persistent handle. `Queue<T>` is a
FIFO alias for the same representation: use `push_back` and `pop_front`. A copy
of a handle refers to the same queue; it does not copy its contents.

```rust
use cdk_rsx_store::{Store, Persistent, MemoryContract, VecMemory};
use cdk_rsx_store::collections::sequence::{Deque, HistoryRing};
use cdk_rsx_store::module::Module;

mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Worker {
        pub(super) ready: Deque<u64>,
        pub(super) history: HistoryRing<u64>,
    }
}
use v1::Worker;

let mut memory = Store::format(VecMemory::new())?;
let worker = Module::create(&mut memory, |commit| {
    Ok(Worker {
        ready: Deque::new(commit)?,
        history: HistoryRing::new(commit, 128)?,
    })
})?;
worker.update(&mut memory, |commit, root| {
    root.ready.push_back(commit, 42)?;
    if let Some(work) = root.ready.pop_front(commit)? {
        assert_eq!(root.history.push(commit, work)?, 0);
    }
    Ok(())
})?;
# Ok::<(), cdk_rsx_store::Error>(())
```

The boundary derives its revision from `v1`, following the application
[`memory/vN.rs` convention](memory-conventions.md).

The code is ordinary synchronous Rust. Store supplies the write scope; persistent
mutation failures trap and the IC supplies rollback. Native recovery tests use
their own host snapshot. A mutation failure cannot become a caught result that
publishes partially applied state.
There is no persistence work hidden in `Drop`, and no async integration.

## Representation and cost

Each resource owns a 96-byte endpoint/index header and a doubly linked chain of chunks.
A chunk holds 32 entries. When `T::MAX_SIZE <= 64`, each entry is inline: an
8-byte encoded-length prefix plus `T::MAX_SIZE` bytes. Thus the common `u64`
queue stores 32 values in one 544-byte chunk, before allocator overhead.
It does not allocate one block per scalar.

Larger codecs store a 16-byte allocation identity per slot. Each value has its
own bounded encoded block with an 8-byte length prefix. Every admitted encoded
value is at most 16 KiB; use a `Blob` handle for larger immutable bytes. The
codec bound and schema are persistent contracts, not hints that may silently
change between binaries.

Push/pop at either end process one value. Within an existing endpoint chunk,
structural work is O(1); crossing a chunk boundary also updates an O(log32 chunks)
directory path with a fixed maximum height. Encoding, decoding and reference
bookkeeping contribute to cost. A full/empty endpoint chunk is allocated/freed
through the common pool, allowing other collections to reuse it. There is no
reserved per-queue memory region or private cache.

A lazy radix-32 directory maps logical chunk positions to physical chunks.
Single-chunk collections need no directory. Endpoint reads go directly to the
head/tail; a middle `get(index)` follows O(log32 chunks) directory levels rather
than walking intervening chunks. Empty index paths are freed and single-child
roots collapse as chunks leave the retained window.

For sequential scanning, use `cursor(read)` or `cursor_at(read, index)`. Seeking
uses the directory once; subsequent steps follow chunk links. The cursor checks
resource revision, so mutation causes `StaleCursor` rather than a mixed snapshot.
A durable application scan should persist a logical position and establish its
own concurrent-mutation policy; the transient cursor is not a multi-message
snapshot.

`truncate_front(commit, budget)` removes at most `budget` values. It releases
retained references for those values and returns the number removed. The caller
chooses the byte/count work bound appropriate to the value codec.

## History sequences

`HistoryRing<T>` uses the same chunk engine with a fixed retained-count capacity.
Its capacity must be positive. `push` returns the item's absolute sequence,
starting at zero; when full, it evicts the oldest item. `get(sequence)` returns
`None` for an evicted or not-yet-created item. `oldest_sequence` and
`next_sequence` survive reopen and do not reset on eviction. Counter exhaustion
fails before eviction; sequences never wrap or alias old events.

The ring shares this indexed chunk engine rather than preallocating a circular
array. `cursor_from(read, sequence)` seeks by absolute sequence and clamps a
pruned starting point to the oldest retained event, then scans linked chunks.
Counter identities remain independent of physical chunk reuse. Endpoint changes
can update a bounded-height directory when crossing a chunk boundary; indexed
middle reads no longer scale linearly with the retained history.

The same engine also supplies [AppendLog](log.md), whose prefix is explicitly
pruned rather than automatically evicted at a fixed capacity.

## Handles, ownership and retirement

Both structures implement `Codec` and `FixedCodec` and visit their resource identity, so queues
can be stored in generated records, maps and other queues. Inserting a value
retains every durable handle it contains; removal releases those occurrences.
Storing the same child twice retains it twice. Copying a handle into an ordinary
Rust variable has no persistent reference-count effect.

Rooted children retire at commit when their final pin disappears and has not
been restored in that command. Raw unrooted owners choose explicit retirement
or cascading disposal. `retire` rejects retirement while another resource
retains this resource. Once retired, kernel `reclaim_step` releases outgoing
reference edges and frees owned allocations in bounded batches. It can reclaim
a whole queue without decoding its stored application values.

Owner, resource serial, kind and codec schema are checked on access. Reusing a
resource descriptor cannot make an old queue handle point to a new collection.
