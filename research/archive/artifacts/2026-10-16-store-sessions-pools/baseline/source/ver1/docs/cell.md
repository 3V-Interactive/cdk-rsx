# A separately mutable record

Rooted resources use automatic lifetime accounting: deleting the final saved
handle queues reclamation at commit. Shared aliases survive; Rust-local handle
copies are not pins. The explicit lifetime APIs below also serve raw unrooted
kernel owners.


`Cell<T>` stores one bounded `Codec` value behind a durable resource identity.
It is useful for module roots and independently updated records. The handle is
`Copy` even when the value is not; `get` returns a detached decoded value.

```rust
use cdk_rsx_store::{Store, Persistent, MemoryContract, VecMemory};
use cdk_rsx_store::collections::cell::Cell;
use cdk_rsx_store::module::Module;

mod v1 {
    use super::*;
    #[derive(Persistent, MemoryContract)]
    pub struct Counter {
        pub(super) value: Cell<u64>,
    }
}
use v1::Counter;

let mut store = Store::format(VecMemory::new())?;
let counter = Module::create(&mut store, |commit| {
    Ok(Counter { value: Cell::new(commit, 0)? })
})?;
counter.update(&mut store, |commit, root| root.value.edit(commit, |value| {
    *value += 1;
    Ok(())
}))?;
assert_eq!(counter.read(&store, |read, root| root.value.get(read))?, 1);
# Ok::<(), cdk_rsx_store::Error>(())
```

The boundary derives its revision from `v1`, following the application
[`memory/vN.rs` convention](memory-conventions.md).

Persistent records derive `Persistent`; the same cell interface works with their
bounded fields. This version stages and encodes the whole bounded value. It does
not claim generated field-level patching. Put large independently updated fields
behind separate collection handles instead of embedding their bytes in a hot
record.

A nonempty value has one allocation; replacements reuse its capacity when they
fit. Larger values replace it transactionally, and an empty encoding releases
it. The descriptor stores the encoded length, kind, schema and mutation revision.
Allocation growth uses bounded power-of-two headroom.

Reference visitors account for every occurrence in the stored value. Two fields
referring to the same target create two pins. Replacing a value adjusts only the
multiplicity delta. For rooted owners, deleting the final persisted reference schedules automatic retirement.
`retire` schedules bounded cleanup of the cell and release of its outgoing pins;
Raw unrooted owners use explicit disposal to cascade through children.

An edit closure mutates a detached local value. Returning `Err` causes no
persistent writes, even if the caller catches that error. A persistent mutation
failure traps immediately; IC execution rollback prevents partial publication.
Native recovery tests provide a host snapshot instead of relying on local undo. No persistent write
occurs in a destructor.
