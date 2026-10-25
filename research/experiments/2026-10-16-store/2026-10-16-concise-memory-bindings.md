# Concise service memory bindings

The hand-written `bind(handle) { Self { memory: handle.inner } }` constructors
were repetitive. Their `inner` field was justified by Rust module privacy: a
public handle may be attached by a parent without giving the parent access to
the child's record or mutable collections. It was not a copy of Motoko's nullable
memory shell. `Persistent(transparent)` forwards exactly the inner handle codec,
contract and reference traversal; there is no extra allocation or stored frame.

The implemented declaration is:

```rust,ignore
use cdk_rsx_store::binding::Memory;

#[derive(Bindings)]
pub struct Branches {
    memory: Memory<Mem::Memory>,
}
```

The derive generates `Branches::bind(memory)` and a private scoped `memory` field
on `BranchesView`. Methods use `self.memory.collection(...)`, `get`, or `edit`.
The generated constructor accepts the companion `Mem::MemoryHandle` and unwraps
`inner` inside the owner module. The startup service stores the identity in
`binding::Memory<T>`, which has no codec, raw-handle getter or ownership pin.
The view initializer copies identity plus access capability. Neither step reads
storage, decodes a record, acquires a borrow guard or allocates. Each actual
operation retains the existing short Store borrow. The crate-root `Memory` name
continues to denote the low-level byte-memory backend trait.

The typed memory field selects constructor generation. With additional dependencies,
the constructor takes every field in declaration order. `Rc` dependencies keep
their shared identity, and value dependencies remain borrowed. The view still
borrows the startup service. Root has no `Memory<T>` field and retains its
handwritten dependency composition. The six stateful services in Shop, Workflow
and World now use this pattern. Quickstart and map benchmarks already bind their
fixed collection directly and need no opaque-memory unwrapping.

The initial authoring refinement put the state type in a memory attribute. The
user preferred seeing the type in its ordinary Rust field position. The revised
derive follows the existing memory-folder convention: the final state path
component is replaced with `MemoryHandle`, so `Mem::SettingsRoot` pairs with
`Mem::MemoryHandle`. Rust checks the generated constructor's unwrap against the
exact declared state. Use qualified concrete state paths and the written wrapper
name `Memory`; the derive cannot resolve arbitrary aliases hiding those types.

Two read-only reviewers checked the revised design and tests. A final read-only
implementation review found no blocking privacy, lifetime or behavior issues.
Its suggested cross-owner binding rejection test was added. A compiler experiment
also rejected a public constructor whose handle argument used an associated-type
projection through a private state: both the public signature and outside call
failed privacy checks. Generating the concrete public companion handle avoids
that leak without making state public or adding a new authoring attribute.

Do not implement public `Deref` or `Binding` on the opaque handle to expose
`Bound<PrivateState, A>`. That would undermine the service boundary. The generated
memory field is strictly private. Public or crate-visible memory fields,
incompatible value modes, multiple memory fields, unsupported state paths and
mismatched handle/state types fail compilation. A sibling module cannot generate
a binding through another owner's private `inner`, even if the record is public.
This privacy is ordinary Rust encapsulation; raw Store/codec constructors remain
trusted infrastructure rather than a sandbox against hostile same-canister code.

Detachment still means removing the saved handle from its parent or clearing an
optional parent field. The write scope retires candidates with no persistent
references; physical descendant cleanup is bounded. No nullable inner field,
explicit wipe, Drop protocol, GC, journal or new ownership rule was added.

Validation recorded under `ver1/tmp/typed-memory-*.log`:

- Full native workspace: 405 passed, 3 deliberately ignored; Shop V1: 4 passed.
- 62 native build-contract checks, including generated-service privacy,
  query-mutation, scope/future-escape, malformed type declarations, wrong
  companion handles and rejection of storing the transient wrapper persistently.
- Four wasm64 compilation checks for read/write capability, suspend safety and
  synchronous lifecycle restoration.
- Fresh wasm64 artifacts for all four applications passed PocketIC installation,
  Candid calls and upgrades. Shop's nested conversion and cross-module trap
  rollback passed. Async qualification also passed competing ingress, 64 callback
  trap cleanups, the upgrade gate and stopped/drained replacement.

See the fresh application qualification report at `ver1/tests/apps/report.json`
for actual wasm64 installation, calls, rollback and upgrade results.
