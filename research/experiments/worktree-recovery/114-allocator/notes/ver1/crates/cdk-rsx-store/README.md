# Opaque retained modules

`cdk-rsx-store` owns the typed module tree, owner-private memory keys, scoped
read/write views, child attachment accounting, explicit conversion and root
lifecycle. `Store` is its transient capability; `Actor<M>` binds the active root.
Services hold nonowning ModuleRef identities and project one existing access
frame through `binding::Memory`/MemoryView.

A frozen memory version declares separate `Data: RetainedData` and
`Children: ModuleChildren`. Writable references expose only Data. ChildSlot and
ChildMap keep attachments private, require a write Scope to mutate, and cannot
be moved into ordinary retained data. Detached children may be created, moved
and attached inside one frame. Unattached candidates retire when that frame ends;
ordinary service references never pin a module. Module keys stay private to the
owner's memory folder.

Store depends on Memory, Stable and Platform, not Collections. Its directory and child
maps use std containers with explicit Retained directly. Public container
algorithms and their semantic recipes remain with Collections. Native module
cells retain their actual private RefCell/children carriers, exposed solely as
PhysicalModule/PhysicalDirectory roots for compiler-derived certificates.

Wasm initialize/reopen retains the selected admitted directory-pointer cache,
slot namespaces/generations, binding epochs and scoped loans. Reopening requires
the complete closed ABI/source catalog before typed-pointer interpretation.
`MODULE_POLICY: [u8;32]` is a build-host hash of the exact backend/access/children
rules; include it with Memory/Collections policies and admitted module roots.
Native failure poisoning remains test-host behavior; IC rollback owns atomicity.
No journal or second transaction system is introduced.

`stable::Record<D>` selects fixed stable records inside this same module tree.
The native module Data is only the record's allocation identity; `D: StableValue`
contains scalars and fixed-size stable collection handles. Implement the ordinary
ModuleMemory contract with `Data = stable::Record<D>`, then implement
`stable::ModuleMemory<StableData = D>`. The owner uses `stable::binding::Memory`
and `stable::create`. Read guards decode snapshots; write guards publish the fixed
record before releasing the native module borrow. No reference into stable memory
is constructed, and collection entries remain separate stable allocations.

Attach one exclusively owned stable arena with `Store::with_stable` before
installation/opening. Existing Actor read/write frames activate read-only or
mutable byte access once per scope. Recreate and explicitly open the arena after
transient teardown; never format on an unknown saved contract. The directory,
native cell descriptors and child-attachment metadata remain retained in this
initial mixed-storage bridge. Domain scalar and collection data may be stable,
but this does not support an upgrade that discards the retained heap.

Stable ownership transfers are explicit. A newly constructed carrier supplies
one owner; insertion or Record construction consumes that owner. Snapshot Drop
does not retire resources, and unchanged writeback does no retain/release scan.
Move or explicitly retire displaced fields and removed entries; explicitly share
before persisting an additional shared edge. True module retirement delegates to
the complete compiled `StableValue::retire` recipe. Owner-local conversion uses
`Record::into_value` to free the old record while moving its nested handles into
the successor. Store does not know concrete collection types.

The selected minimal-runtime module engine at `e2e6dd70` replaces the prior
object/codec/reference-graph engine and its derives. No earlier APIs or format
adapters remain. This promotion preserves the selected ownership algorithms;
production integration and actual Wasm lifecycle qualification are separate gates.
