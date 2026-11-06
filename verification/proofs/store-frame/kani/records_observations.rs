impl FrameRecords {
    pub(super) fn fixture_empty(&self) -> bool { self.entries.borrow().is_empty() }
}
