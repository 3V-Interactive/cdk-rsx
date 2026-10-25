use cdk_rsx_engine_minima::{Block, BlockRef, CollectionId, Root, Storage};
#[cfg(feature = "io-counts")]
use core::cell::Cell;
#[derive(Clone, Copy, Default)]
pub(super) struct Traffic {
    pub(super) reads: u64,
    pub(super) writes: u64,
    pub(super) read_bytes: u64,
    pub(super) write_bytes: u64,
}
pub(super) struct MeasuredStorage<'a> {
    inner: &'a mut dyn Storage,
    #[cfg(feature = "io-counts")]
    traffic: Cell<Traffic>,
}
impl<'a> MeasuredStorage<'a> {
    pub(super) fn new(inner: &'a mut dyn Storage) -> Self {
        Self {
            inner,
            #[cfg(feature = "io-counts")]
            traffic: Cell::new(Traffic::default()),
        }
    }
    pub(super) fn traffic(&self) -> Traffic {
        #[cfg(feature = "io-counts")]
        {
            self.traffic.get()
        }
        #[cfg(not(feature = "io-counts"))]
        {
            Traffic::default()
        }
    }
}
impl Storage for MeasuredStorage<'_> {
    fn root(&self) -> Root {
        self.inner.root()
    }
    fn same_root(&self, root: &Root) -> bool {
        self.inner.same_root(root)
    }
    fn allocate(&mut self, id: CollectionId) -> cdk_rsx_engine_minima::Result<Block> {
        self.inner.allocate(id)
    }
    fn allocate_collection<'a>(
        &mut self,
        collection: &'a cdk_rsx_engine_minima::Collection,
    ) -> cdk_rsx_engine_minima::Result<cdk_rsx_engine_minima::CollectionAllocation<'a>> {
        self.inner.allocate_collection(collection)
    }
    fn grow_collection(
        &mut self,
        collection: &mut cdk_rsx_engine_minima::Collection,
        blocks: usize,
    ) -> cdk_rsx_engine_minima::Result<()> {
        self.inner.grow_collection(collection, blocks)
    }
    fn validate(&self, id: CollectionId) -> cdk_rsx_engine_minima::Result<()> {
        self.inner.validate(id)
    }
    fn read(
        &self,
        block: BlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> cdk_rsx_engine_minima::Result<()> {
        #[cfg(feature = "io-counts")]
        {
            let mut t = self.traffic.get();
            t.reads += 1;
            t.read_bytes += out.len() as u64;
            self.traffic.set(t);
        }
        self.inner.read(block, at, out)
    }
    fn write(
        &mut self,
        block: BlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> cdk_rsx_engine_minima::Result<()> {
        #[cfg(feature = "io-counts")]
        {
            let mut t = self.traffic.get();
            t.writes += 1;
            t.write_bytes += bytes.len() as u64;
            self.traffic.set(t);
        }
        self.inner.write(block, at, bytes)
    }
    fn read_collection(
        &self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        out: &mut [u8],
    ) -> cdk_rsx_engine_minima::Result<()> {
        #[cfg(feature = "io-counts")]
        {
            let mut t = self.traffic.get();
            t.reads += 1;
            t.read_bytes += out.len() as u64;
            self.traffic.set(t);
        }
        self.inner.read_collection(block, at, out)
    }
    fn write_collection(
        &mut self,
        block: cdk_rsx_engine_minima::CollectionBlockRef<'_>,
        at: u64,
        bytes: &[u8],
    ) -> cdk_rsx_engine_minima::Result<()> {
        #[cfg(feature = "io-counts")]
        {
            let mut t = self.traffic.get();
            t.writes += 1;
            t.write_bytes += bytes.len() as u64;
            self.traffic.set(t);
        }
        self.inner.write_collection(block, at, bytes)
    }
}
