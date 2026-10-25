//! Experimental compiled little-endian layout. Public identities are checked;
//! private links belong to one sequence and are not exposed as object handles.
//! No Rust object layout is persisted. No graph or upgrade implementation.
use core::marker::PhantomData;
const OBJECTS: usize = 1024;
const CHUNKS: usize = 4096;
const HEADER: usize = 64;
const OBJECT_BYTES: usize = 64;
const CHUNK_BASE: usize = HEADER + OBJECTS * OBJECT_BYTES;
const CHUNK_BYTES: usize = 16 + 32 * 8;
pub const BYTES: usize = CHUNK_BASE + CHUNKS * CHUNK_BYTES;
const CELL: u64 = 1;
const SEQUENCE: u64 = 2;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Handle { slot: u64, generation: u64 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CellHandle(Handle);
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SequenceHandle(Handle);
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Error { Bounds, Stale, Kind, Capacity }
/// Exclusive capability over a fixed physical range. Constructed only by host.
pub struct Heap { base: *mut u8 }
impl Heap {
    /// Caller owns BYTES aligned bytes exclusively for this Heap's lifetime.
    /// Before access, bytes must contain this exact trusted layout, or the caller
    /// must invoke initialize with no extant handles. Different heaps are not
    /// supported by this one-arena experiment; handles have no arena namespace.
    pub unsafe fn from_range(base: *mut u8, length: usize) -> Self {
        assert!(length >= BYTES && (base as usize).is_multiple_of(8));
        Self { base }
    }
    fn read(&self, offset: usize) -> u64 {
        debug_assert!(offset + 8 <= BYTES && offset.is_multiple_of(8));
        // Volatile deliberately keeps repeated scalar accesses in the benchmark.
        u64::from_le(unsafe { self.base.add(offset).cast::<u64>().read_volatile() })
    }
    fn write(&mut self, offset: usize, value: u64) {
        debug_assert!(offset + 8 <= BYTES && offset.is_multiple_of(8));
        unsafe { self.base.add(offset).cast::<u64>().write_volatile(value.to_le()) }
    }
    /// Fresh installation only; no issued handles may exist or be used afterward.
    pub unsafe fn initialize(&mut self) { for i in (0..HEADER).step_by(8) { self.write(i, 0); } }
    fn object(slot: u64) -> usize { HEADER + slot as usize * OBJECT_BYTES }
    fn chunk(slot: u64) -> usize { CHUNK_BASE + (slot as usize - 1) * CHUNK_BYTES }
    fn allocate(&mut self, kind: u64) -> Result<Handle, Error> {
        let free = self.read(8);
        let slot = if free != 0 { let slot = free - 1; self.write(8, self.read(Self::object(slot) + 24)); slot }
            else { let n = self.read(0); if n >= OBJECTS as u64 { return Err(Error::Capacity); } self.write(0, n + 1); n };
        let generation = self.read(16).checked_add(1).ok_or(Error::Capacity)?;
        self.write(16, generation);
        let at = Self::object(slot);
        self.write(at, generation); self.write(at + 8, kind);
        // One fixed owner in this probe; owner matching remains a real boundary check.
        self.write(at + 16, 1);
        for i in (24..OBJECT_BYTES).step_by(8) { self.write(at + i, 0); }
        Ok(Handle { slot, generation })
    }
    fn admit(&self, handle: Handle, kind: u64) -> Result<usize, Error> {
        if handle.slot >= self.read(0) || handle.slot >= OBJECTS as u64 { return Err(Error::Bounds); }
        let at = Self::object(handle.slot);
        if handle.generation == 0 || self.read(at) != handle.generation || self.read(at + 16) != 1 { return Err(Error::Stale); }
        if self.read(at + 8) != kind { return Err(Error::Kind); }
        Ok(at)
    }
    pub fn cell(&mut self, value: u64) -> Result<CellHandle, Error> {
        let h = self.allocate(CELL)?; self.write(Self::object(h.slot) + 24, value); Ok(CellHandle(h))
    }
    pub fn sequence(&mut self) -> Result<SequenceHandle, Error> { Ok(SequenceHandle(self.allocate(SEQUENCE)?)) }
    pub fn read_cell(&self, h: CellHandle) -> Result<ReadCell<'_>, Error> {
        let at = self.admit(h.0, CELL)?; Ok(ReadCell { heap: self, at })
    }
    pub fn edit_cell(&mut self, h: CellHandle) -> Result<WriteCell<'_>, Error> {
        let at = self.admit(h.0, CELL)?; Ok(WriteCell { heap: self, at })
    }
    pub fn edit_sequence(&mut self, h: SequenceHandle) -> Result<Sequence<'_>, Error> {
        let at = self.admit(h.0, SEQUENCE)?; Ok(Sequence { heap: self, at, marker: PhantomData })
    }
    pub fn retire_cell(&mut self, h: CellHandle) -> Result<(), Error> {
        let at = self.admit(h.0, CELL)?;
        self.write(at + 8, 0); self.write(at, 0);
        self.write(at + 24, self.read(8)); self.write(8, h.0.slot + 1); Ok(())
    }
    fn new_chunk(&mut self) -> Result<u64, Error> {
        let free = self.read(32);
        let slot = if free != 0 { self.write(32, self.read(Self::chunk(free))); self.write(40, self.read(40) + 1); free }
            else { let n = self.read(24); if n >= CHUNKS as u64 { return Err(Error::Capacity); } self.write(24, n + 1); n + 1 };
        let at = Self::chunk(slot); self.write(at, 0); self.write(at + 8, 0); Ok(slot)
    }
    fn free_chunk(&mut self, slot: u64) { self.write(Self::chunk(slot), self.read(32)); self.write(32, slot); }
    pub fn stats(&self) -> [u64; 3] { [self.read(0), self.read(24), self.read(40)] }
}
pub struct ReadCell<'a> { heap: &'a Heap, at: usize }
impl ReadCell<'_> { pub fn get(&self) -> u64 { self.heap.read(self.at + 24) } }
pub struct WriteCell<'a> { heap: &'a mut Heap, at: usize }
impl WriteCell<'_> { pub fn set(&mut self, value: u64) { self.heap.write(self.at + 24, value); } }
pub struct Sequence<'a> { heap: &'a mut Heap, at: usize, marker: PhantomData<&'a mut ()> }
impl Sequence<'_> {
    pub fn len(&self) -> u64 { self.heap.read(self.at + 48) }
    pub fn back(&self) -> Option<u64> {
        let len = self.len(); if len == 0 { return None; }
        let tail = self.heap.read(self.at + 32); let end = self.heap.read(self.at + 40);
        Some(self.heap.read(Heap::chunk(tail) + 16 + (end as usize - 1) * 8))
    }
    pub fn push(&mut self, value: u64) -> Result<(), Error> {
        let mut tail = self.heap.read(self.at + 32); let mut end = self.heap.read(self.at + 40);
        if tail == 0 || end == 32 {
            let next = self.heap.new_chunk()?;
            if tail != 0 { self.heap.write(Heap::chunk(tail) + 8, next); self.heap.write(Heap::chunk(next), tail); }
            else { self.heap.write(self.at + 24, next); }
            tail = next; end = 0; self.heap.write(self.at + 32, tail);
        }
        self.heap.write(Heap::chunk(tail) + 16 + end as usize * 8, value);
        self.heap.write(self.at + 40, end + 1); self.heap.write(self.at + 48, self.len() + 1); Ok(())
    }
    pub fn pop(&mut self) -> Option<u64> {
        let result = self.back()?;
        let tail = self.heap.read(self.at + 32); let end = self.heap.read(self.at + 40) - 1;
        let len = self.len() - 1;
        self.heap.write(self.at + 48, len);
        if end == 0 {
            let prev = self.heap.read(Heap::chunk(tail)); self.heap.free_chunk(tail);
            self.heap.write(self.at + 32, prev);
            if prev != 0 { self.heap.write(Heap::chunk(prev) + 8, 0); self.heap.write(self.at + 40, 32); }
            else { self.heap.write(self.at + 24, 0); self.heap.write(self.at + 40, 0); }
        } else { self.heap.write(self.at + 40, end); }
        Some(result)
    }
    pub fn verify(&self) -> bool {
        let mut chunk = self.heap.read(self.at + 24); let mut previous = 0; let mut n = 0;
        while chunk != 0 {
            if chunk > self.heap.read(24) || self.heap.read(Heap::chunk(chunk)) != previous { return false; }
            let slots = if chunk == self.heap.read(self.at + 32) { self.heap.read(self.at + 40) } else { 32 };
            for i in 0..slots { if self.heap.read(Heap::chunk(chunk) + 16 + i as usize * 8) != n { return false; } n += 1; }
            previous = chunk; chunk = self.heap.read(Heap::chunk(chunk) + 8);
            if n > self.len() { return false; }
        }
        n == self.len()
    }
}
#[cfg(test)] mod tests {
    use super::*;
    fn memory() -> Vec<u64> { vec![0; BYTES.div_ceil(8)] }
    #[test] fn stale_generation_bounds_and_kind() {
        let mut b = memory(); let mut heap = unsafe { Heap::from_range(b.as_mut_ptr().cast(), b.len() * 8) }; unsafe { heap.initialize(); }
        let a = heap.cell(7).unwrap(); heap.retire_cell(a).unwrap(); let c = heap.cell(9).unwrap();
        assert_eq!(a.0.slot, c.0.slot); assert_ne!(a.0.generation, c.0.generation);
        assert!(matches!(heap.read_cell(a), Err(Error::Stale)));
        let bad = CellHandle(Handle { slot: u64::MAX, generation: 1 }); assert!(matches!(heap.read_cell(bad), Err(Error::Bounds)));
        let q = heap.sequence().unwrap(); assert!(matches!(heap.read_cell(CellHandle(q.0)), Err(Error::Kind)));
        assert_eq!(heap.read_cell(c).unwrap().get(), 9);
    }
    #[test] fn chunk_reuse_and_full_content() {
        let mut b = memory(); let mut heap = unsafe { Heap::from_range(b.as_mut_ptr().cast(), b.len() * 8) }; unsafe { heap.initialize(); }
        let q = heap.sequence().unwrap();
        { let mut v = heap.edit_sequence(q).unwrap(); for i in 0..10001 { v.push(i).unwrap(); } assert!(v.verify()); }
        let before = heap.stats();
        for _ in 0..20 { let mut v = heap.edit_sequence(q).unwrap(); for i in (0..10001).rev() { assert_eq!(v.pop(), Some(i)); } assert_eq!(v.pop(), None); for i in 0..10001 { v.push(i).unwrap(); } assert!(v.verify()); }
        assert_eq!(heap.stats()[1], before[1]); assert_eq!(heap.stats()[2], 20 * before[1]);
    }
    #[test] fn fixed_scalar_scope() {
        let mut b = memory(); let mut heap = unsafe { Heap::from_range(b.as_mut_ptr().cast(), b.len() * 8) }; unsafe { heap.initialize(); }
        let c = heap.cell(1).unwrap(); { let mut view = heap.edit_cell(c).unwrap(); for i in 0..1024 { view.set(i); } }
        assert_eq!(heap.read_cell(c).unwrap().get(), 1023);
    }
}
