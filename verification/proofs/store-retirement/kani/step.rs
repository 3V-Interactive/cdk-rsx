// Visibility-only active-frame adapter. selected_pending_step is reconstructed
// from the exact production finish loop with its break becoming false return.
impl<'i> Context<'i> {
    pub(crate) fn fixture_step(&self) -> Result<bool> {
        let active = Active::enter(self)?;
        self.no_loans()?;
        cdk_rsx_engine_hylix::check_no_loans().map_err(|_| Error::Hylix)?;
        let advanced = self.selected_pending_step();
        self.no_loans()?;
        drop(active);
        Ok(advanced)
    }
}
