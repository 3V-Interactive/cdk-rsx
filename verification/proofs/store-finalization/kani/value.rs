// One homogeneous codec instance. Its ordinary Drop observes transient cleanup
// but never retires durable children; only HylixValue::retire owns that action.
thread_local! {
    static SNAPSHOT_DROPS: Cell<u8> = const { Cell::new(0) };
    static DROP_IN_STORE: Cell<bool> = const { Cell::new(false) };
    static DROP_IN_PROVIDER: Cell<bool> = const { Cell::new(false) };
}
struct Row { scalar: u8, edge: u8 }
impl Codec for Row {
    const __CODEC_POLICY: [u8; 32] = [1; 32];
    const SIZE: usize = 2;
    fn encode(&self, out: &mut [u8]) { out[0] = self.scalar; out[1] = self.edge; }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        if bytes.len() != 2 { return Err(cdk_rsx_engine_hylix::Error::Bounds); }
        Ok(Self { scalar: bytes[0], edge: bytes[1] })
    }
}
unsafe impl HylixValue for Row {
    fn retire(self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        if self.edge != 0 { storage.deallocate(cdk_rsx_engine_hylix::fixture_block(u64::from(self.edge), 1))?; }
        Ok(())
    }
}
impl Drop for Row {
    fn drop(&mut self) {
        SNAPSHOT_DROPS.set(SNAPSHOT_DROPS.get() + 1);
        DROP_IN_STORE.set(scope::with_current(|_| ()).is_some());
        DROP_IN_PROVIDER.set(cdk_rsx_engine_hylix::context_id().is_ok());
    }
}
