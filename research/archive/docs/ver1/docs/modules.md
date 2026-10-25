# Opaque module composition

One Actor root owns a tree of ModuleMemory cells. Each frozen version separates
owner Data from opaque Children and keeps its MemoryKey private. Parents attach
ChildSlot/ChildMap handles; they call public child services instead of editing
child records. ModuleRef is nonowning and generation/epoch checked.

Each Memory declaration selects the engine for its complete Data record: Nyxus
by default or Hylix with the explicit `hylix` option. A module can compose several
private memories with different engines and attach them beneath any parent at
any depth in the same root tree.

Transient services bind using binding::Memory<OwnerMemory> and lend MemoryView
through one shared actor read/write scope. Their dependency graph is independent
of persistent attachment paths. A child can be moved with a Detached ticket
inside one write scope; dropping an unattached ticket retires the module.

Only Data can be mutably projected. Children containers account for ownership and
require a write capability to attach/take. Frame loans prevent conversion or
finalization from invalidating live child projections. No guard crosses await.

[Conventions](../../convention.md) contain the folder and API patterns; the
[whitepaper](../design/kernel.md) describes identity, lifetime and conversion.
