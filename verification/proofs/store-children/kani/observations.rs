impl<'i> Context<'i> {
    pub(crate) fn fixture_pending(&self, id: Identity) -> usize {
        self.pending.borrow().iter().filter(|entry| entry.identity == id).count()
    }
    pub(crate) fn fixture_pending_len(&self) -> usize { self.pending.borrow().len() }
    pub(crate) fn fixture_transition<'s, R>(&'s self, f: impl FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
        let active = Active::enter(self)?;
        let result = f(&Scope { cx: self, marker: PhantomData });
        self.no_loans()?;
        drop(active);
        result
    }
    pub(crate) fn fixture_seed_pending<M: ModuleMemory>(&self, reference: ModuleRef<M>) {
        self.pending.borrow_mut().push(Pending { identity: reference.identity, destroy: release::<M> });
    }
    pub(crate) fn fixture_try_attach<M: ModuleMemory>(&self, owner: Identity, ticket: Detached<'_, M>) -> Result<Identity> {
        self.attach(owner, ticket)
    }
    pub(crate) fn fixture_try_detach<M: ModuleMemory>(&self, owner: Identity, id: Identity) -> Result<Detached<'_, M>> {
        self.detach::<M>(owner, id)
    }
    pub(crate) fn fixture_ticket<'s, M: ModuleMemory>(&'s self, reference: ModuleRef<M>) -> Detached<'s, M> {
        Detached { reference, scope: (self as *const Context<'_>).cast(), marker: PhantomData }
    }
}
