// The actual retained-directory receiver is backed by one real pinned owner.
pub(crate) fn fixture_store(namespace: u64, capacity: usize) -> (Box<PhysicalDirectory>, Store) {
    let mut owner = Box::new(PhysicalDirectory::empty(namespace));
    owner.slots.reserve_exact(capacity);
    let store = Store { directory: std::ptr::NonNull::from(&mut *owner),
        hylix: std::rc::Rc::new(std::cell::OnceCell::new()) };
    (owner, store)
}
