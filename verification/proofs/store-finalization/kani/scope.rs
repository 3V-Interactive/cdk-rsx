// Visibility only. It delegates to the complete actual make_root method.
impl<'i> Context<'i> {
    pub(crate) fn fixture_make_root<M: ModuleMemory>(&self, ticket: Detached<'_, M>) -> Result<()> {
        self.make_root(ticket)
    }
}
