//! Native-only Store fixtures. The wrapper delegates every operation to a real
//! Arena; its independent ledger observes exact allocation identities and IO.
use cdk_rsx_engine_hylix::{
    Arena, Block, Codec, HylixValue, Storage, WorkingSetConfig, with_storage, with_storage_read,
};
use cdk_rsx_platform::memory::VecMemory;
use cdk_rsx_store::{Error, Result, Store};
use std::{cell::RefCell, rc::Rc};

#[derive(Default)]
pub struct Ledger {
    pub live: Vec<(Block, u64)>,
    writes: Vec<(Block, usize)>,
    pub retired: Vec<Block>,
    pub begins: usize,
    pub finishes: usize,
    pub discards: usize,
}
impl Ledger {
    pub fn total_writes(&self) -> usize {
        self.writes.iter().map(|entry| entry.1).sum()
    }
    pub fn closed(&self) {
        assert_eq!(
            self.begins,
            self.finishes + self.discards,
            "provider frames are closed"
        );
    }
    pub fn writes(&self, block: Block) -> usize {
        self.writes
            .iter()
            .find(|entry| entry.0 == block)
            .map_or(0, |entry| entry.1)
    }
    pub fn last(&self) -> Block {
        self.live.last().unwrap().0
    }
    pub fn check(&self, expected: &[(Block, u64)]) {
        self.closed();
        let mut actual: Vec<_> = self
            .live
            .iter()
            .map(|(b, n)| (b.offset(), b.generation(), *n))
            .collect();
        let mut wanted: Vec<_> = expected
            .iter()
            .map(|(b, n)| (b.offset(), b.generation(), *n))
            .collect();
        actual.sort_unstable();
        wanted.sort_unstable();
        assert_eq!(actual, wanted, "exact live provider owners");
    }
    fn range(&self, block: Block, at: u64, len: usize) {
        let size = self
            .live
            .iter()
            .find(|entry| entry.0 == block)
            .expect("IO owns a live block")
            .1;
        assert!(at.checked_add(len as u64).is_some_and(|end| end <= size));
    }
}
struct Metered {
    arena: Arena<VecMemory>,
    ledger: Rc<RefCell<Ledger>>,
}
impl Storage for Metered {
    fn frame_begin(&self, writable: bool) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.frame_begin(writable)?;
        self.ledger.borrow_mut().begins += 1;
        Ok(())
    }
    fn frame_finish(&mut self) -> cdk_rsx_engine_hylix::Result<()> {
        self.arena.frame_finish()?;
        self.ledger.borrow_mut().finishes += 1;
        Ok(())
    }
    fn frame_discard(&self) {
        self.arena.frame_discard();
        self.ledger.borrow_mut().discards += 1;
    }
    fn allocate(&mut self, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        let block = self.arena.allocate(len)?;
        assert!(!block.is_null(), "fixtures allocate nonempty owners");
        let mut ledger = self.ledger.borrow_mut();
        assert!(ledger.live.iter().all(|entry| entry.0 != block));
        for old in &ledger.retired {
            if old.offset() == block.offset() {
                assert_ne!(old.generation(), block.generation());
            }
        }
        ledger.live.push((block, len));
        Ok(block)
    }
    fn deallocate(&mut self, block: Block) -> cdk_rsx_engine_hylix::Result<()> {
        let index = self
            .ledger
            .borrow()
            .live
            .iter()
            .position(|entry| entry.0 == block)
            .expect("one live owner per free");
        self.arena.deallocate(block)?;
        let mut ledger = self.ledger.borrow_mut();
        ledger.live.remove(index);
        ledger.retired.push(block);
        Ok(())
    }
    fn resize(&mut self, block: Block, len: u64) -> cdk_rsx_engine_hylix::Result<Block> {
        let index = self
            .ledger
            .borrow()
            .live
            .iter()
            .position(|entry| entry.0 == block)
            .expect("resize owner");
        let replacement = self.arena.resize(block, len)?;
        self.ledger.borrow_mut().live[index] = (replacement, len);
        Ok(replacement)
    }
    fn len(&self, block: Block) -> cdk_rsx_engine_hylix::Result<u64> {
        let expected = self
            .ledger
            .borrow()
            .live
            .iter()
            .find(|entry| entry.0 == block)
            .expect("length owns a live block")
            .1;
        let actual = self.arena.len(block)?;
        assert_eq!(actual, expected);
        Ok(actual)
    }
    fn read(&self, block: Block, at: u64, out: &mut [u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.ledger.borrow().range(block, at, out.len());
        self.arena.read(block, at, out)
    }
    fn write(&mut self, block: Block, at: u64, bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<()> {
        self.ledger.borrow().range(block, at, bytes.len());
        self.arena.write(block, at, bytes)?;
        let mut ledger = self.ledger.borrow_mut();
        if let Some(entry) = ledger.writes.iter_mut().find(|entry| entry.0 == block) {
            entry.1 += 1;
        } else {
            ledger.writes.push((block, 1));
        }
        Ok(())
    }
}
pub fn store(config: u8) -> (Store, Rc<RefCell<Ledger>>) {
    let ledger = Rc::new(RefCell::new(Ledger::default()));
    let arena = Arena::format_with_config(
        VecMemory::new(),
        [0x73; 32],
        WorkingSetConfig {
            segment_bytes: 512 << ((config >> 2) & 3),
            max_segments: 1 + (config & 3) as usize,
            retain_clean: config & 16 != 0,
        },
    )
    .unwrap();
    let store = Store::default()
        .with_hylix(Metered {
            arena,
            ledger: ledger.clone(),
        })
        .unwrap();
    (store, ledger)
}

/// Exactly one owned stable allocation. Decoding and ordinary Drop are inert;
/// only the application's explicit owner retirement frees the allocation.
pub struct Bytes(pub Block);
impl Bytes {
    pub fn new(bytes: &[u8]) -> Result<Self> {
        assert!(!bytes.is_empty());
        with_storage(|storage| {
            let block = storage.allocate(bytes.len() as u64)?;
            storage.write(block, 0, bytes)?;
            Ok(Self(block))
        })
        .map_err(|_| Error::Hylix)
    }
    pub fn value(&self) -> Result<Vec<u8>> {
        with_storage_read(|storage| {
            let mut bytes = vec![0; storage.len(self.0)? as usize];
            storage.read(self.0, 0, &mut bytes)?;
            Ok(bytes)
        })
        .map_err(|_| Error::Hylix)
    }
    pub fn retire(self) -> Result<()> {
        with_storage(|storage| HylixValue::retire(self, storage)).map_err(|_| Error::Hylix)
    }
}
impl Codec for Bytes {
    // Native fuzz fixture policy; no installed ABI/admission claim is made.
    const __CODEC_POLICY: [u8; 32] = [0x62; 32];
    const SIZE: usize = Block::SIZE;
    fn encode(&self, bytes: &mut [u8]) {
        self.0.encode(bytes);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        Block::decode(bytes).map(Self)
    }
}
// SAFETY: Bytes contains one exclusively owned allocation; its inert snapshots
// never free or share it. Fixture mutation explicitly retires displaced owners.
unsafe impl HylixValue for Bytes {
    fn retire(self, storage: &mut dyn Storage) -> cdk_rsx_engine_hylix::Result<()> {
        storage.deallocate(self.0)
    }
}
pub fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| seed.wrapping_add((i as u8).wrapping_mul(17)))
        .collect()
}
pub fn index(raw: u8, len: usize) -> Option<usize> {
    (len != 0).then(|| raw as usize % len)
}
pub fn quiescent() {
    cdk_rsx_store::assert_quiescent();
    assert!(with_storage_read(|_| Ok(())).is_err());
    cdk_rsx_engine_hylix::check_no_loans().unwrap();
}
