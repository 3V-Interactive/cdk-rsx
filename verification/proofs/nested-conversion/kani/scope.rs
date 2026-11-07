impl<'i> Context<'i> {
    pub(crate) fn fixture_transition<'s,R>(&'s self,f:impl FnOnce(&Scope<'s>)->Result<R>)->Result<R> {
        let active=Active::enter(self)?;
        let result=f(&Scope{cx:self,marker:PhantomData});
        self.no_loans()?;
        drop(active);
        result
    }
    pub(crate) fn fixture_seed_pending<M:ModuleMemory>(&self,reference:ModuleRef<M>) {
        self.pending.borrow_mut().push(Pending{identity:reference.identity,destroy:release::<M>});
    }
    pub(crate) fn fixture_pending(&self,id:Identity)->usize {
        self.pending.borrow().iter().filter(|entry|entry.identity==id).count()
    }
}

impl<'i> Context<'i> {
    pub(crate) fn fixture_pending_is<M:ModuleMemory>(&self,id:Identity)->bool {
        self.pending.borrow().iter().any(|p|p.identity==id && std::ptr::fn_addr_eq(p.destroy,release::<M> as fn(&Context<'_>,Identity)->Result<()>))
    }
    pub(crate) fn fixture_step(&self)->Result<bool> {
        let active=Active::enter(self)?;
        self.no_loans()?;
        cdk_rsx_engine_hylix::check_no_loans().map_err(|_|Error::Hylix)?;
        let advanced=self.selected_pending_step();
        self.no_loans()?;
        drop(active);
        Ok(advanced)
    }
}

// Checked source specialization: the real popped function must be exactly the
// typed release body invoked below. No callback, memory or successful result is
// supplied in its place. The unspecialized pending step remains staged.
fn checked_release<M:ModuleMemory>(cx:&Context<'_>,entry:Pending) {
    assert!(std::ptr::fn_addr_eq(entry.destroy,release::<M> as fn(&Context<'_>,Identity)->Result<()>),
        "popped pending callback equals the exact typed dispatch specialization");
    release::<M>(cx,entry.identity).unwrap_or_else(|e|fatal(e));
}
impl<'i> Context<'i> {
    pub(crate) fn fixture_step_as<M:ModuleMemory>(&self)->Result<bool> {
        let active=Active::enter(self)?;self.no_loans()?;
        cdk_rsx_engine_hylix::check_no_loans().map_err(|_|Error::Hylix)?;
        #[cfg(kani)] let advanced=self.selected_pending_step_as::<M>();
        #[cfg(not(kani))] let advanced=self.selected_pending_step();
        self.no_loans()?;drop(active);Ok(advanced)
    }
}
