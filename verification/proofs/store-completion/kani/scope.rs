impl<'i> Context<'i> {
    pub(crate) fn fixture_new(store: &'i Store) -> Self { Self::new(store, false) }
}
