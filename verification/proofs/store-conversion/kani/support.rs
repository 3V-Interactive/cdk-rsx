// Supplied lower allocator: Global supplies initialized/disjoint typed Boxes and
// Vec buffers. This is not a Nyxus allocator or Wasm pointer refinement proof.
thread_local! {
    static OLD_DROPS: Cell<usize> = const { Cell::new(0) };
    static NEW_DROPS: Cell<usize> = const { Cell::new(0) };
}
struct OldToken;
impl Drop for OldToken { fn drop(&mut self) { OLD_DROPS.set(OLD_DROPS.get() + 1); } }
struct NewToken;
impl Drop for NewToken { fn drop(&mut self) { NEW_DROPS.set(NEW_DROPS.get() + 1); } }
struct OldData { value: u8, payload: Box<u8>, token: OldToken }
struct NewData { value: u16, payload: Box<u8>, _token: NewToken }
struct M;
struct N;
unsafe impl NyxusData for OldData { const __NYXUS_POLICY: [u8;32] = [1;32]; }
unsafe impl NyxusData for NewData { const __NYXUS_POLICY: [u8;32] = [2;32]; }
unsafe impl ModuleMemory for M {
    type Data = OldData; type Children = (); const CONTRACT: [u8;32] = [1;32];
    fn physical_contract() -> [u8;32] { [11;32] }
}
unsafe impl ModuleMemory for N {
    type Data = NewData; type Children = (); const CONTRACT: [u8;32] = [2;32];
    fn physical_contract() -> [u8;32] { [12;32] }
}
const OLD: MemoryKey<M> = unsafe { MemoryKey::new() };
const NEW: MemoryKey<N> = unsafe { MemoryKey::new() };

// Actual retained Store projection. Its directory is a pinned owned native
// PhysicalDirectory. The absent provider and empty FrameRecords are structural.
fn fixture_store() -> (Box<PhysicalDirectory>, Store) {
    let mut owner = Box::new(PhysicalDirectory::empty(31));
    owner.slots.reserve_exact(1);
    let store = Store { directory: std::ptr::NonNull::from(&mut *owner),
        hylix: std::rc::Rc::new(std::cell::OnceCell::new()) };
    (owner, store)
}
fn create<'s>(scope: &Scope<'s>, value: u8) -> Detached<'s, M> {
    scope.create(&OLD, OldData { value, payload: Box::new(value), token: OldToken }).unwrap()
}
fn convert_data(_: &Upgrade<'_>, old: OldData) -> Result<NewData> {
    let OldData { value, payload, token } = old;
    drop(token);
    Ok(NewData { value: u16::from(value) + 1, payload, _token: NewToken })
}
fn no_children(_: &Upgrade<'_>, _: &(), _: &()) -> Result<()> { Ok(()) }

// Final root destruction consumes exactly the current typed owner. The native
// destructor registry is exercised only by the complete SDK witness.
fn dispose<N: ModuleMemory>(store: &Store, reference: ModuleRef<N>) {
    let slot = store.remove(reference.identity).unwrap();
    unsafe { backend::destroy::<N>(slot.pointer) };
}
