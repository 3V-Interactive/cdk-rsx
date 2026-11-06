impl Store {
    pub(crate) fn fixture_constructor_state(&self) -> bool {
        !self.core.poisoned.get()
            && self.core.hylix.get().is_none()
            && self.core.destructors.borrow().is_empty()
    }
}
