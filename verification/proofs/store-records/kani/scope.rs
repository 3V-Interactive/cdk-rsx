impl<'i> Context<'i> {
    pub(crate) fn fixture_new(store: &'i Store) -> Self { Self::new(store, false) }
    // Borrow the real Context instead of claiming its unresolved natural Drop.
    // All production finalization statements execute before Active ends.
    pub(crate) fn fixture_frame<'s, R>(&'s self, f: impl FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
        let active = Active::enter(self)?;
        let result = f(&Scope { cx: self, marker: PhantomData });
        self.finish();
        drop(active);
        result
    }
}

impl<'i> Context<'i> {
    // Pin the actual Context only for the ownership-transfer prefix. No pending
    // drain, record finalization or implicit Context destructor is substituted.
    pub(crate) fn fixture_active<R>(&self, f: impl FnOnce() -> Result<R>) -> Result<R> {
        let active = Active::enter(self)?;
        let result = f();
        drop(active);
        result
    }
}
