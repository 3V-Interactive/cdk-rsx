//! Native-only packed storage and scoped typed access for the tracing experiment.
//!
//! This is not a saved Store format. Native process-global nonces prevent
//! cross-arena identity collisions in this executable; persistent namespace,
//! KEEP, stable64 backing and checked root conversion remain unimplemented.
use crate::trace::{Layout as TraceLayout, TypeDescriptor, TypeId};
use std::{
    alloc::{Layout, alloc_zeroed, dealloc},
    collections::VecDeque,
    marker::PhantomData,
    ptr::NonNull,
    sync::atomic::{AtomicU64, Ordering},
};

pub type Result<T> = std::result::Result<T, Error>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Stale,
    ForeignArena,
    ForeignModule,
    DetachedModule,
    WrongType,
    Bounds,
    InvalidLayout,
    Capacity,
    Corrupt(&'static str),
}

static NEXT_ARENA: AtomicU64 = AtomicU64::new(1);
static NEXT_GENERATION: AtomicU64 = AtomicU64::new(1);
const SEGMENT_BYTES: usize = 64 * 1024;
const SEGMENT_ALIGN: usize = 64;
const LIVE: u32 = 1;
const BLACK: u32 = 2;
const RESCAN: u32 = 4;
const DIRTY: u32 = 8;

/// A local object word. It is not an application access capability.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ObjectId(u64);

impl ObjectId {
    pub const NULL: Self = Self(0);
    pub const fn is_null(self) -> bool {
        self.0 == 0
    }
    fn new(slot: usize) -> Result<Self> {
        let slot = u32::try_from(slot).map_err(|_| Error::Capacity)?;
        let generation = NEXT_GENERATION
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                (n <= u64::from(u32::MAX)).then_some(n + 1)
            })
            .map_err(|_| Error::Capacity)?;
        Ok(Self((generation << 32) | u64::from(slot)))
    }
    fn slot(self) -> usize {
        self.0 as u32 as usize
    }
    fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }
}

/// Qualified coarse authority cached by an opaque service binding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModuleHandle {
    arena: u64,
    slot: u32,
}

/// One explicit persistent attachment of a coarse module anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ModuleAttachment {
    module: ModuleHandle,
    slot: usize,
}

/// Qualified boundary handle. Persistent private fields use ObjectId instead.
#[derive(Debug, PartialEq, Eq)]
pub struct Handle<T: ?Sized> {
    arena: u64,
    module: u32,
    object: ObjectId,
    marker: PhantomData<fn() -> T>,
}
impl<T: ?Sized> Copy for Handle<T> {}
impl<T: ?Sized> Clone for Handle<T> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Typed root slot attached to one module. It is not a Rust root-path closure.
#[derive(Debug)]
pub struct Root<T: ?Sized> {
    module: ModuleHandle,
    slot: usize,
    marker: PhantomData<fn() -> T>,
}
impl<T: ?Sized> Copy for Root<T> {}
impl<T: ?Sized> Clone for Root<T> {
    fn clone(&self) -> Self {
        *self
    }
}

/// Trusted direct-layout contract used only by this mechanism experiment.
///
/// # Safety
/// Self has no allocator pointers, interior mutability, Drop behavior or
/// uninitialized padding, including after arbitrary safe field mutation. Its
/// registered descriptor matches its size/alignment and every ObjectId field.
/// TYPE_ID uniquely identifies this concrete Rust representation and its
/// valid-bit invariants within the catalog; no other representation may use
/// that ID, even if its size, alignment and traced offsets match.
/// `write` initializes a valid Self in the supplied aligned complete extent.
pub unsafe trait ArenaValue: Copy + 'static {
    const TYPE_ID: TypeId;
    unsafe fn write(self, target: *mut u8);
}

struct Segment {
    bytes: NonNull<u8>,
    layout: Layout,
    used: usize,
}
impl Segment {
    fn new(bytes: usize) -> Result<Self> {
        let layout =
            Layout::from_size_align(bytes, SEGMENT_ALIGN).map_err(|_| Error::InvalidLayout)?;
        // SAFETY: layout is nonzero and valid. The owning Segment frees it once.
        let bytes = NonNull::new(unsafe { alloc_zeroed(layout) }).ok_or(Error::Capacity)?;
        Ok(Self {
            bytes,
            layout,
            used: 0,
        })
    }
}
impl Drop for Segment {
    fn drop(&mut self) {
        // SAFETY: this is the same unique allocation and layout from new.
        unsafe { dealloc(self.bytes.as_ptr(), self.layout) }
    }
}

#[derive(Clone, Copy)]
struct Location {
    segment: u32,
    offset: u32,
    capacity: u32,
}

// Dense per-object authority/GC metadata, replacing the generic descriptor,
// allocation directory and outgoing reference tree for this experiment.
struct Slot {
    generation: u32,
    type_id: TypeId,
    module: u32,
    flags: u32,
    location: Location,
    len: u32,
    mark_epoch: u64,
}
struct Module {
    root_attached: bool,
    attachments: u32,
}
struct AttachmentEntry {
    module: u32,
    attached: bool,
}
struct RootEntry {
    module: u32,
    object: ObjectId,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub live_objects: usize,
    pub live_payload_bytes: u64,
    pub slot_count: usize,
    pub header_bytes: usize,
    pub header_reserved_bytes: usize,
    pub metadata_reserved_bytes: usize,
    pub backing_bytes: usize,
    pub total_reserved_bytes: usize,
    pub allocations: u64,
    pub freed_objects: u64,
    pub freed_payload_bytes: u64,
    pub dirty_publications: u64,
}

pub struct Arena {
    identity: u64,
    types: &'static [TypeDescriptor],
    segments: Vec<Segment>,
    slots: Vec<Slot>,
    free_slots: Vec<usize>,
    // Class bins keep payload allocation local; no global resource per object.
    free_payloads: [Vec<Location>; 33],
    modules: Vec<Module>,
    module_attachments: Vec<AttachmentEntry>,
    roots: Vec<RootEntry>,
    gc_active: bool,
    gc_epoch: u64,
    dirty: VecDeque<ObjectId>,
    allocations: u64,
    freed_objects: u64,
    freed_payload_bytes: u64,
    dirty_publications: u64,
    live_objects: usize,
    live_payload_bytes: u64,
}

impl Arena {
    pub fn new(types: &'static [TypeDescriptor]) -> Result<Self> {
        let identity = NEXT_ARENA
            .try_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
            .map_err(|_| Error::Capacity)?;
        for desc in types {
            if desc.align == 0
                || !desc.align.is_power_of_two()
                || desc.align as usize > SEGMENT_ALIGN
            {
                return Err(Error::InvalidLayout);
            }
        }
        Ok(Self {
            identity,
            types,
            segments: Vec::new(),
            slots: Vec::new(),
            free_slots: Vec::new(),
            free_payloads: std::array::from_fn(|_| Vec::new()),
            modules: Vec::new(),
            module_attachments: Vec::new(),
            roots: Vec::new(),
            gc_active: false,
            gc_epoch: 0,
            dirty: VecDeque::new(),
            allocations: 0,
            freed_objects: 0,
            freed_payload_bytes: 0,
            dirty_publications: 0,
            live_objects: 0,
            live_payload_bytes: 0,
        })
    }

    pub fn new_module(&mut self) -> Result<ModuleHandle> {
        let slot = u32::try_from(self.modules.len()).map_err(|_| Error::Capacity)?;
        self.modules.push(Module {
            root_attached: true,
            attachments: 1,
        });
        Ok(ModuleHandle {
            arena: self.identity,
            slot,
        })
    }

    fn admit_module(&self, module: ModuleHandle) -> Result<usize> {
        if module.arena != self.identity {
            return Err(Error::ForeignArena);
        }
        let index = module.slot as usize;
        if !self.modules.get(index).is_some_and(|m| m.attachments != 0) {
            return Err(Error::DetachedModule);
        }
        Ok(index)
    }

    /// Admit a service anchor once, then run ordinary scoped record access.
    /// No collector slice or allocation can interleave with a typed loan.
    pub fn command<R>(
        &mut self,
        module: ModuleHandle,
        run: impl for<'scope> FnOnce(&mut Frame<'scope>) -> Result<R>,
    ) -> Result<R> {
        self.admit_module(module)?;
        let mut frame = Frame {
            arena: self,
            module,
        };
        run(&mut frame)
    }

    fn slot(&self, id: ObjectId) -> Result<&Slot> {
        if id.is_null() {
            return Err(Error::Stale);
        }
        self.slots
            .get(id.slot())
            .filter(|s| s.flags & LIVE != 0 && s.generation == id.generation())
            .ok_or(Error::Stale)
    }
    fn slot_mut(&mut self, id: ObjectId) -> Result<&mut Slot> {
        if id.is_null() {
            return Err(Error::Stale);
        }
        self.slots
            .get_mut(id.slot())
            .filter(|s| s.flags & LIVE != 0 && s.generation == id.generation())
            .ok_or(Error::Stale)
    }
    fn pointer(&self, slot: &Slot) -> *mut u8 {
        let segment = &self.segments[slot.location.segment as usize];
        // SAFETY: Location was allocated within this permanently resident chunk.
        unsafe { segment.bytes.as_ptr().add(slot.location.offset as usize) }
    }
    fn publish_dirty(&mut self, id: ObjectId) -> Result<()> {
        if self.gc_active {
            let slot = self.slot_mut(id)?;
            if slot.flags & DIRTY == 0 {
                slot.flags |= DIRTY;
                self.dirty.push_back(id);
                self.dirty_publications += 1;
            }
        }
        Ok(())
    }
    fn payload(&mut self, len: usize, align: usize) -> Result<Location> {
        let capacity = len
            .max(align)
            .max(8)
            .checked_next_power_of_two()
            .ok_or(Error::Capacity)?;
        let capacity32 = u32::try_from(capacity).map_err(|_| Error::Capacity)?;
        // Each class must meet every supported alignment on later reuse.
        let align = capacity.min(SEGMENT_ALIGN);
        let class = capacity.trailing_zeros() as usize;
        if let Some(location) = self.free_payloads[class].pop() {
            return Ok(location);
        }
        let fits = self.segments.last().is_some_and(|s| {
            let start = (s.used + align - 1) & !(align - 1);
            start <= s.layout.size() && capacity <= s.layout.size() - start
        });
        if !fits {
            let bytes = SEGMENT_BYTES.max(capacity);
            self.segments.push(Segment::new(bytes)?);
        }
        let segment_index = self.segments.len() - 1;
        let segment = &mut self.segments[segment_index];
        let offset = (segment.used + align - 1) & !(align - 1);
        segment.used = offset.checked_add(capacity).ok_or(Error::Capacity)?;
        Ok(Location {
            segment: u32::try_from(segment_index).map_err(|_| Error::Capacity)?,
            offset: u32::try_from(offset).map_err(|_| Error::Capacity)?,
            capacity: capacity32,
        })
    }
    fn allocate(&mut self, module: u32, type_id: TypeId, len: usize) -> Result<ObjectId> {
        let desc = self.types.get(type_id as usize).ok_or(Error::WrongType)?;
        desc.validate_payload(len as u64)?;
        let align = desc.align as usize;
        let location = self.payload(len, align)?;
        let index = self.free_slots.last().copied().unwrap_or(self.slots.len());
        let id = ObjectId::new(index)?;
        let slot = Slot {
            generation: id.generation(),
            type_id,
            module,
            flags: LIVE,
            location,
            len: u32::try_from(len).map_err(|_| Error::Capacity)?,
            mark_epoch: 0,
        };
        if index == self.slots.len() {
            self.slots.push(slot);
        } else {
            self.free_slots.pop();
            self.slots[index] = slot;
        }
        let pointer = self.pointer(self.slot(id)?);
        // SAFETY: the allocated class is exclusive and completely initialized.
        unsafe { pointer.write_bytes(0, location.capacity as usize) };
        self.allocations += 1;
        self.live_objects += 1;
        self.live_payload_bytes += len as u64;
        self.publish_dirty(id)?;
        Ok(id)
    }

    pub fn stats(&self) -> Stats {
        let header_reserved_bytes = self.slots.capacity() * size_of::<Slot>();
        let metadata_reserved_bytes = header_reserved_bytes
            + self.segments.capacity() * size_of::<Segment>()
            + self.free_slots.capacity() * size_of::<usize>()
            + self
                .free_payloads
                .iter()
                .map(|v| v.capacity() * size_of::<Location>())
                .sum::<usize>()
            + self.modules.capacity() * size_of::<Module>()
            + self.module_attachments.capacity() * size_of::<AttachmentEntry>()
            + self.roots.capacity() * size_of::<RootEntry>()
            + self.dirty.capacity() * size_of::<ObjectId>();
        let backing_bytes = self.segments.iter().map(|s| s.layout.size()).sum();
        Stats {
            live_objects: self.live_objects,
            live_payload_bytes: self.live_payload_bytes,
            slot_count: self.slots.len(),
            header_bytes: self.slots.len() * size_of::<Slot>(),
            header_reserved_bytes,
            metadata_reserved_bytes,
            backing_bytes,
            total_reserved_bytes: metadata_reserved_bytes + backing_bytes,
            allocations: self.allocations,
            freed_objects: self.freed_objects,
            freed_payload_bytes: self.freed_payload_bytes,
            dirty_publications: self.dirty_publications,
        }
    }
    pub fn allocation_count(&self) -> u64 {
        self.allocations
    }
    pub fn live_object_count(&self) -> usize {
        self.live_objects
    }

    pub(crate) fn gc_slot_count(&self) -> usize {
        self.slots.len()
    }
    pub(crate) fn gc_descriptor(&self, type_id: TypeId) -> Result<TypeDescriptor> {
        self.types
            .get(type_id as usize)
            .copied()
            .ok_or(Error::WrongType)
    }
    pub(crate) fn gc_begin_cycle(&mut self) -> Result<(u64, u64)> {
        if self.gc_active {
            return Err(Error::Corrupt("collector already active"));
        }
        self.gc_epoch = self.gc_epoch.checked_add(1).ok_or(Error::Capacity)?;
        self.gc_active = true;
        Ok((self.identity, self.gc_epoch))
    }
    pub(crate) fn gc_check_cycle(&self, identity: u64, epoch: u64) -> Result<()> {
        if identity != self.identity {
            return Err(Error::ForeignArena);
        }
        if !self.gc_active || epoch != self.gc_epoch {
            return Err(Error::Corrupt("inactive collector claim"));
        }
        Ok(())
    }
    pub(crate) fn gc_end_cycle(&mut self, identity: u64, epoch: u64) -> Result<()> {
        self.gc_check_cycle(identity, epoch)?;
        self.gc_active = false;
        Ok(())
    }
    pub(crate) fn gc_object_at(&self, slot: usize) -> Option<ObjectId> {
        self.slots
            .get(slot)
            .filter(|s| s.flags & LIVE != 0)
            .map(|s| ObjectId((u64::from(s.generation) << 32) | slot as u64))
    }
    pub(crate) fn gc_type(&self, id: ObjectId) -> Result<TypeId> {
        Ok(self.slot(id)?.type_id)
    }
    pub(crate) fn gc_payload_len(&self, id: ObjectId) -> Result<u64> {
        Ok(u64::from(self.slot(id)?.len))
    }
    pub(crate) fn gc_read_link(&self, id: ObjectId, byte_offset: u64) -> Result<ObjectId> {
        let slot = self.slot(id)?;
        let start = usize::try_from(byte_offset).map_err(|_| Error::Bounds)?;
        let end = start
            .checked_add(size_of::<ObjectId>())
            .ok_or(Error::Bounds)?;
        if end > slot.len as usize {
            return Err(Error::Bounds);
        }
        // SAFETY: the full word is initialized and in this live object's extent.
        Ok(unsafe {
            self.pointer(slot)
                .add(start)
                .cast::<ObjectId>()
                .read_unaligned()
        })
    }
    pub(crate) fn gc_mark(&self, id: ObjectId) -> Result<(u64, bool)> {
        let slot = self.slot(id)?;
        Ok((slot.mark_epoch, slot.flags & BLACK != 0))
    }
    pub(crate) fn gc_set_mark(&mut self, id: ObjectId, epoch: u64, black: bool) -> Result<()> {
        let slot = self.slot_mut(id)?;
        slot.mark_epoch = epoch;
        slot.flags = (slot.flags & !BLACK) | if black { BLACK } else { 0 };
        Ok(())
    }
    pub(crate) fn gc_rescan(&self, id: ObjectId) -> Result<bool> {
        Ok(self.slot(id)?.flags & RESCAN != 0)
    }
    pub(crate) fn gc_set_rescan(&mut self, id: ObjectId, value: bool) -> Result<()> {
        let slot = self.slot_mut(id)?;
        slot.flags = (slot.flags & !RESCAN) | if value { RESCAN } else { 0 };
        Ok(())
    }
    pub(crate) fn gc_free(&mut self, id: ObjectId) -> Result<()> {
        let slot = self.slot_mut(id)?;
        let location = slot.location;
        let len = slot.len;
        slot.flags = 0;
        self.free_slots.push(id.slot());
        self.free_payloads[location.capacity.trailing_zeros() as usize].push(location);
        self.freed_objects += 1;
        self.freed_payload_bytes += u64::from(len);
        self.live_objects -= 1;
        self.live_payload_bytes -= u64::from(len);
        Ok(())
    }
    pub(crate) fn gc_pop_dirty(&mut self) -> Option<ObjectId> {
        let id = self.dirty.pop_front()?;
        if let Ok(slot) = self.slot_mut(id) {
            slot.flags &= !DIRTY;
        }
        Some(id)
    }
    pub(crate) fn gc_root_count(&self) -> usize {
        self.roots.len()
    }
    pub(crate) fn gc_root_at(&self, index: usize) -> Option<ObjectId> {
        self.roots
            .get(index)
            .filter(|r| self.modules[r.module as usize].attachments != 0)
            .map(|r| r.object)
            .filter(|id| !id.is_null())
    }
}

/// One command's admitted module capability; never retained across an await.
pub struct Frame<'arena> {
    arena: &'arena mut Arena,
    module: ModuleHandle,
}
impl Frame<'_> {
    fn handle<T: ?Sized>(&self, object: ObjectId) -> Handle<T> {
        Handle {
            arena: self.module.arena,
            module: self.module.slot,
            object,
            marker: PhantomData,
        }
    }
    fn admit<T: ?Sized>(&self, handle: Handle<T>) -> Result<&Slot> {
        if handle.arena != self.module.arena {
            return Err(Error::ForeignArena);
        }
        if handle.module != self.module.slot {
            return Err(Error::ForeignModule);
        }
        let slot = self.arena.slot(handle.object)?;
        if slot.module != self.module.slot {
            return Err(Error::ForeignModule);
        }
        Ok(slot)
    }
    fn typed<T: ArenaValue>(&self, handle: Handle<T>) -> Result<&Slot> {
        let slot = self.admit(handle)?;
        if slot.type_id != T::TYPE_ID || slot.len as usize != size_of::<T>() {
            return Err(Error::WrongType);
        }
        Ok(slot)
    }
    /// Publish a complete typed internal record without edge accounting.
    ///
    /// # Safety
    /// Every embedded nonnull ObjectId must be a live permitted link from this
    /// arena/module. This trusted-author prototype has no branded field setter.
    pub unsafe fn allocate<T: ArenaValue>(&mut self, value: T) -> Result<Handle<T>> {
        if size_of::<T>() == 0 {
            return Err(Error::InvalidLayout);
        }
        let desc = self
            .arena
            .types
            .get(T::TYPE_ID as usize)
            .ok_or(Error::WrongType)?;
        if desc.align as usize != align_of::<T>() || desc.size != Some(size_of::<T>() as u64) {
            return Err(Error::InvalidLayout);
        }
        let object = self
            .arena
            .allocate(self.module.slot, T::TYPE_ID, size_of::<T>())?;
        let pointer = self.arena.pointer(self.arena.slot(object)?);
        // SAFETY: the static type contract and aligned initialized extent match.
        unsafe { value.write(pointer) };
        Ok(self.handle(object))
    }
    pub fn allocate_leaf<T: ArenaValue>(&mut self, value: T) -> Result<Handle<T>> {
        let desc = self
            .arena
            .types
            .get(T::TYPE_ID as usize)
            .ok_or(Error::WrongType)?;
        if !matches!(desc.layout, TraceLayout::Leaf) {
            return Err(Error::InvalidLayout);
        }
        // SAFETY: a valid ArenaValue with a leaf descriptor has no heap links.
        unsafe { self.allocate(value) }
    }
    pub fn allocate_blob(&mut self, type_id: TypeId, bytes: &[u8]) -> Result<Handle<[u8]>> {
        let desc = self
            .arena
            .types
            .get(type_id as usize)
            .ok_or(Error::WrongType)?;
        if !matches!(desc.layout, TraceLayout::Leaf) || desc.size.is_some() {
            return Err(Error::InvalidLayout);
        }
        let object = self
            .arena
            .allocate(self.module.slot, type_id, bytes.len())?;
        let pointer = self.arena.pointer(self.arena.slot(object)?);
        // SAFETY: this exclusive live initialized byte extent matches bytes.len.
        unsafe { pointer.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len()) };
        Ok(self.handle(object))
    }
    /// Initialize a descriptor-matched internal record/array from exact bytes.
    ///
    /// # Safety
    /// The bytes initialize the exact registered type, including every pointer
    /// word and Rust validity/padding requirements of typed loans. Every nonnull
    /// link belongs to this arena. Ordinary code uses allocate/allocate_blob.
    pub unsafe fn allocate_raw(&mut self, type_id: TypeId, bytes: &[u8]) -> Result<Handle<[u8]>> {
        let object = self
            .arena
            .allocate(self.module.slot, type_id, bytes.len())?;
        let pointer = self.arena.pointer(self.arena.slot(object)?);
        // SAFETY: caller proves initialized bytes for the admitted extent.
        unsafe { pointer.copy_from_nonoverlapping(bytes.as_ptr(), bytes.len()) };
        Ok(self.handle(object))
    }
    /// Construct a typed handle only under this admitted owner. This does not
    /// promise old Store's immediate unreachable-object weak death semantics.
    pub fn resolve<T: ArenaValue>(&self, object: ObjectId) -> Result<Handle<T>> {
        let handle = self.handle(object);
        self.typed(handle)?;
        Ok(handle)
    }
    pub fn resolve_blob(&self, object: ObjectId) -> Result<Handle<[u8]>> {
        let handle = self.handle(object);
        let slot = self.admit(handle)?;
        let desc = self
            .arena
            .types
            .get(slot.type_id as usize)
            .ok_or(Error::WrongType)?;
        if !matches!(desc.layout, TraceLayout::Leaf) || desc.size.is_some() {
            return Err(Error::WrongType);
        }
        Ok(handle)
    }
    pub fn link<T: ?Sized>(&self, handle: Handle<T>) -> Result<ObjectId> {
        self.admit(handle)?;
        Ok(handle.object)
    }
    /// A typed loan cannot escape, including inside a returned future.
    /// ```compile_fail
    /// use tracing_arena_experiment::arena::{ArenaValue, Frame, Handle, Result};
    /// fn escape<'a, T: ArenaValue>(f: &'a Frame<'_>, h: Handle<T>) -> Result<&'a T> {
    ///     f.with(h, |value| value)
    /// }
    /// ```
    pub fn with<T: ArenaValue, R>(
        &self,
        handle: Handle<T>,
        run: impl for<'loan> FnOnce(&'loan T) -> R,
    ) -> Result<R> {
        let slot = self.typed(handle)?;
        // SAFETY: ArenaValue supplies valid aligned T; immutable self excludes
        // mutation/growth/free and the higher-ranked callback cannot escape it.
        Ok(run(unsafe { &*self.arena.pointer(slot).cast::<T>() }))
    }
    /// Edit a trusted internal record without reading/comparing its old edges.
    ///
    /// # Safety
    /// The callback preserves valid permitted embedded links and the direct
    /// layout. A future generated field API must establish this for app code.
    pub unsafe fn edit<T: ArenaValue, R>(
        &mut self,
        handle: Handle<T>,
        run: impl for<'loan> FnOnce(&'loan mut T) -> R,
    ) -> Result<R> {
        self.typed(handle)?;
        // Publish before user code, covering unwind as well as normal completion.
        self.arena.publish_dirty(handle.object)?;
        let pointer = self.arena.pointer(self.arena.slot(handle.object)?);
        // SAFETY: exclusive self forbids reentry, allocation, collection and
        // aliased loans; the higher-ranked callback cannot return the reference.
        Ok(run(unsafe { &mut *pointer.cast::<T>() }))
    }
    pub fn edit_leaf<T: ArenaValue, R>(
        &mut self,
        handle: Handle<T>,
        run: impl for<'loan> FnOnce(&'loan mut T) -> R,
    ) -> Result<R> {
        let desc = self
            .arena
            .types
            .get(T::TYPE_ID as usize)
            .ok_or(Error::WrongType)?;
        if !matches!(desc.layout, TraceLayout::Leaf) {
            return Err(Error::InvalidLayout);
        }
        // SAFETY: the leaf descriptor contains no embedded heap links.
        unsafe { self.edit(handle, run) }
    }
    pub fn with_blob<R>(
        &self,
        handle: Handle<[u8]>,
        run: impl for<'loan> FnOnce(&'loan [u8]) -> R,
    ) -> Result<R> {
        let slot = self.admit(handle)?;
        let desc = self
            .arena
            .types
            .get(slot.type_id as usize)
            .ok_or(Error::WrongType)?;
        if !matches!(desc.layout, TraceLayout::Leaf) || desc.size.is_some() {
            return Err(Error::WrongType);
        }
        // SAFETY: allocate_blob initializes the full valid immutable byte extent.
        Ok(run(unsafe {
            std::slice::from_raw_parts(self.arena.pointer(slot), slot.len as usize)
        }))
    }
    /// Mutate an infrastructure record/array without a whole-value copy.
    ///
    /// # Safety
    /// Callback preserves the registered initialized representation and every
    /// link's validity, as for allocate_raw.
    pub unsafe fn edit_raw<R>(
        &mut self,
        handle: Handle<[u8]>,
        run: impl for<'loan> FnOnce(&'loan mut [u8]) -> R,
    ) -> Result<R> {
        self.admit(handle)?;
        self.arena.publish_dirty(handle.object)?;
        let slot = self.arena.slot(handle.object)?;
        let pointer = self.arena.pointer(slot);
        let len = slot.len as usize;
        // SAFETY: caller preserves layout; exclusive Frame excludes all other
        // loans, collection, growth and free until this callback returns.
        Ok(run(unsafe { std::slice::from_raw_parts_mut(pointer, len) }))
    }
    pub fn add_root<T: ?Sized>(&mut self, handle: Handle<T>) -> Result<Root<T>> {
        self.admit(handle)?;
        let slot = self.arena.roots.len();
        self.arena.roots.push(RootEntry {
            module: self.module.slot,
            object: handle.object,
        });
        self.arena.publish_dirty(handle.object)?;
        Ok(Root {
            module: self.module,
            slot,
            marker: PhantomData,
        })
    }
    pub fn set_root<T: ?Sized>(&mut self, root: Root<T>, handle: Option<Handle<T>>) -> Result<()> {
        if root.module.arena != self.module.arena {
            return Err(Error::ForeignArena);
        }
        if root.module != self.module {
            return Err(Error::ForeignModule);
        }
        let object = if let Some(handle) = handle {
            self.admit(handle)?;
            handle.object
        } else {
            ObjectId::NULL
        };
        self.arena
            .roots
            .get_mut(root.slot)
            .ok_or(Error::Bounds)?
            .object = object;
        if !object.is_null() {
            self.arena.publish_dirty(object)?;
        }
        Ok(())
    }
    pub fn root<T: ?Sized>(&self, root: Root<T>) -> Result<Option<Handle<T>>> {
        if root.module.arena != self.module.arena {
            return Err(Error::ForeignArena);
        }
        if root.module != self.module {
            return Err(Error::ForeignModule);
        }
        let object = self.arena.roots.get(root.slot).ok_or(Error::Bounds)?.object;
        if object.is_null() {
            Ok(None)
        } else {
            let handle = self.handle(object);
            self.admit(handle)?;
            Ok(Some(handle))
        }
    }
    pub fn attach_module_alias(&mut self) -> Result<ModuleAttachment> {
        let module = &mut self.arena.modules[self.module.slot as usize];
        module.attachments = module.attachments.checked_add(1).ok_or(Error::Capacity)?;
        let slot = self.arena.module_attachments.len();
        self.arena.module_attachments.push(AttachmentEntry {
            module: self.module.slot,
            attached: true,
        });
        Ok(ModuleAttachment {
            module: self.module,
            slot,
        })
    }
    pub fn detach_alias(&mut self, alias: ModuleAttachment) -> Result<()> {
        if alias.module.arena != self.module.arena {
            return Err(Error::ForeignArena);
        }
        if alias.module != self.module {
            return Err(Error::ForeignModule);
        }
        let entry = self
            .arena
            .module_attachments
            .get_mut(alias.slot)
            .ok_or(Error::Bounds)?;
        if entry.module != self.module.slot {
            return Err(Error::ForeignModule);
        }
        if entry.attached {
            entry.attached = false;
            self.arena.modules[self.module.slot as usize].attachments -= 1;
        }
        Ok(())
    }
    pub fn reattach_alias(&mut self, alias: ModuleAttachment) -> Result<()> {
        if alias.module.arena != self.module.arena {
            return Err(Error::ForeignArena);
        }
        if alias.module != self.module {
            return Err(Error::ForeignModule);
        }
        let entry = self
            .arena
            .module_attachments
            .get_mut(alias.slot)
            .ok_or(Error::Bounds)?;
        if entry.module != self.module.slot {
            return Err(Error::ForeignModule);
        }
        if !entry.attached {
            let module = &mut self.arena.modules[self.module.slot as usize];
            module.attachments = module.attachments.checked_add(1).ok_or(Error::Capacity)?;
            entry.attached = true;
        }
        Ok(())
    }
    // Exclusive command access makes these changes externally visible only
    // after it ends. Detach+reattach preserves the current admitted Frame.
    pub fn detach_module(&mut self) {
        let module = &mut self.arena.modules[self.module.slot as usize];
        if module.root_attached {
            module.root_attached = false;
            module.attachments -= 1;
        }
    }
    pub fn reattach_module(&mut self) -> Result<()> {
        let module = &mut self.arena.modules[self.module.slot as usize];
        if !module.root_attached {
            module.attachments = module.attachments.checked_add(1).ok_or(Error::Capacity)?;
            module.root_attached = true;
        }
        Ok(())
    }
}
