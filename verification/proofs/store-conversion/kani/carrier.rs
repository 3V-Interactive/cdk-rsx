// Visibility-only adapters inside the actual scope module. They delegate to the
// complete production methods; no frame, cell, ticket, or registry is modeled.
impl<'i> Context<'i> {
    pub(crate) fn fixture_new(store: &'i Store) -> Self { Self::new(store, false) }
    pub(crate) fn fixture_retirement_completed(&self) -> bool {
        self.loans.get() == 0 && self.pending.borrow().is_empty() && self.records.fixture_empty_shape()
    }
    pub(crate) fn fixture_convert<'s, M: ModuleMemory, N: ModuleMemory>(
        &'s self, ticket: Detached<'s, M>, old: &MemoryKey<M>, new: &MemoryKey<N>,
        data: impl for<'a> FnOnce(&Upgrade<'a>, M::Data) -> Result<N::Data>,
        children: impl for<'a> FnOnce(&Upgrade<'a>, &M::Children, &N::Children) -> Result<()>,
    ) -> Result<Detached<'s, N>> {
        Upgrade { scope: Scope { cx: self, marker: PhantomData } }.convert(ticket, old, new, data, children)
    }
    pub(crate) fn fixture_convert_ref<M: ModuleMemory, N: ModuleMemory>(
        &self, reference: ModuleRef<M>, root: bool, old: &MemoryKey<M>, new: &MemoryKey<N>,
        data: impl for<'a> FnOnce(&Upgrade<'a>, M::Data) -> Result<N::Data>,
        children: impl for<'a> FnOnce(&Upgrade<'a>, &M::Children, &N::Children) -> Result<()>,
    ) -> Result<ModuleRef<N>> {
        self.convert(reference, root, old, new, data, children)
    }
}
