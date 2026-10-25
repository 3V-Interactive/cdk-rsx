# Owner contract authoring review

Proposal only; no production source or current integration API changed. Reviewed
the new `ModuleMemory`/`PhysicalCell`, private `MemoryKey`, `module_children!`,
binding views, and the existing fork's `MemoryContract` derive/root attribute.

The smallest next step is to reuse **`MemoryContract` on the ordinary data
record**, generating `ModuleMemory { Data = Self, Children = ... }`. There is no
need for authors to write an additional empty `Memory` marker alongside `Data`.
The stored allocation stays the actual `PhysicalCell<Self, Children>`.

## Proposed ordinary authoring

```rust
// inventory/memory/v1.rs
use srrt_arena::{Map, RetainedData};
use srrt_store::MemoryContract;

#[repr(C)]
#[derive(RetainedData, MemoryContract)]
pub struct Memory {
    pub(in crate::inventory) stock: Map<u64, u32>,
}
```

`v2.rs` owns the complete successor declaration and derives the same traits.
The selection is ordinary Rust, with no family string or numeric slot:

```rust
// inventory/memory/mod.rs
pub mod v1;
pub mod v2;
pub use v2 as current;
```

An owner with child modules keeps the existing explicit ownership group:

```rust
// root/memory/v2.rs
use crate::inventory::memory::v2 as inventory;
use srrt_store::{ChildSlot, MemoryContract};

srrt_store::module_children! {
    pub struct Children {
        pub(in crate::root) inventory: ChildSlot<inventory::Memory>,
    }
}
#[repr(C)]
#[derive(srrt_arena::RetainedData, MemoryContract)]
#[memory(children = Children)]
pub struct Memory;
```

The default child type is `()`. Keep children physically separate: deriving a
single mutable record containing `ChildSlot` would reopen the `mem::replace`
ownership escape. Neither `ChildSlot` nor `ChildMap` should implement
`RetainedData`. No field-projection framework is needed for this first step.

## What the derive generates

- The checked `ModuleMemory` implementation, exact physical certificate over
  `PhysicalCell<Self, Children>`, and frozen semantic contract.
- A private key and thin owner-only `Memory::create(scope, data)` /
  `Memory::bind(reference)` helpers. Restrict these helpers to `super::super`
  under the required `owner::memory::vN` structure. Parents receive opaque typed
  references and child tickets, never the key or a mutable ownership group.
- Version inference/validation from the `vN` module, as the existing derive
  already does. Generated owner/type identity may use the compiled Rust path;
  authors do not assign identities or promise persistence for `TypeId` numbers.
- Exact child-contract edges, augmenting the existing `module_children!`
  expansion. These edges describe types, including empty dynamic child maps.

Do not hash the whole application. Host-hash the frozen version file and declared
interpretation dependencies, emit only digest bytes, and track every source
input. The pin already exposes `proc_macro::Span::local_file()` plus
`proc_macro::tracked::path`; remapped display paths need not enter the digest.
Custom Ord/Eq/Hash/Drop code and configuration outside the frozen file still
need explicit source/policy inputs. A derive cannot infer their semantic
equivalence. Generic library contracts must include their concrete payload
contract dependencies.

## Declarative root

Reuse the existing root attribute and bindings surface rather than introducing a
second framework. For example, this proposed extension names the actual typed
conversion while keeping its implementation outside the memory declarations:

```rust
#[cdk_rsx::root(
    bindings = Root,
    bind = Root::bind,
    init = Root::new,
    upgrade(from = memory::v1::Memory,
            data = upgrade::data, children = upgrade::children),
    shutdown = Root::shutdown,
)]
pub mod memory;
```

The root expansion must generate the closed current/predecessor catalogs from
the declared child-type closure, deduplicating recursive child types at build
time. Include the real directory, all four allocator layout roots and approved
source/provider policy. No hand-maintained module catalog, raw admission export,
bootstrap pointer, owning TLS or `unsafe Image::reopen` belongs in ordinary app
code. The expansion uses the already-qualified startup order and old-code
teardown inventory. Conversion functions still perform their own typed data
moves and opaque child delegation; the macro does not infer migration semantics.

This is two code-generation changes: the existing contract derive and root
expansion, plus child-descriptor emission in the existing child macro. They add
no per-record graph, schema registry or new runtime checks. Actual source/target
catalog and stale-generation checks remain where the kernel requires them.
Implement this after the current behavior port; first compile a tiny derived
leaf/root/V1-to-V2 fixture before replacing handwritten declarations broadly.
