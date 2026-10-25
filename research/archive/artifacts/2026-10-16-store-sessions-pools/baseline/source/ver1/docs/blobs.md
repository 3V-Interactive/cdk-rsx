# Immutable chunked blobs

`Blob` stores exact bytes independently of mutable control records. Its handle is
32 encoded bytes and implements `Codec` and `FixedCodec`, so a map or persistent
record can refer to the blob without embedding or rewriting the payload.

```rust
use cdk_rsx_store::{Store, Persistent, MemoryContract, VecMemory};
use cdk_rsx_store::collections::blob::Blob;
use cdk_rsx_store::module::Module;

mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Request {
        pub(super) bytes: Blob,
    }
}
use v1::Request;

let mut memory = Store::format(VecMemory::new())?;
let request = Module::create(&mut memory, |commit| {
    Ok(Request { bytes: Blob::new(commit, b"exact request bytes")? })
})?;
let mut prefix = [0; 5];
request.read(&memory, |read, root| root.bytes.read_range(read, 0, &mut prefix))?;
assert_eq!(&prefix, b"exact");
# Ok::<(), cdk_rsx_store::Error>(())
```

The boundary derives its revision from `v1`, following the application
[`memory/vN.rs` convention](memory-conventions.md).

For a large payload, create a `BlobBuilder`, store its handle in module memory,
and append at most one configured chunk per call. The builder survives reopen;
it contains only a durable resource identity. An append can fill a partial
existing chunk and allocate the next. Its byte work is bounded by the configured
chunk size (1 through 65,536 bytes), plus a bounded number of radix paths, each at most eleven
nodes. `finish` changes descriptor metadata only. Every existing builder alias
then refuses writes. `Blob::new` is the convenience API for already bounded
buffers: its total work scales with the complete supplied buffer.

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

A range read seeks directly to the containing chunk rather than traversing prior
chunks. Reading a range spanning `c` chunks currently costs `O(c log_64 n)` index
work and copies only the requested payload bytes. `BlobCursor` retains a position
and offers bounded sequential reads, but does not yet cache leaf paths. This is
an intentional visible optimization opportunity, not an O(1) cursor claim.
Neither API decodes or allocates the entire blob.

An offset equal to length returns zero bytes; an offset beyond length fails.
Output bytes beyond the returned length are untouched. A read of an unfinished
blob fails. Kind, schema, owner, resource serial and sealed state are validated
before reading data; block identities include allocator incarnations.

`Blob` is immutable, not immortal. `retire` makes its storage eligible for kernel
reclamation, subject to retained references. Removing a plain copied handle is
not itself retirement. Application ownership decides when a payload is no longer
needed. `reclaim_step` frees bounded allocations from the kernel's resource
membership list without parsing payloads or walking the blob index.

Every mutation runs inside `Store::write`; persistent failures trap immediately.
The IC supplies execution rollback. Tests cover interrupted root growth, sealing rollback, codec
handles across reopen, index-level boundaries, partial range reads, ownership and
bounded retirement. This module changes no IC async machinery.
