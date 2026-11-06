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
struct OldData { scalar: u8, payload: Box<u8>, token: OldToken }
struct NewData { scalar: u16, payload: Box<u8>, _token: NewToken }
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
fn fixture_store(namespace: u64) -> (Box<PhysicalDirectory>, Store) {
    backend::fixture_store(namespace)
}
// The formal export excludes record finalization and Context's implicit
// destructor. This actual owner is retained after pending retirement completes.
// No loan/reference escapes; native witnesses execute the complete public frame.
fn fixture_write<R>(store: &Store, f: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
    let cx = std::mem::ManuallyDrop::new(scope::Context::fixture_new(store));
    let result = scope::selected_execute_write(&cx, f);
    check_retirement_complete(&cx);
    result
}
fn check_retirement_complete(cx: &scope::Context<'_>) {
    assert!(cx.fixture_retirement_completed(), "retirement prefix leaves zero loans pending owners and record capacity");
}
fn create<'s>(scope: &Scope<'s>, value: u8) -> Detached<'s, M> {
    scope.create(&OLD, OldData { scalar: value, payload: Box::new(value), token: OldToken }).unwrap()
}
// Explicit lower precondition for the root seam: one genuinely allocated,
// initialized, uniquely owned typed cell, with actual directory identity/state.
// Public Scope::create/make_root construction is outside this root component.
fn supplied_root(store: &Store, scalar: u8) -> ModuleRef<M> {
    let cell = Box::new_in(PhysicalModule::<M> {
        data: RefCell::new(OldData { scalar, payload: Box::new(scalar), token: OldToken }), children: (),
    }, Nyxus);
    let (pointer, _) = Box::into_raw_with_allocator(cell);
    let id = store.insert::<M>(pointer.expose_provenance()).unwrap();
    store.update(id, |slot| slot.state = backend::ROOT).unwrap();
    store.set_root(id);
    let reference = ModuleRef { identity: id, pointer: pointer.expose_provenance(), binding_epoch: 1, marker: PhantomData };
    assert!(store.root() == id && store.slot(id).unwrap().state == backend::ROOT,
        "supplied typed root is installed in the actual directory");
    reference
}
fn convert_data(_: &Upgrade<'_>, old: OldData) -> Result<NewData> {
    let OldData { scalar, payload, token } = old;
    drop(token);
    Ok(NewData { scalar: u16::from(scalar) + 1, payload, _token: NewToken })
}
fn no_children(_: &Upgrade<'_>, _: &(), _: &()) -> Result<()> { Ok(()) }

// Final root destruction consumes exactly the current typed owner. The native
// destructor registry is exercised only by the complete SDK witness.
fn dispose<N: ModuleMemory>(store: &Store, reference: ModuleRef<N>) {
    let slot = store.remove(reference.identity).unwrap();
    unsafe { backend::destroy::<N>(slot.pointer) };
}
