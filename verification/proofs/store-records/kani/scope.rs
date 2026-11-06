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
