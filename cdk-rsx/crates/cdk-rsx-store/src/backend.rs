use crate::*;
use std::boxed::Box as NativeBox;
use std::cell::{OnceCell, RefCell as HylixCell};
#[cfg(target_family = "wasm")]
use std::rc::Rc as HylixRc;
// Publish once for every alias; an absent provider needs no dynamic loan.
type HylixStorage = OnceCell<HylixCell<NativeBox<dyn cdk_rsx_engine_hylix::Storage>>>;
#[cfg(target_family = "wasm")]
use std::ptr::NonNull;
#[cfg(not(target_family = "wasm"))]
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
    rc::Rc,
};

pub(crate) const VACANT: u64 = 0;
pub(crate) const DETACHED: u64 = 1;
pub(crate) const ATTACHED: u64 = 2;
pub(crate) const ROOT: u64 = 3;
pub(crate) const CONVERTING: u64 = 4;

#[repr(C)]
#[derive(Clone, Copy)]
#[cfg_attr(test, derive(Debug, PartialEq, Eq))]
pub(crate) struct Slot {
    pub generation: u64,
    // A live module address, or the next one-based free index while VACANT.
    pub pointer: usize,
    pub binding_epoch: u64,
    pub semantic: [u8; 32],
    pub physical: [u8; 32],
    pub parent: Identity,
    pub state: u64,
}

/// Allocator-backed directory metadata. This index does not own each module;
/// only the one root and accounted child containers do. It stores no code.
#[repr(C)]
pub struct PhysicalDirectory {
    namespace: u64,
    next_generation: u64,
    // Zero ends the list. The u32 slot-count bound leaves slot+1 representable
    // on every target, including when its links occupy a vacant pointer word.
    free_head: u32,
    // make_root resolves its same-scope ticket before publishing the root, so
    // its namespace is always this directory's. Keep its exact slot/generation.
    root_slot: u64,
    root_generation: u64,
    slots: std::vec::Vec<Slot, Nyxus>,
}
// Keep the directory within its original 64-byte Nyxus allocation budget.
#[cfg(target_pointer_width = "64")]
const _: () = assert!(std::mem::size_of::<PhysicalDirectory>() <= 64);

impl PhysicalDirectory {
    fn empty(namespace: u64) -> Self {
        Self {
            namespace,
            next_generation: 0,
            free_head: 0,
            root_slot: 0,
            root_generation: 0,
            slots: std::vec::Vec::new_in(Nyxus),
        }
    }
    fn root(&self) -> Identity {
        if self.root_generation == 0 {
            Identity::NONE
        } else {
            Identity {
                namespace: self.namespace,
                slot: self.root_slot,
                generation: self.root_generation,
            }
        }
    }
}

#[cfg(not(target_family = "wasm"))]
struct Core {
    poisoned: Cell<bool>,
    directory: RefCell<PhysicalDirectory>,
    // Native test-host dispatch only. Never persisted or present in Wasm.
    destructors: RefCell<BTreeMap<u64, unsafe fn(usize)>>,
    // Transient byte-provider authority. Only module Block descriptors persist.
    hylix: HylixStorage,
}
#[cfg(not(target_family = "wasm"))]
impl Drop for Core {
    fn drop(&mut self) {
        // Native has no IC rollback. A partial converter is quarantined and its
        // raw cells deliberately leak rather than dispatch a guessed destructor.
        if self.poisoned.get() {
            return;
        }
        let directory = self.directory.get_mut();
        let destructors = self.destructors.get_mut();
        let hylix = self.hylix.get_mut();
        let dispose = || {
            let _dispose = scope::Disposing::enter();
            for (slot, destroy) in destructors.iter() {
                let entry = directory.slots[*slot as usize];
                if entry.state != VACANT && entry.pointer != 0 {
                    // SAFETY: each native dispatch was registered by that cell's
                    // actual type, and ordinary retirement removes it exactly once.
                    unsafe { destroy(entry.pointer) };
                }
            }
        };
        if let Some(storage) = hylix {
            cdk_rsx_engine_hylix::using(storage.get_mut().as_mut(), || {
                dispose();
                Ok(())
            })
            .unwrap_or_else(|_| fatal(Error::Hylix));
        } else {
            dispose();
        }
    }
}

/// Native tests own an store through Rc. Wasm has one guarded retained store;
/// its transient Store value owns no retained cell and can be discarded freely.
#[derive(Clone)]
pub struct Store {
    #[cfg(not(target_family = "wasm"))]
    core: Rc<Core>,
    // Admission fixes this address for the opening. The Directory Box never
    // moves or retires; growing its slots Vec replaces only that Vec's buffer.
    #[cfg(target_family = "wasm")]
    directory: NonNull<PhysicalDirectory>,
    #[cfg(target_family = "wasm")]
    hylix: HylixRc<HylixStorage>,
}
impl Default for Store {
    fn default() -> Self {
        #[cfg(not(target_family = "wasm"))]
        {
            use std::sync::atomic::{AtomicU64, Ordering};
            static NEXT: AtomicU64 = AtomicU64::new(1);
            let namespace = NEXT.fetch_add(1, Ordering::Relaxed);
            assert_ne!(namespace, 0, "native store namespace exhausted");
            Self {
                core: Rc::new(Core {
                    poisoned: Cell::new(false),
                    directory: RefCell::new(PhysicalDirectory::empty(namespace)),
                    destructors: RefCell::new(BTreeMap::new()),
                    hylix: OnceCell::new(),
                }),
            }
        }
        #[cfg(target_family = "wasm")]
        {
            panic!("use guarded Store::initialize/reopen on Wasm")
        }
    }
}
impl Store {
    #[cfg(target_family = "wasm")]
    pub fn initialize() -> Result<Self> {
        cdk_rsx_engine_nyxus::initialize().map_err(|_| Error::Arena)?;
        let directory = wasm::initialize()?;
        Ok(Self {
            directory,
            hylix: HylixRc::new(OnceCell::new()),
        })
    }
    /// # Safety
    /// The canonical startup guard must already have accepted platform, arena,
    /// directory and admitted native data ABIs before reset or allocation.
    #[cfg(target_family = "wasm")]
    pub unsafe fn reopen() -> Result<Self> {
        unsafe { cdk_rsx_engine_nyxus::reopen() }.map_err(|_| Error::Arena)?;
        let directory = unsafe { wasm::reopen() }?;
        Ok(Self {
            directory,
            hylix: HylixRc::new(OnceCell::new()),
        })
    }
    /// Attach this Store's exclusive Hylix byte-provider authority before
    /// opening/installing services. Recreate it explicitly after an upgrade;
    /// only fixed module allocation descriptors are retained across teardown.
    pub fn with_hylix<S: cdk_rsx_engine_hylix::Storage + 'static>(
        self,
        storage: S,
    ) -> Result<Self> {
        self.healthy()?;
        scope::assert_quiescent();
        self.hylix()
            .set(HylixCell::new(NativeBox::new(storage)))
            .map_err(|_| Error::AlreadyInstalled)?;
        Ok(self)
    }
    fn hylix(&self) -> &HylixStorage {
        #[cfg(not(target_family = "wasm"))]
        {
            &self.core.hylix
        }
        #[cfg(target_family = "wasm")]
        {
            &self.hylix
        }
    }
    fn hylix_read<R>(&self, f: impl FnOnce() -> Result<R>) -> Result<R> {
        let Some(storage) = self.hylix().get() else {
            return f();
        };
        let storage = storage.try_borrow().map_err(|_| Error::Borrowed)?;
        cdk_rsx_engine_hylix::using_read(storage.as_ref(), || Ok(f())).map_err(|_| Error::Hylix)?
    }
    fn hylix_write<R>(&self, f: impl FnOnce() -> Result<R>) -> Result<R> {
        let Some(storage) = self.hylix().get() else {
            return f();
        };
        let mut storage = storage.try_borrow_mut().map_err(|_| Error::Borrowed)?;
        cdk_rsx_engine_hylix::using(storage.as_mut(), || Ok(f())).map_err(|_| Error::Hylix)?
    }
    pub(crate) fn healthy(&self) -> Result<()> {
        #[cfg(not(target_family = "wasm"))]
        if self.core.poisoned.get() {
            return Err(Error::Poisoned);
        }
        Ok(())
    }
    pub(crate) fn conversion_guard(&self) -> ConversionGuard<'_> {
        ConversionGuard {
            #[cfg(not(target_family = "wasm"))]
            store: self,
            #[cfg(target_family = "wasm")]
            _store: std::marker::PhantomData,
            committed: false,
        }
    }
    #[cfg(test)]
    pub(crate) fn exhaust_generation(&self) {
        self.directory(|d| d.next_generation = u64::MAX);
    }
    #[cfg(test)]
    pub(crate) fn directory_snapshot(&self) -> (u64, u64, Identity, std::vec::Vec<Slot>, u32) {
        self.directory(|d| {
            (
                d.namespace,
                d.next_generation,
                d.root(),
                d.slots.to_vec(),
                d.free_head,
            )
        })
    }
    pub(crate) fn slots_len(&self) -> usize {
        self.directory(|d| d.slots.len())
    }
    pub(crate) fn directory<R>(&self, f: impl FnOnce(&mut PhysicalDirectory) -> R) -> R {
        #[cfg(not(target_family = "wasm"))]
        {
            f(&mut self.core.directory.borrow_mut())
        }
        #[cfg(target_family = "wasm")]
        {
            // SAFETY: only internal short closures use this mutable reference;
            // none invoke user code or preserve a directory reference across it.
            // The private Store field exists only after guarded admission and
            // stays pinned even when individual module cells are converted.
            unsafe { f(&mut *self.directory.as_ptr()) }
        }
    }
    pub(crate) fn root(&self) -> Identity {
        self.directory(|d| d.root())
    }
    pub fn root_contract(&self) -> Result<[u8; 32]> {
        self.healthy()?;
        let root = self.root();
        if root.is_none() {
            return Err(Error::NotInstalled);
        }
        Ok(self.slot(root)?.semantic)
    }
    pub(crate) fn set_root(&self, identity: Identity) {
        self.directory(|d| {
            d.root_slot = identity.slot;
            d.root_generation = identity.generation;
        });
    }
    pub(crate) fn slot(&self, id: Identity) -> Result<Slot> {
        self.healthy()?;
        self.directory(|d| {
            if id.namespace != d.namespace {
                return Err(Error::WrongNamespace);
            }
            let slot = d.slots.get(id.slot as usize).copied().ok_or(Error::Stale)?;
            if slot.generation != id.generation || slot.state == VACANT {
                return Err(Error::Stale);
            }
            Ok(slot)
        })
    }
    /// Resolve a previously admitted binding without copying its cold contracts
    /// and ownership metadata out of the directory. No slot reference escapes.
    #[inline]
    pub(crate) fn resolve_bound(
        &self,
        id: Identity,
        pointer: usize,
        binding_epoch: u64,
    ) -> Result<usize> {
        self.healthy()?;
        self.directory(|d| {
            if id.namespace != d.namespace {
                return Err(Error::WrongNamespace);
            }
            let slot = d.slots.get(id.slot as usize).ok_or(Error::Stale)?;
            if slot.generation != id.generation || slot.state == VACANT {
                return Err(Error::Stale);
            }
            if slot.state == CONVERTING {
                return Err(Error::Borrowed);
            }
            if slot.pointer != pointer || slot.binding_epoch != binding_epoch {
                return Err(Error::Stale);
            }
            Ok(slot.pointer)
        })
    }
    pub(crate) fn update(&self, id: Identity, f: impl FnOnce(&mut Slot)) -> Result<()> {
        self.healthy()?;
        self.directory(|d| {
            if id.namespace != d.namespace {
                return Err(Error::WrongNamespace);
            }
            let slot = d.slots.get_mut(id.slot as usize).ok_or(Error::Stale)?;
            if slot.generation != id.generation || slot.state == VACANT {
                return Err(Error::Stale);
            }
            f(slot);
            Ok(())
        })
    }
    pub(crate) fn insert<M: ModuleMemory>(&self, pointer: usize) -> Result<Identity> {
        self.healthy()?;
        let physical = M::physical_contract();
        let id = self.directory(|d| {
            let generation = d
                .next_generation
                .checked_add(1)
                .ok_or(Error::GenerationExhausted)?;
            let entry = Slot {
                generation,
                pointer,
                binding_epoch: 1,
                semantic: M::CONTRACT,
                physical,
                parent: Identity::NONE,
                state: DETACHED,
            };
            let slot = if d.free_head != 0 {
                let index = d.free_head as usize - 1;
                d.free_head = d.slots[index].pointer as u32;
                d.slots[index] = entry;
                index
            } else {
                if d.slots.len() == u32::MAX as usize {
                    return Err(Error::TooManyModules);
                }
                let index = d.slots.len();
                d.slots.push(entry);
                index
            };
            d.next_generation = generation;
            Ok(Identity {
                namespace: d.namespace,
                slot: slot as u64,
                generation,
            })
        })?;
        self.register_destructor::<M>(id);
        Ok(id)
    }
    pub(crate) fn register_destructor<M: ModuleMemory>(&self, id: Identity) {
        #[cfg(not(target_family = "wasm"))]
        self.core
            .destructors
            .borrow_mut()
            .insert(id.slot, destroy::<M>);
        #[cfg(target_family = "wasm")]
        let _ = id;
    }
    pub(crate) fn remove(&self, id: Identity) -> Result<Slot> {
        self.healthy()?;
        let old = self.directory(|d| {
            if id.namespace != d.namespace {
                return Err(Error::WrongNamespace);
            }
            let slot = d.slots.get_mut(id.slot as usize).ok_or(Error::Stale)?;
            if slot.generation != id.generation || slot.state == VACANT {
                return Err(Error::Stale);
            }
            let old = *slot;
            slot.pointer = d.free_head as usize;
            slot.parent = Identity::NONE;
            slot.state = VACANT;
            d.free_head = id.slot as u32 + 1;
            Ok(old)
        })?;
        #[cfg(not(target_family = "wasm"))]
        self.core.destructors.borrow_mut().remove(&id.slot);
        Ok(old)
    }
    pub(crate) fn bind<M: ModuleMemory>(&self, id: Identity) -> Result<ModuleRef<M>> {
        let slot = self.slot(id)?;
        if slot.semantic != M::CONTRACT {
            return Err(Error::WrongContract);
        }
        if slot.physical != M::physical_contract() {
            return Err(Error::WrongPhysical);
        }
        if slot.state == CONVERTING {
            return Err(Error::Borrowed);
        }
        let end = slot
            .pointer
            .checked_add(std::mem::size_of::<PhysicalModule<M>>())
            .ok_or(Error::WrongPhysical)?;
        if !slot
            .pointer
            .is_multiple_of(std::mem::align_of::<PhysicalModule<M>>())
            || !cdk_rsx_engine_nyxus::contains(slot.pointer..end)
        {
            return Err(Error::WrongPhysical);
        }
        Ok(ModuleRef {
            identity: id,
            pointer: slot.pointer,
            binding_epoch: slot.binding_epoch,
            marker: PhantomData,
        })
    }
    pub fn open<M: ModuleMemory>(&self, _key: &MemoryKey<M>) -> Result<Actor<M>> {
        self.healthy()?;
        let id = self.root();
        if id.is_none() {
            return Err(Error::NotInstalled);
        }
        let root = self.bind::<M>(id)?;
        Ok(Actor {
            store: self.clone(),
            root,
        })
    }
    pub fn install<M: ModuleMemory>(
        &self,
        _key: &MemoryKey<M>,
        construct: impl for<'s> FnOnce(&Scope<'s>) -> Result<Detached<'s, M>>,
    ) -> Result<Actor<M>> {
        self.healthy()?;
        if !self.root().is_none() {
            return Err(Error::AlreadyInstalled);
        }
        let root = self.with(|cx| {
            let ticket = construct(cx)?;
            let reference = ticket.reference();
            cx.cx.make_root(ticket)?;
            Ok(reference)
        })?;
        Ok(Actor {
            store: self.clone(),
            root,
        })
    }
    pub fn read<R>(&self, f: impl for<'s> FnOnce(&ReadScope<'s>) -> Result<R>) -> Result<R> {
        self.healthy()?;
        self.hylix_read(|| scope::execute_read(self, f))
    }
    pub fn with<R>(&self, f: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>) -> Result<R> {
        #[cfg(target_family = "wasm")]
        assert!(
            !cdk_rsx_executor::is_query_context(),
            "query cannot enter retained write frame"
        );
        self.healthy()?;
        self.hylix_write(|| scope::execute_write(self, f))
    }
    pub(crate) fn upgrade_root<M: ModuleMemory, N: ModuleMemory>(
        &self,
        root: ModuleRef<M>,
        old_key: &MemoryKey<M>,
        new_key: &MemoryKey<N>,
        data: impl for<'s> FnOnce(&Upgrade<'s>, M::Data) -> Result<N::Data>,
        children: impl for<'s> FnOnce(&Upgrade<'s>, &M::Children, &N::Children) -> Result<()>,
    ) -> Result<ModuleRef<N>> {
        if self.root() != root.identity {
            return Err(Error::WrongOwner);
        }
        self.with(|cx| cx.cx.convert_root(root, old_key, new_key, data, children))
    }
}

pub(crate) struct ConversionGuard<'a> {
    #[cfg(not(target_family = "wasm"))]
    store: &'a Store,
    #[cfg(target_family = "wasm")]
    _store: std::marker::PhantomData<&'a Store>,
    pub committed: bool,
}
impl Drop for ConversionGuard<'_> {
    fn drop(&mut self) {
        if !self.committed {
            #[cfg(not(target_family = "wasm"))]
            self.store.core.poisoned.set(true);
        }
    }
}

pub(crate) unsafe fn destroy<M: ModuleMemory>(pointer: usize) {
    // SAFETY: caller removed the exact matching slot with no live loans. The
    // retained allocator matches the original typed allocation.
    unsafe {
        drop(NativeBox::from_raw_in(
            std::ptr::with_exposed_provenance_mut::<PhysicalModule<M>>(pointer),
            Nyxus,
        ));
    }
}

#[cfg(target_family = "wasm")]
mod wasm {
    use super::*;
    const BASE: usize = cdk_rsx_platform::profile::BOOTSTRAP_BASE + 4096;
    const MAGIC: u64 = u64::from_le_bytes(*b"SRTMOD02");
    pub(super) fn initialize() -> Result<NonNull<PhysicalDirectory>> {
        if unsafe { (BASE as *const u64).read() } != 0 {
            return Err(Error::AlreadyInstalled);
        }
        let directory = NativeBox::new_in(PhysicalDirectory::empty(1), Nyxus);
        let (pointer, _) = NativeBox::into_raw_with_allocator(directory);
        unsafe {
            (BASE as *mut u64).write(MAGIC);
            ((BASE + 8) as *mut usize).write(pointer.expose_provenance());
        }
        Ok(NonNull::new(pointer).expect("allocated directory is nonnull"))
    }
    pub(super) unsafe fn reopen() -> Result<NonNull<PhysicalDirectory>> {
        if unsafe { (BASE as *const u64).read() } != MAGIC {
            return Err(Error::WrongPhysical);
        }
        let pointer = unsafe { ((BASE + 8) as *const usize).read() };
        let end = pointer
            .checked_add(std::mem::size_of::<PhysicalDirectory>())
            .ok_or(Error::WrongPhysical)?;
        if !pointer.is_multiple_of(std::mem::align_of::<PhysicalDirectory>())
            || !cdk_rsx_engine_nyxus::contains(pointer..end)
        {
            return Err(Error::WrongPhysical);
        }
        NonNull::new(std::ptr::with_exposed_provenance_mut::<PhysicalDirectory>(
            pointer,
        ))
        .ok_or(Error::WrongPhysical)
    }
}
