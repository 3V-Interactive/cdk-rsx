# Immutable chunked blobs

`Blob` stores exact bytes independently of mutable control records. Its handle is
32 encoded bytes and implements `Codec` and `FixedCodec`, so a map or persistent
record can refer to the blob without embedding or rewriting the payload.

Scoped services read into caller-owned buffers:

```rust,ignore
let bytes = self.memory.bytes()?;
let mut prefix = [0u8; 32];
let read = bytes.read_range(0, &mut prefix)?;
let mut cursor = bytes.cursor();
cursor.seek(128)?;
let next = cursor.read(&mut prefix)?;
```

The view exposes `len`, `is_empty`, `stats`, `read_range` and `cursor`. A cursor
supplies `position`, `seek` and `read`; constructing it performs no storage read.
Blob's immutable byte stream uses supplied buffers instead of allocating a
per-byte iterator. Keep an owned byte position across `await`, then acquire a new
root scope and cursor. Ordinary bindings follow the
[application convention](../../convention.md).

For a large payload, create a `BlobBuilder`, store its handle in module memory,
and append at most one configured chunk per call through its `append` view method. The builder survives reopen;
it contains only a durable resource identity. An append can fill a partial
existing chunk and allocate the next. Its byte work is bounded by the configured
chunk size (1 through 65,536 bytes), plus a bounded number of radix paths, each at most eleven
nodes. `finish` changes descriptor metadata only and returns the immutable `Blob` handle.
Persist that handle in the module; builder and final blob share the construction
identity. The builder view also exposes `stats`. Every existing builder alias
then refuses writes. `Blob::new` is the convenience API for already bounded
buffers: its total work scales with the complete supplied buffer.

Public [Wire endpoints](wire.md) check their encoded request byte limit before
copying input and enforce conservative decode allocation accounting. Responses
enforce output bytes and allocation requests, plus visited-node and depth limits.
Defaults are 2 MiB of bytes, 64 MiB of conservative decode allocation accounting,
9,437,184 nodes and depth 64. Applications declare larger
or smaller `request_limits` / `response_limits` where needed; the IC's own
context-dependent message limits still apply. Use `serde_bytes` for bulk byte
fields to avoid visiting every byte as a separate element. The defaults also
admit ordinary `Vec<u8>` payloads near the encoded byte ceiling.

Public requests encode the argument tuple and public responses encode the declared
result directly. Raw internal methods may use the shared framed Wire protocol.
There is no public Candid fallback. These transport limits are independent of
Blob's Store representation and chunk size.

The transport allowance is independent of BlobBuilder's chunk limit. A 256 KiB
upload can use begin, four appends of at most `MAX_CHUNK_SIZE` (64 KiB), then
finish. A higher-level method can also accept a larger ordinary message and
split it into chunks internally. Bound read results and application work before
constructing large reply buffers.

The [compiled upload recipe](../tests/recipes/upload/mod.rs) keeps the old Blob
readable until finish publishes the new content. Its
[memory contract](../tests/recipes/upload/memory/v1.rs) stores one optional
`Pending { builder, expected }`; received bytes come from `builder.stats()`, with
no duplicate progress counter. `begin` checks admission before creating the
builder; `append` checks chunk and expected length before writing; `finish` checks
completion, seals the builder, replaces content and clears pending in one root
scope. `cancel` clears pending, leaving ordinary bounded reclamation to free its
bytes. Construction through the module's `memory.create` inherits its saved
placement; this recipe's module and content are stable.

[Native cases](../tests/recipes/upload/tests.rs) exercise bounded append,
incomplete finish, old-content visibility, cancellation and resume after reopen.
The recipe shows content publication only. Application endpoints supply caller
authorization and their retry/session policy; `append` itself is not a network
idempotency protocol. Keep only owned IDs/offsets across `await` and acquire a
fresh root scope for each message. A pending builder is a saved attachment and
must be preserved by any upgrade before the upload can resume.

`Blob::new` chooses the smaller of the payload length and 16,000 bytes as its
chunk size. Empty payloads choose a size of one but allocate no payload blocks.
This avoids reserving a large chunk for a small known payload. The 16,000-byte
default leaves space for allocator metadata in a 16 KiB allocation class;
requesting exactly 16 KiB of payload crosses into the next class with the current
allocator. `Blob::from_bytes(store, bytes, chunk_size)` keeps explicit profile
control. Chunk size is a per-resource profile; benchmarks include allocator
slack and may justify a different default. Allocation regression tests cover
small payloads and a 1 MiB payload against the explicit 16 KiB profile.

The index has 64 children per node. An index node is 1,040 bytes, separate from
the payload allocation. Each payload chunk is a fixed configured size; the final
chunk can have unused capacity. The empty blob allocates no index or payload
blocks. All blocks share the kernel allocator; a blob has one resource descriptor
and does not consume a separate stable-memory slot.

A range read seeks directly to the containing chunk. Each index step checks the
node's length, reads its 16-byte header and selected 16-byte child identity.
Reading a range spanning `c` chunks costs `O(c log_64 n)` index work and copies
only the requested payload bytes. `BlobCursor` retains a position and uses the
same range-read path, without caching index paths. Neither API decodes or
allocates the entire blob.

An offset equal to length returns zero bytes; an offset beyond length fails.
Output bytes beyond the returned length are untouched. A read of an unfinished
blob fails. Kind, schema, owner, resource serial and sealed state are validated
before reading data; block identities include allocator incarnations.

Removing the final saved attachment to a rooted blob schedules retirement at
root-scope finalization. Shared saved aliases survive; plain Rust handle copies
do not pin the bytes. Raw unrooted owners use explicit `retire` or `dispose`;
`retire` rejects a resource still retained elsewhere. `reclaim_step` frees bounded
allocations from the kernel's resource membership list without parsing payloads
or walking the blob index.

Every mutation runs inside `Store::write`; persistent failures trap immediately.
The IC supplies execution rollback. Tests cover interrupted root growth, sealing rollback, codec
handles across reopen, index-level boundaries, partial range reads, ownership and
bounded retirement. This module changes no IC async machinery.
