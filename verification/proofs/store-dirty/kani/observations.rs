impl FrameRecords {
    pub(crate) fn fixture_dirty<T:HylixValue>(&self,block:Block)->bool {
        self.selected_cached::<T>(block).unwrap().unwrap().dirty.get()
    }
}
