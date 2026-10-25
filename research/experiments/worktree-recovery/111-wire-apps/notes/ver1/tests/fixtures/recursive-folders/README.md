# Recursive owned module fixture

This independent Cargo workspace demonstrates ordinary opaque module handles
in a recursive ownership type. It is a qualification fixture, not a completed
knowledge-base application. Executed checks and remaining limits belong in the
[verification record](../../../docs/verification.md).

The [Folder V1 contract](src/folder/memory/v1.rs) contains
`Map<u64, MemoryHandle>`, where its private handle field is `ModuleRef<State>`.
The root attaches one Folder and binds its service. Folder owns navigation,
construction, moves and detachment; the root contains no domain operations.
Folders are stable, documents are retained, and both belong to the same retained
actor root. Document state is private to its own module and is shared through
opaque saved handles.

Compiled type recursion permits finite nested instances within application and
Store limits. Allocated resource ownership must still be acyclic. A move removes
and attaches the same handle within one write scope. Detaching a subtree retires
its final attachments; a document also attached elsewhere survives. A Rust handle
copy alone does not retain anything. `attempt_cycle` is an intentional
qualification probe that attempts invalid ownership and must trap.

Application operations bound paths to 32 components and each folder's child and
document maps to 64 entries. A move to a deeper location checks subtree height
with at most 256 visits before mutation. These domain limits are separate from
the Store's bounded dynamic cycle checks and compile-time schema graph limits.
Queries use `root::read`; controller-guarded updates use `root::with`.

From the repository root, use the [generic app builder](../../../BUILDING.md):

```sh
python3 ver1/tools/build-app.py \
  --manifest-path ver1/tests/fixtures/recursive-folders/Cargo.toml \
  --out-dir ver1/target/recursive-folders --name folders-v1
python3 ver1/tools/build-app.py \
  --manifest-path ver1/tests/fixtures/recursive-folders/Cargo.toml \
  --features revision-two \
  --out-dir ver1/target/recursive-folders --name folders-v2
```

Install without Wire arguments and use `wasm_memory_persistence = keep` for
upgrade. The package name differs from its library target, and native descriptors
generate the interface from the selected revision's typed endpoints.

Use `[]` for the top folder. `create_folder([], 1)` creates a child;
`put_document([1], 7, 42)` creates a document there. After creating sibling `2`,
`share_document([1], 7, [2], 9)` attaches the same document under another key.
Updating either attachment changes the shared document. Detaching folder `1`
leaves the attachment under folder `2` alive. `move_folder` moves a subtree
without rebuilding it, and `reclaim` advances bounded physical cleanup.
The [endpoint source](src/lib.rs) defines the complete interface.

[Folder V2](src/folder/memory/v2.rs) recursively composes `upgrade_module` and
`rebuild_map_with`. [Document V2](src/document/memory/v2.rs) preserves each value
and adds `bonus = 200`; aliases converge on one converted document. Folder's
revision also advances to 2 even though its field shape is unchanged. Fresh V2
installation constructs V2 directly. These are application-version conversions
compiled against the current SDK identity scheme, not compatibility with an
earlier SDK prototype format.

[Native lifecycle cases](src/folder/tests.rs),
[root upgrade cases](src/root/tests.rs) and
[contract cases](tests/contracts.rs) specify sharing, moves, cleanup, rollback,
self/mutual recursion and representation sensitivity. Native snapshots simulate
the IC rollback boundary; successful native checks alone do not qualify Wasm
endpoints, populated KEEP upgrades or actual IC rollback.
