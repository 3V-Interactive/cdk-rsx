impl FrameRecords {
    pub(crate) fn fixture_with<T:HylixValue,R>(&self,f:impl FnOnce(&Buffered<T>)->R)->R {
        let entries=self.entries.borrow();
        let row=entries[0].value.as_any().downcast_ref::<Buffered<T>>().unwrap();
        f(row)
    }
}
