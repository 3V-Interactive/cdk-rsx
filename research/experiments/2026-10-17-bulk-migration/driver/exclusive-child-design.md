# One exclusive opaque child: proposed extension

Research design against frozen source `6c8f9990839637badef9fdd8a98ada9b6f39571e`.
No SDK patch or qualification is implied. The flat IC gate must first establish
that consuming traversal has useful instruction/reuse behavior. The smallest
application-shaped follow-up is one opaque module containing one changed,
reference-free Map, with unrelated attachments adopted unchanged.

Final round status: P0 and P1 failed the ordinary-operation gate. This child
extension was not implemented; the following proof notes are deferred research.

## Authoring surface

Keep the explicit installation declaration. Add one context operation with the
same child-owned composition shape as the existing ordinary upgrade API:

```rust,ignore
// Root v2 only composes opaque attachments.
fn upgrade(cx: &mut consuming::Context<'_>, old: &v1::Memory) -> Result<Memory> {
    Ok(Memory {
        inventory: inventory_v2::upgrade(cx, old.inventory)?,
        settings: old.settings,
    })
}

// inventory/memory/v2.rs owns both the private record and its converter.
pub fn upgrade(
    cx: &mut consuming::Context<'_>,
    old: v1::MemoryHandle,
) -> Result<MemoryHandle> {
    Ok(MemoryHandle {
        inner: cx.upgrade_module(old.inner, upgrade_state)?,
    })
}

fn upgrade_state(
    cx: &mut consuming::Context<'_>,
    old: &v1::InventoryRoot,
) -> Result<InventoryRoot> {
    let count = old.listings.len(cx.read())?;
    Ok(InventoryRoot {
        listings: cx.consume(MapConsumption::new(old.listings, move |entry| {
            Ok(convert_entry(entry, count))
        }))?,
        settings: old.settings,
    })
}
```

Proposed method:

```rust,ignore
pub fn upgrade_module<S: MemoryContract, T: MemoryContract>(
    &mut self,
    previous: ModuleRef<S>,
    convert: impl FnOnce(&mut Context<'_>, &S) -> Result<T>,
) -> Result<ModuleRef<T>>;
```

Compile-check the advancing version, as the current `UpgradeContext` does. The
parent only passes the child's opaque handle to its public converter; it never
reads the private child record or performs the Map conversion. The child may
inspect its own source before/after scheduling, because no source destruction
has started. The returned mapper is still `'static` and cannot capture any
declaration reader. Reading other modules remains forbidden by the existing
module-local conversion convention, not a new runtime graph scan.

The first extension permits exactly one module level and one leaf task. It
rejects another `upgrade_module` inside the child or another consumed task. Do
not expose a nominally general recursive API and silently accept unproved
graphs. If that restriction makes the implementation awkward, retain this as
research rather than broadening it without evidence.

## Declaration and validation order

1. In the root declaration, verify that the old module occurs directly once in
   the source root and has inbound count one, before entering its converter.
2. Decode its typed `Versioned<S>` through `ModuleRef::get` and create a child
   declaration context whose occurrence check sees only that private record.
   Record the old module identity as forbidden in every target frame.
3. Inside the child, the existing `consume` proof checks that the source Map
   occurs directly once and has inbound count one. Scheduling creates its empty
   replacement but does not consume old data.
4. Finish the child's complete target record: omit both old module and old Map
   identities, attach the replacement Map once directly, and permit unchanged
   attachments. Create the fresh `ModuleRef<T>` in the old module's saved
   placement; the target Map already has its own source placement.
5. Finish the outer target record: omit both old module and old Map identities
   and attach the replacement module once directly. Reject source adoption or
   a missing/duplicated replacement before entering the consuming task.
6. Drop every declaration context/reader. Run the one Map task and publish the
   existing atomic migration root only after it completes. Existing generic
   disposal of the old root then releases the old module and detached Map.

The Map inbound proof alone is insufficient. If the old module has two saved
aliases, its Map can have inbound count one while the second module alias still
exposes it. Step 1 closes that case. A target that newly retains the old module
or the old Map must also fail in steps 4/5 even if the source was initially
exclusive. Validate all frames before the first leaf release; a check after
publication would leave a surviving alias to an intentionally detached source.

An unchanged adopted attachment cannot secretly reference the selected old Map
or module without contributing another inbound occurrence. Existing cycle and
resource admission rules continue to apply. Do not infer exclusivity from a
transient Rust handle count, typed privacy alone, or mapper purity.

## Minimal internal shape

Reuse the current one boxed `Task`. A small module wrapper owns the old/new
module IDs and delegates execution to the existing Map task. It presents the
module replacement as the root's directly attached replacement, while visiting
both its old module ID and the wrapped old Map ID for forbidden target checks.
The child context additionally receives its enclosing old module ID so its own
target cannot adopt that ancestor. This is bounded by the explicitly supported
one level, rather than a whole-graph references vector.

This needs no new storage capability or early module retirement. The existing
`ModuleRef::new_in` constructor retains the new target Map; the old module keeps
the source Map live until root cutover. The atomic migration birth ledger gains
one module resource, independent of entry count. It should not call
`dispose_later(old_module)` during declaration, mutate the old module record, or
change the normal `CollectionConversion` trait. Map leaf release remains owned
by the same adapter. No normal operation path gains work or state.

## Required follow-up qualification

- An opaque Inventory child with private V1/V2 records, parent attachments only,
  and child-owned conversion. Preserve both module and Map placement, adopted
  identity/aliases, all entry bytes, generated startup and later operations.
- A source root with two direct old-child aliases, and another with one direct
  old child plus a saved `Object<ModuleRef<OldChild>>` alias that survives into
  the target. In both cases Map inbound remains one. Reject before entering the
  child mapper/leaf observer, restore both native images, and keep callable V1
  plus the alias intact on the IC.
- An initially exclusive source whose target newly adopts the old child or old
  Map, plus missing/duplicated new-child attachments. Reject before release.
- Read the child's own source before/after scheduling, and compile-fail a mapper
  capturing that reader. An independent parent must not name/access the private
  record; use the module's public upgrade function in the positive fixture.
- First/middle/final leaf traps through the generated child/root lifecycle;
  complete IC rollback and safe retry. Compare uninstrumented instructions and
  separately instrumented peaks with ordinary opaque-module conversion.

No general nesting/alias support follows from these tests. A deeper path would
require the same proof and target checks at every ancestor, an explicit bounded
frontier, and separate qualification. A broad atomic actor replacement remains
deferred because general resource birth vectors are not bounded by this design.
