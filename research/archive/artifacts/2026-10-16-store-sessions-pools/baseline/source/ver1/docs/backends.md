# One kernel, two storage arenas

The IC host opens one `Store<HybridMemory<RetainedMemory, StableMemory>>`.
It has one namespace, descriptor directory, root catalog and retention graph. Resources choose retained or stable storage inside that
kernel; handles can cross the storage boundary in either direction.

```text
one attached actor root (retained)
├── inventory: ModuleRef<Inventory> (retained)
│   └── Map<ListingId, Listing> (retained)
└── settings: ModuleRef<Settings> (stable)
    └── settings record (stable)
```

`Storage::Retained` is the ordinary default. Choose a child module's placement
when constructing it:

```rust,ignore
let settings = ModuleRef::new_in(tx, Storage::Stable, |tx| Settings::new(tx))?;
```

The child record and allocations made by its constructor inherit that choice.
Later `settings.update(tx, |tx, memory| ...)` restores the child's saved choice
for newly created descendants and then restores the caller's previous choice.
A nested constructor may deliberately choose the other arena. `Module::create_in`
selects the outer root's placement. Collection plugins use
`StoreWrite::with_storage` when they need explicit resource placement.

Placement is persisted per resource. Opening never reruns constructors or
recomputes placement from field names, source paths or declaration order.
Changing a constructor default affects new instances; it does not move existing
objects. An inline record lives in its containing allocation and cannot have an
independent physical placement. Use `ModuleRef<ChildMemory>` when the child
record itself should live separately. Its handle can be stored in root fields,
map values or other typed records, without catalog registration or a numeric slot.

Child operations use the shared execution frame and owner. They do not open
another write scope. An IC trap undoes mutations in both arenas;
retention edges and bounded reclamation also span them. Cross-owner references
remain rejected. Two independently formatted stores still have different
namespaces and cannot exchange raw resource handles.

## Metadata, reads and locality

The retained arena holds shared metadata: the namespace, descriptor directory,
resource descriptors, counters and arena free-list heads. Descriptors record each
resource's placement; its allocations, retention-trie blocks and local allocator
groups use the selected arena. Root records and catalog resources follow their
selected placement too. Each arena has its own buddy free space. A stable resource does not force
a retained resource's index or payload reads through stable memory.

After the kernel is open, a retained-only operation needs no stable access. The
current host reopens on each entrypoint, including validation of the secondary
anchor, so a complete retained-only canister call still has that fixed opening
cost. There is no persistent cross-call host cache yet. Read-call counts and
requested bytes are distinct from physical IC page faults or complete message
charges; see [hybrid research](../research/hybrid-memory.md).

Allocation groups remain independent locality controls inside a resource's
selected arena. Map can keep key/index blocks separate from value slabs;
other plugins can choose their own layout. This version does not split a single
resource's blocks across arenas. Separate handles provide that composition when
needed—for example, a retained map whose values point to stable blobs.

## Upgrade boundary

**The whole hybrid kernel requires keep-memory upgrades.** Stable payloads
still depend on retained descriptors, roots, reference metadata and possibly
retained objects. They are not a standalone image that can be reopened after
main memory is discarded. The host validates both backings during reopen and
never replaces an incompatible image with a freshly formatted kernel.

The retained wasm64 profile caps total main memory at 6 GiB. Its first 16 MiB
hold stack/statics and transient runtime memory; the rest is available to the
retained arena, including metadata overhead. Stable payloads use stable64
addresses and the platform's separate stable capacity. Addressability does not
establish that an arbitrarily large graph is qualified or affordable.

Explicit schema upgrades may preserve handles across arenas. The typed
`upgrade_module` helper preserves a child's placement while replacing its
versioned record; `rebuild_map` preserves the source map's placement. Automatic
live relocation between arenas is not implemented.

## Stable-memory slots and native tests

The supplied stable backing exclusively owns the whole IC stable-memory address
space. It does not consume one of a library memory manager's numbered slots;
those are a library convention. A compatible adapter could supply one virtual
memory for the stable arena, but none is included here. A slot-based adapter
would need exclusive authority, identity validation, bounds and the `Memory`
failed-write contract.

Slots are not equal partitions of the platform's capacity. See the
[slot implementation findings](../research/stable-memory-slots.md) for the
255-ID convention. The kernel uses automatically allocated, directly addressed descriptor pages,
independently of that convention; backing capacity and checked counters bound resource count.

Native tests use `HybridMemory<VecMemory, VecMemory>` to inspect each arena
separately. Single-arena `VecMemory` remains useful for collection tests; it is a
backing configuration of the current kernel, not a compatibility implementation
for a superseded prototype format.
