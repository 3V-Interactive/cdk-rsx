//! Fixed-capacity retained tracing mechanism. This is not the production Store.
//!
//! A single ordinary Store resource owns the entire initialized image. Internal
//! links are local words, not Store resources. Every collector continuation field
//! is an integer in that image; opening it never reconstructs a Rust Vec/catalog.
use cdk_rsx_store::{
    Codec, Error, FixedCodec, ResourceId, Result, Retained, Storage, StoreRead, StoreWrite,
    binding::{Access, Binding, CollectionAccess, MemoryField, MutAccess},
    codec::{
        ContractHash, ContractId,
        graph::{ContractGraph, ContractNode, ReferenceGraph, ReferenceNode, Shape},
    },
    storage::{MAX_ALLOCATION, mutation, with_storage},
};
use core::{
    marker::PhantomData,
    mem::{align_of, offset_of, size_of},
};

pub const CAPACITY: usize = 512;
pub const PAYLOAD_BYTES: usize = 512;
pub const ROOT_CAPACITY: usize = 64;
const MAGIC: u64 = 0x5452_4143_4541_5231;
const FORMAT: u64 = 1;
const KIND: u32 = 0x5452_4131;
const LIVE: u64 = 1;
const BLACK: u64 = 2;
const RESCAN: u64 = 4;
const DIRTY: u64 = 8;
const IDLE: u64 = 0;
const ROOTS: u64 = 1;
const MARK: u64 = 2;
const SWEEP: u64 = 3;

/// In-image offset/generation word, never standalone admission authority.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LocalId(u64);
impl LocalId {
    pub const NULL: Self = Self(0);
    pub const fn is_null(self) -> bool {
        self.0 == 0
    }
    pub const fn diagnostic_word(self) -> u64 {
        self.0
    }
    /// # Safety
    /// The word was saved from this same arena's trusted graph. It carries no
    /// namespace/authority by itself; typed resolution still checks generation.
    pub const unsafe fn from_saved_word(word: u64) -> Self {
        Self(word)
    }
    fn slot(self) -> usize {
        self.0 as u32 as usize
    }
    fn generation(self) -> u64 {
        self.0 >> 32
    }
}

/// Qualified boundary handle; saved fields contain only LocalId words.
#[derive(Debug, PartialEq, Eq)]
pub struct Handle<T: ?Sized> {
    arena: ResourceId,
    object: LocalId,
    marker: PhantomData<fn() -> T>,
}
impl<T: ?Sized> Copy for Handle<T> {}
impl<T: ?Sized> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}
#[derive(Debug)]
pub struct Root<T: ?Sized> {
    arena: ResourceId,
    index: usize,
    marker: PhantomData<fn() -> T>,
}
impl<T: ?Sized> Copy for Root<T> {}
impl<T: ?Sized> Clone for Root<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: ?Sized> Root<T> {
    pub fn index(self) -> usize {
        self.index
    }
}

/// Trusted infrastructure layout contract, not the finished safe app field API.
///
/// # Safety
/// The catalog ID uniquely identifies this concrete valid-bit representation.
/// All bytes are initialized, with no padding, Drop, pointers or interior
/// mutability. The compiled plan describes every LocalId exactly. Implementers
/// cannot assign the same ID to another representation of equal geometry.
pub unsafe trait Value: Copy + 'static {
    const TYPE_ID: usize;
    unsafe fn write(self, target: *mut u8);
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Word(pub u64);
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Node {
    pub value: u64,
    pub left: LocalId,
    pub right: LocalId,
}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Links(pub [LocalId; 64]);
// SAFETY: complete initialized scalar words, exact unique types/plans below.
unsafe impl Value for Word {
    const TYPE_ID: usize = 0;
    unsafe fn write(self, p: *mut u8) {
        unsafe { p.cast::<Self>().write(self) }
    }
}
unsafe impl Value for Node {
    const TYPE_ID: usize = 1;
    unsafe fn write(self, p: *mut u8) {
        unsafe { p.cast::<Self>().write(self) }
    }
}
unsafe impl Value for Links {
    const TYPE_ID: usize = 2;
    unsafe fn write(self, p: *mut u8) {
        unsafe { p.cast::<Self>().write(self) }
    }
}

// Saved structural bytecode, never a Rust reference/function pointer/type ID.
// kind0=leaf,1=record,2=repeated array; extent=0 means variable length.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Plan {
    representation: ContractId,
    kind: u64,
    extent: u64,
    stride: u64,
    count: u64,
    offsets: [u64; 4],
}
const PLANS: [Plan; 4] = [
    Plan {
        representation: ContractHash::codec("research.trace.Word(u64)", 1, 8, Some(0))
            .child(<u64 as Retained>::ABI)
            .finish(),
        kind: 0,
        extent: 8,
        stride: 0,
        count: 0,
        offsets: [0; 4],
    },
    Plan {
        representation: ContractHash::codec(
            "research.trace.Node(value:u64,left:local,right:local)",
            1,
            24,
            Some(0),
        )
        .child(<u64 as Retained>::ABI)
        .u64(8)
        .u64(16)
        .finish(),
        kind: 1,
        extent: 24,
        stride: 0,
        count: 2,
        offsets: if cfg!(feature = "incompatible-trace") {
            [16, 8, 0, 0]
        } else {
            [8, 16, 0, 0]
        },
    },
    Plan {
        representation: ContractHash::codec("research.trace.Links([LocalId;64])", 1, 512, Some(0))
            .u64(64)
            .u64(8)
            .finish(),
        kind: 2,
        extent: 512,
        stride: 8,
        count: 1,
        offsets: [0; 4],
    },
    Plan {
        representation: ContractHash::codec("research.trace.Blob([u8])", 1, PAYLOAD_BYTES, Some(0))
            .child(<u8 as Retained>::ABI)
            .finish(),
        kind: 0,
        extent: 0,
        stride: 0,
        count: 0,
        offsets: [0; 4],
    },
];
impl Plan {
    fn validate(self, len: usize) -> Result<()> {
        if len > PAYLOAD_BYTES || self.count > 4 || (self.extent != 0 && self.extent != len as u64)
        {
            return Err(Error::Corrupt("trace payload extent"));
        }
        if self.kind == 2 && (self.stride == 0 || !(len as u64).is_multiple_of(self.stride)) {
            return Err(Error::Corrupt("trace array extent"));
        }
        match self.kind {
            0..=2 => Ok(()),
            _ => Err(Error::Corrupt("trace plan opcode")),
        }
    }
    fn next(self, cursor: u64, len: usize) -> Result<Option<usize>> {
        self.validate(len)?;
        let offset = match self.kind {
            0 => return Ok(None),
            1 => {
                if cursor >= self.count {
                    return Ok(None);
                }
                self.offsets[cursor as usize]
            }
            2 => {
                if self.count == 0 {
                    return Ok(None);
                }
                let element = cursor / self.count;
                if element >= len as u64 / self.stride {
                    return Ok(None);
                }
                element * self.stride + self.offsets[(cursor % self.count) as usize]
            }
            _ => return Err(Error::Corrupt("trace plan opcode")),
        };
        if offset.checked_add(8).is_none_or(|end| end > len as u64) {
            return Err(Error::Bounds);
        }
        usize::try_from(offset).map(Some).map_err(|_| Error::Bounds)
    }
}

#[repr(C)]
struct Header {
    magic: u64,
    format: u64,
    contract: ContractId,
    next_generation: u64,
    unused: u64,
    free_head: u64,
    live: u64,
    root_used: u64,
    phase: u64,
    epoch: u64,
    root_cursor: u64,
    sweep_cursor: u64,
    grey_head: u64,
    grey_tail: u64,
    grey_len: u64,
    dirty_head: u64,
    dirty_tail: u64,
    dirty_len: u64,
    active: u64,
    active_cursor: u64,
    allocations: u64,
    freed: u64,
    cycles: u64,
    work_units: u64,
    references: u64,
    rescans: u64,
    dirty_sources: u64,
}
#[repr(C)]
struct Slot {
    generation: u64,
    type_id: u64,
    len: u64,
    epoch: u64,
    flags: u64,
    next_free: u64,
}
#[repr(C)]
struct Image {
    header: Header,
    plans: [Plan; 4],
    roots: [u64; ROOT_CAPACITY],
    slots: [Slot; CAPACITY],
    grey: [u64; CAPACITY],
    dirty: [u64; CAPACITY],
    payloads: [[u64; PAYLOAD_BYTES / 8]; CAPACITY],
}
pub const IMAGE_BYTES: usize = size_of::<Image>();
const _: () = {
    assert!(cfg!(target_endian = "little"));
    assert!(IMAGE_BYTES as u64 <= MAX_ALLOCATION);
    assert!(align_of::<Image>() == 8);
    assert!(size_of::<LocalId>() == 8 && size_of::<Slot>() == 48);
    assert!(offset_of!(Image, payloads).is_multiple_of(8));
};
const fn image_contract() -> ContractId {
    let mut hash =
        ContractHash::codec("research.tracing-arena.image", FORMAT, IMAGE_BYTES, Some(0))
            .u64(CAPACITY as u64)
            .u64(PAYLOAD_BYTES as u64)
            .u64(ROOT_CAPACITY as u64)
            .u64(size_of::<Header>() as u64)
            .u64(size_of::<Slot>() as u64)
            .u64(offset_of!(Image, plans) as u64)
            .u64(offset_of!(Image, roots) as u64)
            .u64(offset_of!(Image, slots) as u64)
            .u64(offset_of!(Image, grey) as u64)
            .u64(offset_of!(Image, dirty) as u64)
            .u64(offset_of!(Image, payloads) as u64);
    // Named offsets freeze semantic metadata layout even for a same-size
    // field reorder; saved collector cursors are never reinterpreted silently.
    let metadata_offsets = [
        offset_of!(Header, magic) as u64,
        offset_of!(Header, format) as u64,
        offset_of!(Header, contract) as u64,
        offset_of!(Header, next_generation) as u64,
        offset_of!(Header, unused) as u64,
        offset_of!(Header, free_head) as u64,
        offset_of!(Header, live) as u64,
        offset_of!(Header, root_used) as u64,
        offset_of!(Header, phase) as u64,
        offset_of!(Header, epoch) as u64,
        offset_of!(Header, root_cursor) as u64,
        offset_of!(Header, sweep_cursor) as u64,
        offset_of!(Header, grey_head) as u64,
        offset_of!(Header, grey_tail) as u64,
        offset_of!(Header, grey_len) as u64,
        offset_of!(Header, dirty_head) as u64,
        offset_of!(Header, dirty_tail) as u64,
        offset_of!(Header, dirty_len) as u64,
        offset_of!(Header, active) as u64,
        offset_of!(Header, active_cursor) as u64,
        offset_of!(Header, allocations) as u64,
        offset_of!(Header, freed) as u64,
        offset_of!(Header, cycles) as u64,
        offset_of!(Header, work_units) as u64,
        offset_of!(Header, references) as u64,
        offset_of!(Header, rescans) as u64,
        offset_of!(Header, dirty_sources) as u64,
        offset_of!(Slot, generation) as u64,
        offset_of!(Slot, type_id) as u64,
        offset_of!(Slot, len) as u64,
        offset_of!(Slot, epoch) as u64,
        offset_of!(Slot, flags) as u64,
        offset_of!(Slot, next_free) as u64,
        offset_of!(Plan, representation) as u64,
        offset_of!(Plan, kind) as u64,
        offset_of!(Plan, extent) as u64,
        offset_of!(Plan, stride) as u64,
        offset_of!(Plan, count) as u64,
        offset_of!(Plan, offsets) as u64,
    ];
    let mut field = 0;
    while field < metadata_offsets.len() {
        hash = hash.u64(metadata_offsets[field]);
        field += 1;
    }
    hash = hash
        .u64(LIVE)
        .u64(BLACK)
        .u64(RESCAN)
        .u64(DIRTY)
        .u64(IDLE)
        .u64(ROOTS)
        .u64(MARK)
        .u64(SWEEP);
    let mut index = 0;
    while index < PLANS.len() {
        let plan = PLANS[index];
        hash = hash
            .child(plan.representation)
            .u64(plan.kind)
            .u64(plan.extent)
            .u64(plan.stride)
            .u64(plan.count);
        let mut field = 0;
        while field < 4 {
            hash = hash.u64(plan.offsets[field]);
            field += 1;
        }
        index += 1;
    }
    hash.finish()
}
const IMAGE_CONTRACT: ContractId = image_contract();
const HANDLE_ABI: ContractId = ContractHash::codec("research.tracing-arena.handle", 1, 32, Some(1))
    .child(IMAGE_CONTRACT)
    .child(cdk_rsx_store::retained::IDENTITY_ABI)
    .finish();

/// Coarse checked module attachment. This is the only Store-owned identity.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArenaHandle(ResourceId);
impl ArenaHandle {
    pub fn new(write: &mut dyn StoreWrite) -> Result<Self> {
        with_storage(write, Storage::Retained, |write| {
            mutation(write, |write| {
                let id = write.create_ranked(KIND, <Self as Codec>::SCHEMA, 0)?;
                let block = write.alloc(id, IMAGE_BYTES as u64)?;
                write.with_retained_block_mut(id, block, &mut |bytes| {
                    let image = image_mut(bytes, false)?;
                    image.header.magic = MAGIC;
                    image.header.format = FORMAT;
                    image.header.contract = IMAGE_CONTRACT;
                    image.header.next_generation = 1;
                    image.plans = PLANS;
                    Ok(())
                })?;
                let mut meta = write.meta(id)?;
                meta.root = Some(block);
                meta.len = IMAGE_BYTES as u64;
                write.set_meta(id, meta)?;
                Ok(Self(id))
            })
        })
    }
    pub fn read<R>(
        self,
        read: &dyn StoreRead,
        run: impl for<'a> FnOnce(&Reader<'a>) -> Result<R>,
    ) -> Result<R> {
        let mut run = Some(run);
        let mut result = None;
        // SAFETY: kind/schema admit this one current initialized Image root.
        unsafe {
            read.with_retained_root(self.0, KIND, <Self as Codec>::SCHEMA, &mut |_, bytes| {
                let image = image_ref(bytes)?;
                result = Some(run.take().expect("one image read")(&Reader {
                    image,
                    arena: self.0,
                })?);
                Ok(())
            })?;
        }
        result.ok_or(Error::Corrupt("missing trace arena root"))
    }
    pub fn command<R>(
        self,
        write: &mut dyn StoreWrite,
        run: impl for<'a> FnOnce(&mut Frame<'a>) -> Result<R>,
    ) -> Result<R> {
        let mut run = Some(run);
        let mut result = None;
        write.with_retained_root_mut(self.0, KIND, <Self as Codec>::SCHEMA, &mut |bytes| {
            let image = image_mut(bytes, true)?;
            result = Some(run.take().expect("one image command")(&mut Frame {
                image,
                arena: self.0,
            })?);
            Ok(())
        })?;
        result.ok_or(Error::Corrupt("missing trace arena root"))
    }
    /// One-time bind/open check; ordinary commands do not rescan the catalog.
    pub fn validate_saved_catalog(self, read: &dyn StoreRead) -> Result<()> {
        self.read(read, |r| {
            if r.image.plans == PLANS {
                Ok(())
            } else {
                Err(Error::SchemaMismatch)
            }
        })
    }
    /// Exclusive safepoint after the domain Frame has ended. Payload/newborn
    /// loans cannot overlap collection, even within the same outer Store Write.
    pub fn start_cycle(self, write: &mut dyn StoreWrite) -> Result<()> {
        self.command(write, |frame| frame.image.start())
    }
    pub fn collect(self, write: &mut dyn StoreWrite, budget: usize) -> Result<usize> {
        self.command(write, |frame| frame.image.step(budget))
    }
}

fn prefix(bytes: &[u8]) -> Result<()> {
    if bytes.len() != IMAGE_BYTES {
        return Err(Error::Corrupt("trace arena image extent"));
    }
    if u64::from_le_bytes(bytes[0..8].try_into().unwrap()) != MAGIC
        || u64::from_le_bytes(bytes[8..16].try_into().unwrap()) != FORMAT
        || bytes[16..48] != IMAGE_CONTRACT
    {
        return Err(Error::SchemaMismatch);
    }
    Ok(())
}
fn image_ref(bytes: &[u8]) -> Result<&Image> {
    prefix(bytes)?;
    if !(bytes.as_ptr() as usize).is_multiple_of(align_of::<Image>()) {
        return Err(Error::Corrupt("trace arena alignment"));
    }
    // SAFETY: exact extent/alignment, all fields contain only initialized integer
    // words/byte arrays. Schema was admitted before any payload interpretation.
    Ok(unsafe { &*bytes.as_ptr().cast::<Image>() })
}
fn image_mut(bytes: &mut [u8], initialized: bool) -> Result<&mut Image> {
    if initialized {
        prefix(bytes)?;
    }
    if bytes.len() != IMAGE_BYTES || !(bytes.as_ptr() as usize).is_multiple_of(align_of::<Image>())
    {
        return Err(Error::Corrupt("trace arena image extent/alignment"));
    }
    // SAFETY: Store alloc supplies the zero-initialized complete extent initially;
    // all metadata representations are integers, and this borrow is exclusive.
    Ok(unsafe { &mut *bytes.as_mut_ptr().cast::<Image>() })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snapshot {
    pub phase: u64,
    pub epoch: u64,
    pub live: u64,
    pub roots: u64,
    pub allocated_slots: u64,
    pub allocations: u64,
    pub freed: u64,
    pub cycles: u64,
    pub work_units: u64,
    pub references: u64,
    pub rescans: u64,
    pub dirty_sources: u64,
    pub grey: u64,
    pub dirty: u64,
    pub active: bool,
    pub active_cursor: u64,
    pub root_cursor: u64,
    pub sweep_cursor: u64,
}
impl Snapshot {
    pub fn idle(self) -> bool {
        self.phase == IDLE
    }
}
impl Image {
    fn snapshot(&self) -> Snapshot {
        let h = &self.header;
        Snapshot {
            phase: h.phase,
            epoch: h.epoch,
            live: h.live,
            roots: h.root_used,
            allocated_slots: h.unused,
            allocations: h.allocations,
            freed: h.freed,
            cycles: h.cycles,
            work_units: h.work_units,
            references: h.references,
            rescans: h.rescans,
            dirty_sources: h.dirty_sources,
            grey: h.grey_len,
            dirty: h.dirty_len,
            active: h.active != 0,
            active_cursor: h.active_cursor,
            root_cursor: h.root_cursor,
            sweep_cursor: h.sweep_cursor,
        }
    }
    fn slot(&self, id: LocalId) -> Result<&Slot> {
        let slot = self.slots.get(id.slot()).ok_or(Error::StaleHandle)?;
        if id.is_null() || slot.flags & LIVE == 0 || slot.generation != id.generation() {
            return Err(Error::StaleHandle);
        }
        Ok(slot)
    }
    fn typed<T: Value>(&self, id: LocalId) -> Result<()> {
        let slot = self.slot(id)?;
        if slot.type_id != T::TYPE_ID as u64 || slot.len != size_of::<T>() as u64 {
            return Err(Error::SchemaMismatch);
        }
        if size_of::<T>() > PAYLOAD_BYTES || align_of::<T>() > 8 {
            return Err(Error::InvalidInput("trace typed extent/alignment"));
        }
        Ok(())
    }
    fn dirty(&mut self, id: LocalId) -> Result<()> {
        if self.header.phase == IDLE || self.slot(id)?.flags & DIRTY != 0 {
            return Ok(());
        }
        if self.header.dirty_len >= CAPACITY as u64 {
            return Err(Error::Corrupt("trace dirty capacity invariant"));
        }
        self.dirty[self.header.dirty_tail as usize] = id.0;
        self.header.dirty_tail = (self.header.dirty_tail + 1) % CAPACITY as u64;
        self.header.dirty_len += 1;
        self.slots[id.slot()].flags |= DIRTY;
        Ok(())
    }
    fn allocate(&mut self, type_id: usize, len: usize) -> Result<LocalId> {
        self.plans
            .get(type_id)
            .ok_or(Error::SchemaMismatch)?
            .validate(len)?;
        let generation = self.header.next_generation;
        if generation == 0 || generation > u32::MAX as u64 {
            return Err(Error::Capacity);
        }
        let slot = if self.header.free_head != 0 {
            let slot = self.header.free_head as usize - 1;
            self.header.free_head = self.slots[slot].next_free;
            slot
        } else {
            let slot = self.header.unused as usize;
            if slot >= CAPACITY {
                return Err(Error::Capacity);
            }
            self.header.unused += 1;
            slot
        };
        let id = LocalId((generation << 32) | slot as u64);
        self.header.next_generation += 1;
        self.slots[slot] = Slot {
            generation,
            type_id: type_id as u64,
            len: len as u64,
            epoch: 0,
            flags: LIVE,
            next_free: 0,
        };
        self.header.live += 1;
        self.header.allocations += 1;
        self.dirty(id)?;
        Ok(id)
    }
    fn shade(&mut self, id: LocalId, mutation: bool) -> Result<()> {
        if id.is_null() {
            return Ok(());
        }
        let slot = self.slot(id)?;
        if slot.epoch != self.header.epoch || (mutation && slot.flags & BLACK != 0) {
            if self.header.grey_len >= CAPACITY as u64 {
                return Err(Error::Corrupt("trace grey capacity invariant"));
            }
            self.grey[self.header.grey_tail as usize] = id.0;
            self.header.grey_tail = (self.header.grey_tail + 1) % CAPACITY as u64;
            self.header.grey_len += 1;
            let slot = &mut self.slots[id.slot()];
            slot.epoch = self.header.epoch;
            slot.flags &= !(BLACK | RESCAN);
        } else if mutation {
            self.slots[id.slot()].flags |= RESCAN;
        }
        Ok(())
    }
    fn start(&mut self) -> Result<()> {
        if self.header.phase != IDLE {
            return Err(Error::InvalidInput("trace cycle already active"));
        }
        self.header.epoch = self.header.epoch.checked_add(1).ok_or(Error::Capacity)?;
        self.header.phase = ROOTS;
        self.header.root_cursor = 0;
        self.header.sweep_cursor = 0;
        self.header.grey_head = 0;
        self.header.grey_tail = 0;
        self.header.grey_len = 0;
        self.header.active = 0;
        self.header.active_cursor = 0;
        Ok(())
    }
    fn step(&mut self, budget: usize) -> Result<usize> {
        let mut spent = 0;
        while self.header.phase != IDLE && spent < budget {
            if self.header.dirty_len > 0 {
                let id = LocalId(self.dirty[self.header.dirty_head as usize]);
                self.header.dirty_head = (self.header.dirty_head + 1) % CAPACITY as u64;
                self.header.dirty_len -= 1;
                if self.slot(id).is_ok() {
                    self.slots[id.slot()].flags &= !DIRTY;
                    self.shade(id, true)?;
                    if self.header.phase == SWEEP {
                        self.header.phase = MARK;
                    }
                }
                self.header.dirty_sources += 1;
                spent += 1;
                continue;
            }
            match self.header.phase {
                ROOTS => {
                    if self.header.root_cursor < self.header.root_used {
                        let id = LocalId(self.roots[self.header.root_cursor as usize]);
                        self.shade(id, false)?;
                        self.header.root_cursor += 1;
                        spent += 1;
                    } else {
                        self.header.phase = MARK;
                    }
                }
                MARK => {
                    if self.header.active != 0 {
                        let id = LocalId(self.header.active);
                        let slot = self.slot(id)?;
                        let plan = *self
                            .plans
                            .get(slot.type_id as usize)
                            .ok_or(Error::SchemaMismatch)?;
                        if let Some(offset) =
                            plan.next(self.header.active_cursor, slot.len as usize)?
                        {
                            // SAFETY: descriptor proves a complete initialized
                            // local word inside this live nonmoving payload.
                            let child = unsafe {
                                self.payloads[id.slot()]
                                    .as_ptr()
                                    .cast::<u8>()
                                    .add(offset)
                                    .cast::<LocalId>()
                                    .read_unaligned()
                            };
                            self.shade(child, false)?;
                            self.header.active_cursor += 1;
                            self.header.references += 1;
                        } else if slot.flags & RESCAN != 0 {
                            self.slots[id.slot()].flags &= !RESCAN;
                            self.header.active_cursor = 0;
                            self.header.rescans += 1;
                        } else {
                            self.slots[id.slot()].flags |= BLACK;
                            self.header.active = 0;
                            self.header.active_cursor = 0;
                        }
                        spent += 1;
                    } else if self.header.grey_len > 0 {
                        let id = LocalId(self.grey[self.header.grey_head as usize]);
                        self.header.grey_head = (self.header.grey_head + 1) % CAPACITY as u64;
                        self.header.grey_len -= 1;
                        let slot = self.slot(id)?;
                        if slot.epoch == self.header.epoch && slot.flags & BLACK == 0 {
                            self.header.active = id.0;
                            self.header.active_cursor = 0;
                        }
                        spent += 1;
                    } else {
                        self.header.phase = SWEEP;
                    }
                }
                SWEEP => {
                    if self.header.sweep_cursor < self.header.unused {
                        let index = self.header.sweep_cursor as usize;
                        let slot = &mut self.slots[index];
                        if slot.flags & LIVE != 0 && slot.epoch != self.header.epoch {
                            slot.flags = 0;
                            slot.next_free = self.header.free_head;
                            self.header.free_head = index as u64 + 1;
                            self.header.live -= 1;
                            self.header.freed += 1;
                        }
                        self.header.sweep_cursor += 1;
                        spent += 1;
                    } else {
                        self.header.phase = IDLE;
                        self.header.cycles += 1;
                        spent += 1;
                    }
                }
                _ => return Err(Error::Corrupt("trace collector phase")),
            }
        }
        self.header.work_units += spent as u64;
        Ok(spent)
    }
}

pub struct Reader<'a> {
    image: &'a Image,
    arena: ResourceId,
}
pub struct Frame<'a> {
    image: &'a mut Image,
    arena: ResourceId,
}
impl<'a> Reader<'a> {
    fn admit<T: ?Sized>(&self, handle: Handle<T>) -> Result<LocalId> {
        if handle.arena != self.arena {
            return Err(Error::WrongOwner);
        }
        self.image.slot(handle.object)?;
        Ok(handle.object)
    }
    pub fn snapshot(&self) -> Snapshot {
        self.image.snapshot()
    }
    /// Pure diagnostic membership test, not dereference authority.
    pub fn is_allocated_word(&self, word: u64) -> bool {
        self.image.slot(LocalId(word)).is_ok()
    }
    /// Diagnostic only: includes cold/free metadata and payload capacity.
    /// Ordinary commands and collector steps never perform this scan.
    pub fn audit_digest(&self) -> u64 {
        // SAFETY: Store initially zeroes this whole image. All later writes
        // preserve initialized byte extents, including free/slack payload bytes.
        let bytes = unsafe {
            core::slice::from_raw_parts((self.image as *const Image).cast::<u8>(), IMAGE_BYTES)
        };
        bytes.iter().fold(0xcbf29ce484222325u64, |hash, byte| {
            (hash ^ u64::from(*byte)).wrapping_mul(0x100000001b3)
        })
    }
    pub fn root_at<T: ?Sized>(&self, index: usize) -> Result<Option<Handle<T>>> {
        self.root(Root {
            arena: self.arena,
            index,
            marker: PhantomData,
        })
    }
    /// No stored borrow can outlive its scoped read, including across await.
    /// ```compile_fail
    /// use tracing_arena_experiment::durable::{Reader,Handle,Word};
    /// fn escape<'a>(r: &'a Reader<'_>, h: Handle<Word>) -> cdk_rsx_store::Result<&'a Word> {
    ///     r.with(h, |word| word)
    /// }
    /// ```
    pub fn with<T: Value, R>(
        &self,
        handle: Handle<T>,
        run: impl for<'loan> FnOnce(&'loan T) -> R,
    ) -> Result<R> {
        let id = self.admit(handle)?;
        self.image.typed::<T>(id)?;
        // SAFETY: Value supplies validity and exact alignment; immutable image
        // loan excludes mutation/collection and the callback cannot escape.
        Ok(run(unsafe {
            &*self.image.payloads[id.slot()].as_ptr().cast::<T>()
        }))
    }
    pub fn with_blob<R>(
        &self,
        handle: Handle<[u8]>,
        run: impl for<'loan> FnOnce(&'loan [u8]) -> R,
    ) -> Result<R> {
        let id = self.admit(handle)?;
        let slot = self.image.slot(id)?;
        if slot.type_id != 3 {
            return Err(Error::SchemaMismatch);
        }
        Ok(run(unsafe {
            core::slice::from_raw_parts(
                self.image.payloads[id.slot()].as_ptr().cast(),
                slot.len as usize,
            )
        }))
    }
    pub fn root<T: ?Sized>(&self, root: Root<T>) -> Result<Option<Handle<T>>> {
        if root.arena != self.arena {
            return Err(Error::WrongOwner);
        }
        if root.index >= self.image.header.root_used as usize {
            return Err(Error::Bounds);
        }
        let object = LocalId(self.image.roots[root.index]);
        if object.is_null() {
            return Ok(None);
        }
        self.image.slot(object)?;
        Ok(Some(Handle {
            arena: self.arena,
            object,
            marker: PhantomData,
        }))
    }
    /// Resolve only a local word read from this arena's current trusted graph.
    /// # Safety
    /// Caller proves same-arena provenance; a naked word carries no namespace.
    pub unsafe fn resolve<T: Value>(&self, object: LocalId) -> Result<Handle<T>> {
        self.image.typed::<T>(object)?;
        Ok(Handle {
            arena: self.arena,
            object,
            marker: PhantomData,
        })
    }
}
impl<'a> Frame<'a> {
    pub fn reader(&self) -> Reader<'_> {
        Reader {
            image: self.image,
            arena: self.arena,
        }
    }
    pub fn snapshot(&self) -> Snapshot {
        self.image.snapshot()
    }
    pub fn link<T: ?Sized>(&self, handle: Handle<T>) -> Result<LocalId> {
        self.reader().admit(handle)
    }
    pub fn with<T: Value, R>(
        &self,
        handle: Handle<T>,
        run: impl for<'loan> FnOnce(&'loan T) -> R,
    ) -> Result<R> {
        self.reader().with(handle, run)
    }
    pub fn root<T: ?Sized>(&self, root: Root<T>) -> Result<Option<Handle<T>>> {
        self.reader().root(root)
    }
    pub fn root_at<T: ?Sized>(&self, index: usize) -> Result<Option<Handle<T>>> {
        self.reader().root_at(index)
    }
    /// # Safety
    /// Value and all embedded links belong to this admitted arena and initialize
    /// its exact catalog type. No per-edge ownership accounting is performed.
    pub unsafe fn allocate<T: Value>(&mut self, value: T) -> Result<Handle<T>> {
        if align_of::<T>() > 8 {
            return Err(Error::InvalidInput("trace value alignment"));
        }
        let object = self.image.allocate(T::TYPE_ID, size_of::<T>())?;
        // SAFETY: trusted type and initialized extent; no collection can run
        // until this publication finishes. IC traps roll back the whole command.
        unsafe { value.write(self.image.payloads[object.slot()].as_mut_ptr().cast()) };
        Ok(Handle {
            arena: self.arena,
            object,
            marker: PhantomData,
        })
    }
    pub fn allocate_word(&mut self, value: u64) -> Result<Handle<Word>> {
        unsafe { self.allocate(Word(value)) }
    }
    pub fn allocate_blob(&mut self, bytes: &[u8]) -> Result<Handle<[u8]>> {
        let object = self.image.allocate(3, bytes.len())?;
        unsafe {
            self.image.payloads[object.slot()]
                .as_mut_ptr()
                .cast::<u8>()
                .copy_from_nonoverlapping(bytes.as_ptr(), bytes.len())
        };
        Ok(Handle {
            arena: self.arena,
            object,
            marker: PhantomData,
        })
    }
    /// # Safety
    /// Preserve all embedded link provenance/validity and the Value contract.
    pub unsafe fn edit<T: Value, R>(
        &mut self,
        handle: Handle<T>,
        run: impl for<'loan> FnOnce(&'loan mut T) -> R,
    ) -> Result<R> {
        let id = self.link(handle)?;
        self.image.typed::<T>(id)?;
        self.image.dirty(id)?;
        Ok(run(unsafe {
            &mut *self.image.payloads[id.slot()].as_mut_ptr().cast::<T>()
        }))
    }
    pub fn add_root<T: ?Sized>(&mut self, handle: Handle<T>) -> Result<Root<T>> {
        let id = self.link(handle)?;
        let index = self.image.header.root_used as usize;
        if index >= ROOT_CAPACITY {
            return Err(Error::Capacity);
        }
        self.image.dirty(id)?;
        self.image.roots[index] = id.0;
        self.image.header.root_used += 1;
        Ok(Root {
            arena: self.arena,
            index,
            marker: PhantomData,
        })
    }
    pub fn set_root<T: ?Sized>(&mut self, root: Root<T>, value: Option<Handle<T>>) -> Result<()> {
        if root.arena != self.arena {
            return Err(Error::WrongOwner);
        }
        if root.index >= self.image.header.root_used as usize {
            return Err(Error::Bounds);
        }
        let id = match value {
            Some(handle) => self.link(handle)?,
            None => LocalId::NULL,
        };
        if !id.is_null() {
            self.image.dirty(id)?;
        }
        self.image.roots[root.index] = id.0;
        Ok(())
    }
    pub fn clear_roots(&mut self) {
        let count = self.image.header.root_used as usize;
        self.image.roots[..count].fill(0);
    }
    pub fn set_root_at<T: ?Sized>(&mut self, index: usize, value: Option<Handle<T>>) -> Result<()> {
        self.set_root(
            Root {
                arena: self.arena,
                index,
                marker: PhantomData,
            },
            value,
        )
    }
}

// SAFETY: the coarse handle has exactly one Store owning edge. Internal local
// words are private integer payload, never exported Store ResourceIds.
unsafe impl Retained for ArenaHandle {
    const ABI: ContractId = HANDLE_ABI;
    const REFERENCE_GRAPH: ReferenceGraph = ReferenceGraph::new(&ReferenceNode {
        anchor: None,
        edges: Some(1),
        children: &[],
    });
    unsafe fn write(self, target: *mut u8) {
        unsafe { target.cast::<ResourceId>().write_unaligned(self.0) }
    }
    fn visit_references(&self, visit: &mut dyn FnMut(ResourceId)) {
        visit(self.0)
    }
    fn same_references(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl Codec for ArenaHandle {
    const SCHEMA: u64 = cdk_rsx_store::codec::schema_from_contract(<Self as Codec>::CONTRACT);
    const CONTRACT: ContractId = <Self as Codec>::GRAPH.contract();
    const OBJECT_CONTRACT: ContractId = <Self as Codec>::GRAPH.object_contract();
    const REFERENCE_DEPTH: Option<u32> = <Self as Retained>::REFERENCE_DEPTH;
    const GRAPH: ContractGraph = ContractGraph::new(&ContractNode {
        anchor: None,
        value: Shape {
            local: HANDLE_ABI,
            children: &[],
        },
        object: Shape {
            local: HANDLE_ABI,
            children: &[],
        },
    });
    const REFERENCE_GRAPH: ReferenceGraph = <Self as Retained>::REFERENCE_GRAPH;
    const MAX_SIZE: usize = ResourceId::ENCODED_SIZE;
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const OBJECT_ALIGN: usize = <ResourceId as Codec>::OBJECT_ALIGN;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        ResourceId::decode(bytes).map(Self)
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_object(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        ResourceId::decode_object(bytes).map(Self)
    }
    fn visit_references(&self, visit: &mut dyn FnMut(ResourceId)) {
        visit(self.0)
    }
}
impl FixedCodec for ArenaHandle {
    const SIZE: usize = ResourceId::ENCODED_SIZE;
}

pub struct ArenaView<A: Access> {
    scope: CollectionAccess<ArenaHandle, A>,
}
impl MemoryField for ArenaHandle {
    type Projection<A: Access> = ArenaView<A>;
    fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
        ArenaView {
            scope: CollectionAccess::new(self, access),
        }
    }
}
impl Binding for ArenaHandle {
    type View<'a, A: Access> = ArenaView<A>;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        (*self).into_projection(access)
    }
}
impl<A: Access> ArenaView<A> {
    pub fn read<R>(&self, run: impl for<'a> FnOnce(&Reader<'a>) -> Result<R>) -> Result<R> {
        self.scope.read(|r| self.scope.handle().read(r, run))
    }
}
impl<A: MutAccess> ArenaView<A> {
    pub fn command<R>(&self, run: impl for<'a> FnOnce(&mut Frame<'a>) -> Result<R>) -> Result<R> {
        self.scope.write(|w| self.scope.handle().command(w, run))
    }
    pub fn start_cycle(&self) -> Result<()> {
        self.scope.write(|w| self.scope.handle().start_cycle(w))
    }
    pub fn collect(&self, budget: usize) -> Result<usize> {
        self.scope.write(|w| self.scope.handle().collect(w, budget))
    }
}
