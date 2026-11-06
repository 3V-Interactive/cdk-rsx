struct TypedOwner {
    pointer: *mut PhysicalModule<M>,
}
impl TypedOwner {
    fn new(value: u64) -> Self {
        Self { pointer: Box::into_raw(Box::new(PhysicalModule::<M> {
            data: RefCell::new(value), children: (),
        })) }
    }
    fn address(&self) -> usize { self.pointer.expose_provenance() }
    fn range(&self) -> std::ops::Range<usize> {
        self.address()..self.address() + std::mem::size_of::<PhysicalModule<M>>()
    }
}
impl Drop for TypedOwner {
    fn drop(&mut self) {
        // All guards/Contexts end before this supplied physical owner is dropped.
        unsafe { drop(Box::from_raw(self.pointer)); }
    }
}
fn directory(first: &TypedOwner, second: &TypedOwner) -> (Store, Identity, Identity) {
    let mut d = PhysicalDirectory::empty(31);
    d.slots.reserve_exact(2);
    let a = metadata_insert(&mut d, first.address(), M::physical_contract()).unwrap();
    let b = metadata_insert(&mut d, second.address(), M::physical_contract()).unwrap();
    (Store { directory: RefCell::new(d) }, a, b)
}
fn bind(store: &Store, owner: &TypedOwner, id: Identity) -> ModuleRef<M> {
    selected_bind::<M>(store.slot(id), id, |range| range == owner.range()).unwrap()
}
const KEY: MemoryKey<M> = unsafe { MemoryKey::new() };

const KEY_N: MemoryKey<N> = unsafe { MemoryKey::new() };

fn publish_next_epoch(store: &Store, owner: &TypedOwner, id: Identity) -> ModuleRef<N> {
    let before = store.slot(id).unwrap();
    let epoch = metadata_next_epoch(before).unwrap();
    store.directory(|d| {
        metadata_update(d, id, metadata_begin).unwrap();
        metadata_update(d, id, |s| metadata_publish(s, owner.pointer.cast(), epoch, N::physical_contract())).unwrap();
        metadata_update(d, id, |s| metadata_finish(s, DETACHED)).unwrap();
    });
    selected_bind::<N>(store.slot(id), id, |range| range == owner.range()).unwrap()
}
