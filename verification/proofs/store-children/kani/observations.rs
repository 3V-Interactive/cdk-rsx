impl<'i> Context<'i> {
    pub(crate) fn fixture_pending(&self, id: Identity) -> usize {
        self.pending.borrow().iter().filter(|entry| entry.identity == id).count()
    }
    pub(crate) fn fixture_pending_len(&self) -> usize { self.pending.borrow().len() }
}
