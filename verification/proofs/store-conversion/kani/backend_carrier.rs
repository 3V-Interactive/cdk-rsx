// Visibility-only owner constructor. It invokes the actual empty initializer,
// supplies its native allocation, and pins it while Store refers to it.
pub(crate) fn fixture_store(namespace: u64) -> (Box<PhysicalDirectory>, Store) {
    let mut owner = Box::new(PhysicalDirectory::empty(namespace));
    owner.slots.reserve_exact(1);
    let store = Store { directory: std::ptr::NonNull::from(&mut *owner),
        hylix: std::rc::Rc::new(std::cell::OnceCell::new()) };
    (owner, store)
}
