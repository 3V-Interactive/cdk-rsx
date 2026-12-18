// One write scope with the same concrete Context and pending owner tickets.
// Take one owner at a time so the verifier can observe the intermediate slot.
impl<'a> Context<'a> {
    pub fn write_frame(store: &'a Store) -> Self {
        let cx = Self::new(store, false);
        cx.pending.borrow_mut().reserve_exact(1);
        cx
    }

    pub fn access(&self) -> Scope<'_> {
        Scope {
            cx: self,
            marker: PhantomData,
        }
    }

    pub fn retire_last(&self) {
        let pending = self.pending.borrow_mut().pop().unwrap();
        (pending.destroy)(self, pending.identity).unwrap();
    }

    pub fn quiescent(&self) -> bool {
        self.no_loans().is_ok() && self.pending.borrow().is_empty()
    }
}
