# Borrowed service memory views

The helper uses only public module access primitives from integration base
`a8a93cca`. It opens no scope and owns no retained value: one bound Memory holds a
nonowning ModuleRef plus its owner's private key; a MemoryView holds two borrowed
references. Projection passes the same actor frame to another existing service.
Only update views expose write and the capability for accounted child operations.

Three focused native integration tests pass: two-module updates in one frame;
move followed by retirement despite a surviving service binding; and native
borrow conflicts through copied views. Three direct compiler checks reject a
query write, an escaping view and persistence of the service binding. The positive
compiler control succeeds. These are access/lifetime checks, not native-layout,
IC upgrade or workload qualification.

The tests include binding.rs as a path module so this isolated slice needs no
concurrent edit to the core library. Integration must export `pub mod binding;`
from srrt-store. Its three documentation rejection examples then join the normal
Rustdoc suite; the direct checks here use the same public primitives through the
path harness and assert the expected compiler diagnostic, not just failure.

[Source pins](source-pins.json) describe the exact helper/core/allocator inputs.
The compact archive checks.json.gz contains Cargo's final artifact/test output,
compiler commands and source/diagnostics for the deliberate rejection fixtures.
The pinned environment enables Cargo content freshness. No build target is held.
