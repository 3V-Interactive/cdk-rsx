impl<'i> Context<'i> {
    pub(crate) fn fixture_loan_count(&self)->usize {self.loans.get()}
    pub(crate) fn fixture_guard_boundary<'s,R>(&'s self,f:impl FnOnce(&Scope<'s>)->Result<R>)->Result<R>{
        let active=Active::enter(self)?;
        let result=f(&Scope{cx:self,marker:PhantomData});
        self.no_loans()?;
        drop(active);result
    }
}
