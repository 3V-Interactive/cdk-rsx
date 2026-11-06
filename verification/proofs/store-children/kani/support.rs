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
fn dispose_root(scope: &Scope<'_>, reference: ModuleRef<Node>) {
    let slot = scope.cx.store.remove(reference.identity).unwrap();
    unsafe { backend::destroy::<Node>(slot.pointer); }
}
