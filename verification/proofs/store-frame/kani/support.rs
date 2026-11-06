const KEY: MemoryKey<M> = unsafe { MemoryKey::new() };
// Supplied typed permission, independent of directory/containment numbers.
struct TypedOwner { pointer: *mut PhysicalModule<M> }
impl TypedOwner {
    fn new(value: u64) -> Self {
        Self { pointer: Box::into_raw(Box::new(PhysicalModule::<M> {
            data: RefCell::new(value), children: (),
        })) }
    }
    fn address(&self) -> usize { self.pointer.expose_provenance() }
}
impl Drop for TypedOwner {
    fn drop(&mut self) { unsafe { drop(Box::from_raw(self.pointer)); } }
}
fn supplied(store: &Store, owner: &TypedOwner) -> ModuleRef<M> {
    // Actual directory insertion closure, while Core's actual exclusive
    // directory loan is held. Destructor authority remains with TypedOwner.
    let identity = store.directory(|d| fixture_insert(d, owner.address(), M::physical_contract())).unwrap();
    ModuleRef { identity, pointer: owner.address(), binding_epoch: 1, marker: PhantomData }
}
