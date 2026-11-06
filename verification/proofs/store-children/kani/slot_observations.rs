impl<M: ModuleMemory> ChildSlot<M> {
    pub(crate) fn fixture_identity(&self) -> Identity { *self.child.borrow() }
    pub(crate) fn fixture_owner(&self) -> Identity { self.owner.get() }
    // The caller supplies the initial valid owning tree, never an application
    // API. These initialized fields remain the actual ChildSlot representation.
    pub(crate) fn fixture_seed(&self, child: Identity) { *self.child.borrow_mut() = child; }
}
