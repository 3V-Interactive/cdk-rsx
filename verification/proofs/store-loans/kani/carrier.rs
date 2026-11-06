impl<'i> Context<'i> {
    pub fn fixture_new(store: &'i Store, read_only: bool) -> Self { Self::new(store, read_only) }
    pub fn fixture_scope(&self) -> Scope<'_> {
        assert!(!self.read_only, "fixture never forges a write Scope for a read-only frame");
        Scope { cx: self, marker: PhantomData }
    }
    pub fn fixture_read_scope(&self) -> ReadScope<'_> {
        assert!(self.read_only, "fixture read-only carrier requires its read-only frame premise");
        ReadScope { cx: self, marker: PhantomData }
    }
    pub fn count(&self) -> usize { self.loans.get() }
    pub fn completion(&self) -> Result<()> { self.no_loans() }
}
