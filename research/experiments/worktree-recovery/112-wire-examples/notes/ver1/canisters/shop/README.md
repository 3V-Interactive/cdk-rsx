# Shop canister

The [root marker](src/root/mod.rs) selects the current memory version and adapts
installation arguments. It generates lifecycle hooks and allocator integration.
The public business API is typed in [lib.rs](src/lib.rs). The build generates
`target/ic-apps/shop-v1.wire.json` and `shop-v2.wire.json` from those declarations.
Typed `#[query]` / `#[update]` endpoints use shared controller guards and
`root::read` for queries and `root::with` for updates. The root's `bind` function constructs Inventory, Branches, Settings, Checkout and Pricing once after installation/conversion. Checkout receives the same
`Rc<Inventory>` exposed directly by the app. Endpoints use
`root::with(|app| app.checkout().purchase(id, quantity))`; services need no Store
arguments or root forwarding. `Bindings` generates typed read/write views.
Stateful services declare a private `memory: Memory<Mem::State>` field, importing
the wrapper from `cdk_rsx_store::binding`. The derive supplies `bind` accepting
the opaque `Mem::MemoryHandle`; operations use `self.memory`
directly. There are no handwritten handle-unwrapping constructors.

Root contains only attachments, version composition and startup wiring.
Inventory owns listing operations; Settings owns the name/banner; Pricing owns
currency behavior. V1 pricing is stateless, and V2 attaches its stable memory.
Branches owns its private map of opaque Inventory handles.
Each listing holds a stock Cell and a separate description Blob. Children inherit
their saved placement; they need no global registration or numeric memory slots.

The default binary installs root V1. The `revision-two` binary selects V2. Its
[root converter](src/root/memory/v2.rs) delegates to Inventory and Branches V2, adopts settings
and descriptions, and creates a stable pricing module. Inventory rebuilds the
listing map, adds `featured` and converts stock Cells to add a reservation count.
The entire conversion, activation and old-graph cleanup occurs during the IC
upgrade, before queued business calls resume. There are no migration-maintenance
endpoints. Fresh V2 installation constructs V2 directly; repeated V2 replacement
opens the existing graph. Upgrades request `wasm_memory_persistence = keep`.

Deleting a listing removes its saved references. The Store automatically retires
unreferenced Cells/Blobs and amortizes physical cleanup across updates. Shared
children remain live while referenced. The optional `reclaim` method lets the
controller request additional bounded cleanup through generated `root::reclaim`.
It returns `(work_units, pending)` after scope finalization, accepts budgets 0..=64,
and reports status without reclamation at zero. Correct ownership does not depend
on calling it.

Controller methods enforce finite admission: 1,000 listings, 64-byte names,
80-byte banners, 8-byte currencies and 16-KiB descriptions. Public queries return
owned Wire values. Failed mutations trap and roll back the message.

[Inventory tests](src/inventory/tests.rs) check placement, converted contents,
adopted identities and cleanup; [root tests](src/root/tests.rs) cover fresh V2 and
repeated installation. The [PocketIC harness](../../tests/apps/src/main.rs)
installs V1, populates it, upgrades to V2 and immediately uses the converted app.
Multi-slice execution and late-failure rollback live in a separate test-only
qualification canister, keeping test machinery out of this app.

[Branches](src/branches/mod.rs) owns the bounded directory of branch memories.
`create_branch` creates an empty inventory. `move_branch` moves its attachment
without inspecting or changing inventory contents. Endpoints call
`app.branches().create(...)`, `.move_to(...)` and `.inventory(...)` directly.
Lifecycle probes and sample records live only in [Branches tests](src/branches/tests.rs).
Removal retires an unreferenced child; transient services do not pin it.

`add_to_main_and_branch` is a public method that calls two independent Inventory
instances in one `root::with`: it inserts a listing in the retained main inventory,
then in a stable branch. It uses only their public `add` methods. PocketIC verifies
both inserts and rejection of a duplicate in the second inventory after the first
insert succeeded; the IC trap restores the first inventory too, without a journal.
