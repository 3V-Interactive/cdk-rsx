# Stable-memory slots are virtual memory IDs

Historical comparison checked against `ic-stable-structures` 0.7.2 on 2026-10-15.
Current repository backend behavior is described in [backends.md](../docs/backends.md).

Its memory manager exposes 255 independent virtual memories with IDs 0 through
254. The byte value 255 marks unassigned buckets. This is a library layout
choice, not an IC-defined set of stable-memory regions.

The manager allocates physical buckets as a virtual memory grows. Default buckets
contain 128 Wasm pages, or 8 MiB. A virtual memory maps a consecutive logical
address space onto its list of buckets; different IDs' buckets can be interleaved
in the underlying memory. Creating an ID does not reserve one equal fraction of
the canister's capacity. Allocated buckets are not returned to other IDs when a
data structure becomes empty.

The default layout has a maximum of 32,768 buckets: 256 GiB of bucket capacity
with the default 8-MiB bucket size, plus manager metadata. That library ceiling
is separate from the platform's stable-memory allowance. The constructor permits a
different bucket size; any future integration must choose and test the size
deliberately rather than assume the default reaches the platform ceiling.

Sources: [MemoryManager documentation](https://docs.rs/ic-stable-structures/0.7.2/ic_stable_structures/memory_manager/struct.MemoryManager.html),
[versioned implementation](https://github.com/dfinity/stable-structures/blob/v0.7.2/src/memory_manager.rs).

Our [current stable adapter](../crates/cdk-rsx-platform/src/wasm.rs) does not use this manager or its slots. It owns the
whole stable-memory namespace directly. An adapter could place a complete kernel
inside one virtual memory, with all module roots and nested collections sharing
the kernel allocator. That optional adapter remains unimplemented; the manager's
255-ID and default bucket-capacity limits are not imposed by our direct adapter.
