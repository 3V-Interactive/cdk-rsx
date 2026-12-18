//! Shared observation fixture: actual Arena<VecMemory>, plus a ledger of the
//! public Storage blocks. This is not an allocator model. Arena descriptors and
//! page reservations are outside this ledger; every collection-owned block is
//! accounted for, including exact generations and same-token resize.
use cdk_rsx_collections::hylix::{Blob, Shared};
use cdk_rsx_engine_hylix::{
    Arena, Block, Codec, Result, Storage, WorkingSetConfig, decode, encode, with_encoded,
    with_storage_read,
};
use cdk_rsx_platform::memory::VecMemory;
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};

pub type Id = (u64, u64);
pub fn id(block: Block) -> Id {
    (block.offset(), block.generation())
}
// These named carriers have a leading Block in their documented Codec. The
// returned token is observation-only: it does not create an owning edge.
pub fn leading_block<T: Codec>(value: &T) -> Block {
    with_encoded(value, |bytes| decode(&bytes[..16]).unwrap())
}
pub fn identity<T: Codec>(value: &T) -> Id {
    id(leading_block(value))
}

#[derive(Default)]
pub struct Ledger {
    live: BTreeMap<Id, u64>,
    last_release: Option<(Block, u64)>,
    allocated: u64,
    freed: u64,
}
impl Ledger {
    fn insert_range(&mut self, b: Block, len: u64) {
        // IDs sort by payload offset first. The two neighbours suffice by
        // induction, including a different generation at the same offset.
        assert!(len > 0);
        let end = b.offset().checked_add(len).unwrap();
        if let Some((&(offset, _), &n)) = self.live.range(..id(b)).next_back() {
            assert!(
                offset.checked_add(n).unwrap() <= b.offset(),
                "overlap with earlier live payload"
            );
        }
        if let Some((&(offset, _), _)) = self.live.range(id(b)..).next() {
            assert!(end <= offset, "overlap with later live payload");
        }
        assert!(self.live.insert(id(b), len).is_none());
    }
    fn add(&mut self, b: Block, len: u64) {
        if !b.is_null() {
            self.insert_range(b, len);
            self.allocated += 1;
        }
    }
    fn remove(&mut self, b: Block) {
        if !b.is_null() {
            let len = self
                .live
                .remove(&id(b))
                .expect("retire exact live generation once");
            self.last_release = Some((b, len));
            self.freed += 1;
        }
    }
    pub fn take_release(&mut self) -> Option<(Block, u64)> {
        self.last_release.take()
    }
    pub fn contains(&self, key: Id) -> bool {
        self.live.contains_key(&key)
    }
    pub fn live_len(&self) -> usize {
        self.live.len()
    }
    pub fn empty(&self) {
        assert!(self.live.is_empty(), "unretired blocks: {:?}", self.live);
        assert_eq!(self.allocated, self.freed);
    }
}
pub struct Counted {
    arena: Option<Arena<VecMemory>>,
    pub ledger: Rc<RefCell<Ledger>>,
    config: WorkingSetConfig,
}
impl Counted {
    pub fn new(config: u8) -> Self {
        let config = WorkingSetConfig {
            // Bit5 selects the large 8..64 KiB segments, including the 64 KiB maximum.
            segment_bytes: (512 << ((config >> 2) & 3)) << if config & 32 != 0 { 4 } else { 0 },
            max_segments: 1 + (config & 3) as usize,
            retain_clean: config & 16 != 0,
        };
        Self {
            arena: Some(Arena::format_with_config(VecMemory::new(), [0x63; 32], config).unwrap()),
            ledger: Rc::default(),
            config,
        }
    }
    fn a(&self) -> &Arena<VecMemory> {
        self.arena.as_ref().unwrap()
    }
    fn a_mut(&mut self) -> &mut Arena<VecMemory> {
        self.arena.as_mut().unwrap()
    }
    pub fn reopen(&mut self) {
        let memory = self.arena.take().unwrap().into_memory();
        self.arena = Some(Arena::open_with_config(memory, [0x63; 32], self.config).unwrap());
    }
}
impl Storage for Counted {
    fn frame_begin(&self, w: bool) -> Result<()> {
        self.a().frame_begin(w)
    }
    fn frame_finish(&mut self) -> Result<()> {
        self.a_mut().frame_finish()
    }
    fn frame_discard(&self) {
        self.a().frame_discard()
    }
    fn allocate(&mut self, n: u64) -> Result<Block> {
        let b = self.a_mut().allocate(n)?;
        self.ledger.borrow_mut().add(b, n);
        Ok(b)
    }
    fn deallocate(&mut self, b: Block) -> Result<()> {
        self.a_mut().deallocate(b)?;
        self.ledger.borrow_mut().remove(b);
        Ok(())
    }
    fn resize(&mut self, b: Block, n: u64) -> Result<Block> {
        let out = self.a_mut().resize(b, n)?;
        let mut l = self.ledger.borrow_mut();
        if out == b && !b.is_null() {
            l.live.remove(&id(b)).expect("resize live token");
            l.insert_range(b, n);
        } else {
            l.remove(b);
            l.add(out, n);
        }
        Ok(out)
    }
    fn len(&self, b: Block) -> Result<u64> {
        self.a().len(b)
    }
    fn read(&self, b: Block, at: u64, out: &mut [u8]) -> Result<()> {
        self.a().read(b, at, out)
    }
    fn write(&mut self, b: Block, at: u64, bytes: &[u8]) -> Result<()> {
        self.a_mut().write(b, at, bytes)
    }
    fn copy_bytes(&mut self, s: Block, sa: u64, t: Block, ta: u64, n: u64) -> Result<()> {
        self.a_mut().copy_bytes(s, sa, t, ta, n)
    }
    fn read_with(
        &self,
        b: Block,
        at: u64,
        n: usize,
        visit: &mut dyn FnMut(&[u8]) -> Result<()>,
    ) -> Result<()> {
        self.a().read_with(b, at, n, visit)
    }
}
// Consumes the sole carrier, then reconstructs it from the persisted encoding.
// Ordinary carrier Drop is inert. This transfers, rather than duplicates, its
// owning edge. Call only without live Read/Edit guards and before arena reopen.
pub fn transfer<T: Codec>(value: T) -> T {
    let bytes = encode(&value);
    drop(value);
    decode(&bytes).unwrap()
}
pub fn pattern(n: usize, seed: u8) -> Vec<u8> {
    (0..n)
        .map(|i| seed.wrapping_add((i as u8).wrapping_mul(17)))
        .collect()
}
#[derive(Clone)]
pub struct Payload {
    pub token: Block,
    pub bytes: Vec<u8>,
}
impl Payload {
    pub fn new(value: &Shared<Blob>, bytes: Vec<u8>) -> Self {
        let token = leading_block(&*value.read());
        assert!(!token.is_null());
        Self { token, bytes }
    }
    pub fn check(&self, value: &Shared<Blob>, refs: usize) {
        assert_eq!(value.strong_count(), refs as u64);
        assert_eq!(leading_block(&*value.read()), self.token);
        assert_eq!(value.read().to_transient(), self.bytes);
    }
    // Check initialized payload bytes of still-unvisited source rows during a
    // consuming transform. A token is only read while the independent ledger
    // says its actual owner is alive; no decoded snapshot is adopted or retired.
    pub fn check_unread(&self) {
        // Payloads here fit this buffer; avoiding an allocation per row matters
        // because this runs for many rows per callback under AddressSanitizer.
        let mut out = [0; 256];
        let out = &mut out[..self.bytes.len()];
        with_storage_read(|s| s.read(self.token, 0, out)).unwrap();
        assert_eq!(*out, self.bytes[..]);
    }
    pub fn retired(&self, l: &Ledger) {
        assert!(!l.contains(id(self.token)));
    }
}
pub fn new_shared(len: u8, seed: u8) -> (Shared<Blob>, Payload) {
    let bytes = pattern(1 + len as usize % 97, seed);
    let owner = Shared::new(Blob::from_slice(&bytes));
    let model = Payload::new(&owner, bytes);
    (owner, model)
}
