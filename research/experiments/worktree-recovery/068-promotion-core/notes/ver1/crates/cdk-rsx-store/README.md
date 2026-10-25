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

Store depends on Memory and Platform, not Collections. Its directory and child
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

The selected minimal-runtime module engine at `e2e6dd70` replaces the prior
object/codec/reference-graph engine and its derives. No earlier APIs or format
adapters remain. This promotion preserves the selected ownership algorithms;
production integration and actual Wasm lifecycle qualification are separate gates.
