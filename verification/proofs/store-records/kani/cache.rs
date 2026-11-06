impl FrameRecords {
    pub(crate) fn fixture_reserve_one(&self) { self.entries.borrow_mut().reserve_exact(1); }
    pub(crate) fn fixture_shape(&self) -> (usize, usize) {
        let entries = self.entries.borrow();
        (entries.len(), entries.capacity())
    }
}
