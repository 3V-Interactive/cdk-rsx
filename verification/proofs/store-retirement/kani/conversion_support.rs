thread_local! { static TARGET_DROPS: Cell<[u8; 6]> = const { Cell::new([0; 6]) }; }
struct TargetData { tag: usize, scalar: u16 }
impl Drop for TargetData {
    fn drop(&mut self) {
        let mut drops = TARGET_DROPS.get(); drops[self.tag] += 1; TARGET_DROPS.set(drops);
    }
}
unsafe impl NyxusData for TargetData { const __NYXUS_POLICY: [u8; 32] = [8; 32]; }
struct OldParent;
struct NewParent;
struct NewLeaf;
module_children! { struct OldFields { retained: ChildSlot<Node>, changed: ChildSlot<Node>, removed: ChildSlot<Node> } }
module_children! { struct NewFields { retained: ChildSlot<Node>, changed: ChildSlot<NewLeaf> } }
unsafe impl ModuleMemory for OldParent {
    type Data = NodeData; type Children = OldFields;
    const CONTRACT: [u8; 32] = [4; 32]; fn physical_contract() -> [u8; 32] { [5; 32] }
}
unsafe impl ModuleMemory for NewParent {
    type Data = TargetData; type Children = NewFields;
    const CONTRACT: [u8; 32] = [6; 32]; fn physical_contract() -> [u8; 32] { [7; 32] }
}
unsafe impl ModuleMemory for NewLeaf {
    type Data = TargetData; type Children = ();
    const CONTRACT: [u8; 32] = [9; 32]; fn physical_contract() -> [u8; 32] { [10; 32] }
}
const PKEY: MemoryKey<OldParent> = unsafe { MemoryKey::new() };
const QKEY: MemoryKey<NewParent> = unsafe { MemoryKey::new() };
const NKEY: MemoryKey<NewLeaf> = unsafe { MemoryKey::new() };
struct ConversionTree {
    parent: ModuleRef<OldParent>, pointer: *mut PhysicalModule<OldParent>,
    retained: SuppliedCell, changed: SuppliedCell, removed: SuppliedCell,
}
impl ConversionTree {
    fn new(store: &Store, value: u8) -> Self {
        let mut cell = Box::new_in(PhysicalModule::<OldParent> {
            data: RefCell::new(NodeData { tag: 0, scalar: value }), children: OldFields::default(),
        }, Nyxus);
        let address = (&mut *cell as *mut PhysicalModule<OldParent>).expose_provenance();
        let identity = store.insert::<OldParent>(address).unwrap();
        let (pointer, _) = Box::into_raw_with_allocator(cell);
        unsafe { (*pointer).children.bind_owner(identity).unwrap(); }
        let parent = ModuleRef { identity, pointer: address, binding_epoch: 1, marker: PhantomData };
        let retained = SuppliedCell::new(store, 1, 29);
        let changed = SuppliedCell::new(store, 2, 41);
        let removed = SuppliedCell::new(store, 3, 73);
        store.update(identity, |slot| slot.state = backend::ROOT).unwrap(); store.set_root(identity);
        for cell in [&retained, &changed, &removed] {
            store.update(cell.identity(), |slot| { slot.state = backend::ATTACHED; slot.parent = identity; }).unwrap();
        }
        let fields = unsafe { &(*pointer).children };
        fields.retained.fixture_seed(retained.identity());
        fields.changed.fixture_seed(changed.identity());
        fields.removed.fixture_seed(removed.identity());
        Self { parent, pointer, retained, changed, removed }
    }
}
fn convert_node(_: &Upgrade<'_>, old: NodeData) -> Result<TargetData> {
    Ok(TargetData { tag: old.tag, scalar: u16::from(old.scalar) + 1 })
}
fn convert_child_fields(upgrade: &Upgrade<'_>, old: &OldFields, new: &NewFields) -> Result<()> {
    let kept = old.retained.take(upgrade.scope())?.unwrap();
    new.retained.attach(upgrade.scope(), kept)?;
    let changed = old.changed.take(upgrade.scope())?.unwrap();
    let changed = upgrade.convert(changed, &KEY, &NKEY, convert_node, |_, _, _| Ok(()))?;
    new.changed.attach(upgrade.scope(), changed)?;
    // Intentionally omit old.removed; the actual old group drop must enqueue it.
    Ok(())
}
