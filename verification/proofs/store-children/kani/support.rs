thread_local! {
    static DROPS: Cell<[u8; 6]> = const { Cell::new([0; 6]) };
}
struct NodeData { tag: usize, scalar: u8 }
impl Drop for NodeData {
    fn drop(&mut self) {
        let mut drops = DROPS.get();
        drops[self.tag] += 1;
        DROPS.set(drops);
    }
}
struct Node;
module_children! { struct Links { child: ChildSlot<Node>, sibling: ChildSlot<Node> } }
unsafe impl NyxusData for NodeData { const __NYXUS_POLICY: [u8; 32] = [1; 32]; }
unsafe impl ModuleMemory for Node {
    type Data = NodeData;
    type Children = Links;
    const CONTRACT: [u8; 32] = [2; 32];
    fn physical_contract() -> [u8; 32] { [3; 32] }
}
const KEY: MemoryKey<Node> = unsafe { MemoryKey::new() };
fn create<'s>(scope: &Scope<'s>, tag: usize, value: u8) -> Detached<'s, Node> {
    scope.create(&KEY, NodeData { tag, scalar: value }).unwrap()
}
fn fixture_write<R>(store: &Store, f: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
    // This theorem exports the real pending-retirement prefix, not Context Drop
    // or record finalization. The actual transient buffers remain retained.
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(store));
    scope::selected_execute_write(&cx, f)
}
// Supplied native typed-cell ownership for modular transition callers. The
// source constructor is checked separately. Original typed raw pointers remain
// available for observations; numeric directory answers never create owners.
struct SuppliedCell {
    pointer: *mut PhysicalModule<Node>,
    reference: ModuleRef<Node>,
}
impl SuppliedCell {
    fn new(store: &Store, tag: usize, scalar: u8) -> Self {
        let mut cell = Box::new_in(PhysicalModule::<Node> {
            data: RefCell::new(NodeData { tag, scalar }), children: Links::default(),
        }, Nyxus);
        let address = (&mut *cell as *mut PhysicalModule<Node>).expose_provenance();
        let identity = store.insert::<Node>(address).unwrap();
        let (pointer, _) = Box::into_raw_with_allocator(cell);
        unsafe { (*pointer).children.bind_owner(identity).unwrap(); }
        Self { pointer, reference: ModuleRef { identity, pointer: address, binding_epoch: 1, marker: PhantomData } }
    }
    fn fields(&self) -> &Links { unsafe { &(*self.pointer).children } }
    fn scalar(&self) -> u8 { unsafe { (*self.pointer).data.borrow().scalar } }
    fn identity(&self) -> Identity { self.reference.identity }
}
struct SuppliedTree { root: SuppliedCell, child: SuppliedCell, grandchild: SuppliedCell, sibling: SuppliedCell }
impl SuppliedTree {
    fn new(store: &Store, value: u8) -> Self {
        let root = SuppliedCell::new(store, 0, value);
        let child = SuppliedCell::new(store, 1, 29);
        let grandchild = SuppliedCell::new(store, 2, 41);
        let sibling = SuppliedCell::new(store, 3, 73);
        store.update(root.identity(), |slot| slot.state = backend::ROOT).unwrap();
        store.set_root(root.identity());
        for (entry, parent) in [(&child, root.identity()), (&grandchild, child.identity()), (&sibling, root.identity())] {
            store.update(entry.identity(), |slot| { slot.state = backend::ATTACHED; slot.parent = parent; }).unwrap();
        }
        root.fields().child.fixture_seed(child.identity());
        root.fields().sibling.fixture_seed(sibling.identity());
        child.fields().child.fixture_seed(grandchild.identity());
        Self { root, child, grandchild, sibling }
    }
}
fn supplied_detached_child(cx: &scope::Context<'_>, tree: &SuppliedTree) {
    cx.store.update(tree.child.identity(), |slot| {
        slot.state = backend::DETACHED;
        slot.parent = Identity::NONE;
    }).unwrap();
    tree.root.fields().child.fixture_seed(Identity::NONE);
    cx.fixture_seed_pending(tree.child.reference);
}
