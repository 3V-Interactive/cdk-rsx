// Closed two-type substitute for Box<dyn BufferedValue>. Each variant
// owns the original independent Box and dispatches to its generic codec.
enum Carrier {
    Row(Box<Buffered<Row>>),
    Stamp(Box<Buffered<Stamp>>),
}
impl Carrier {
    fn flush(&self, block: Block) -> Result<()> {
        match self {
            Self::Row(value) => value.flush(block),
            Self::Stamp(value) => value.flush(block),
        }
    }

    fn flush_in(&self, block: Block, storage: &mut dyn Storage) -> Result<()> {
        match self {
            Self::Row(value) => value.flush_in(block, storage),
            Self::Stamp(value) => value.flush_in(block, storage),
        }
    }
}

// A second independent codec. Its ordinary Drop only observes transient cleanup.
thread_local! {
    static STAMP_DROPS: Cell<u8> = const { Cell::new(0) };
    static STAMP_IN_STORE: Cell<bool> = const { Cell::new(false) };
}
struct Stamp(u8);
impl Codec for Stamp {
    const __CODEC_POLICY: [u8; 32] = [2; 32];
    const SIZE: usize = 2;
    fn encode(&self, out: &mut [u8]) {
        out[0] = 0x55;
        out[1] = self.0;
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        match bytes {
            [0x55, value] => Ok(Self(*value)),
            _ => Err(cdk_rsx_engine_hylix::Error::Bounds),
        }
    }
}
// SAFETY: this scalar has no durable children to release.
unsafe impl HylixValue for Stamp {
    fn retire(self, _: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        Ok(())
    }
}
impl Drop for Stamp {
    fn drop(&mut self) {
        STAMP_DROPS.set(STAMP_DROPS.get() + 1);
        STAMP_IN_STORE.set(scope::with_current(|_| ()).is_some());
    }
}
