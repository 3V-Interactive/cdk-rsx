use crate::{backend, *};
use std::{
    cell::{Cell, RefCell},
    marker::PhantomData,
};

#[cfg(not(target_family = "wasm"))]
thread_local! {
    static ACTIVE: Cell<*const ()> = const { Cell::new(std::ptr::null()) };
    static DISPOSING: Cell<bool> = const { Cell::new(false) };
}
// The typed values stay owned by Store's frame protocol; wasm only changes
// their physical carrier. Native hosts retain their ordinary per-thread TLS.
#[cfg(target_family = "wasm")]
struct ActiveKey;
#[cfg(target_family = "wasm")]
static ACTIVE: ActiveKey = ActiveKey;
#[cfg(target_family = "wasm")]
impl ActiveKey {
    fn with<R>(&self, f: impl FnOnce(&Cell<*const ()>) -> R) -> R {
        // SAFETY: this private adapter is used only by the unchanged Store
        // frame/liveness checks and Context cleanup below.
        unsafe { cdk_rsx_executor::__with_store_controls(|active, _| f(active)) }
    }
    fn get(&self) -> *const () {
        self.with(Cell::get)
    }
    fn set(&self, value: *const ()) {
        self.with(|active| active.set(value));
    }
}
#[cfg(target_family = "wasm")]
struct DisposingKey;
#[cfg(target_family = "wasm")]
static DISPOSING: DisposingKey = DisposingKey;
#[cfg(target_family = "wasm")]
impl DisposingKey {
    fn get(&self) -> bool {
        // SAFETY: read-only inspection of Store's private disposal flag.
        unsafe { cdk_rsx_executor::__with_store_controls(|_, disposing| disposing.get()) }
    }
    fn set(&self, value: bool) {
        // SAFETY: only Disposing's existing guard restores this flag.
        unsafe { cdk_rsx_executor::__with_store_controls(|_, disposing| disposing.set(value)) }
    }
    fn replace(&self, value: bool) -> bool {
        // SAFETY: only Disposing's existing guard enters disposal.
        unsafe { cdk_rsx_executor::__with_store_controls(|_, disposing| disposing.replace(value)) }
    }
}
pub(crate) struct Disposing(bool);
impl Disposing {
    pub(crate) fn enter() -> Self {
        Self(DISPOSING.replace(true))
    }
}
impl Drop for Disposing {
    fn drop(&mut self) {
        DISPOSING.set(self.0);
    }
}

pub struct Context<'i> {
    pub store: &'i Store,
    read_only: bool,
    loans: Cell<usize>,
    pending: RefCell<Vec<Pending>>,
    pub(crate) records: hylix::FrameRecords,
}
struct Pending {
    identity: Identity,
    destroy: fn(&Context<'_>, Identity) -> Result<()>,
}
impl<'i> Context<'i> {
    fn new(store: &'i Store, read_only: bool) -> Self {
        Self {
            store,
            read_only,
            loans: Cell::new(0),
            pending: RefCell::new(Vec::new()),
            records: hylix::FrameRecords::default(),
        }
    }
    pub(crate) fn read_only(&self) -> bool {
        self.read_only
    }
    pub(crate) fn loan(&self) {
        self.loans
            .set(self.loans.get().checked_add(1).expect("borrow counter"));
    }
    pub(crate) fn unloan(&self) {
        self.loans
            .set(self.loans.get().checked_sub(1).expect("borrow counter"));
    }
    fn no_loans(&self) -> Result<()> {
        if self.loans.get() == 0 {
            Ok(())
        } else {
            Err(Error::Borrowed)
        }
    }
    #[inline]
    pub(crate) fn resolve<M: ModuleMemory>(&self, reference: ModuleRef<M>) -> Result<usize> {
        self.store.resolve_bound(
            reference.identity,
            reference.pointer,
            reference.binding_epoch,
        )
    }
    fn same_scope<M: ModuleMemory>(&self, ticket: &Detached<'_, M>) -> Result<()> {
        if ticket.scope == (self as *const Self).cast::<()>() {
            Ok(())
        } else {
            Err(Error::WrongOwner)
        }
    }
    pub(crate) fn attach<M: ModuleMemory>(
        &self,
        owner: Identity,
        ticket: Detached<'_, M>,
    ) -> Result<Identity> {
        self.same_scope(&ticket)?;
        self.resolve(ticket.reference)?;
        let id = ticket.reference.identity;
        let slot = self.store.slot(id)?;
        if slot.state != backend::DETACHED {
            return Err(Error::NotDetached);
        }
        self.store.slot(owner)?;
        // Brands prevent escape, not cycles: a descendant ID may still be live
        // after detaching its ancestor. Check only a module-ownership operation.
        let mut ancestor = owner;
        let mut steps = 0usize;
        let budget = self.store.slots_len();
        while !ancestor.is_none() {
            if ancestor == id {
                return Err(Error::Cycle);
            }
            ancestor = self.store.slot(ancestor)?.parent;
            steps += 1;
            if steps > budget {
                return Err(Error::Cycle);
            }
        }
        if !self.pending.borrow().iter().any(|p| p.identity == id) {
            return Err(Error::NotDetached);
        }
        self.store.update(id, |s| {
            s.parent = owner;
            s.state = backend::ATTACHED;
        })?;
        self.pending.borrow_mut().retain(|p| p.identity != id);
        Ok(id)
    }
    pub(crate) fn detach<M: ModuleMemory>(
        &self,
        owner: Identity,
        id: Identity,
    ) -> Result<Detached<'_, M>> {
        let slot = self.store.slot(id)?;
        if slot.parent != owner || slot.state != backend::ATTACHED {
            return Err(Error::WrongOwner);
        }
        let reference = self.store.bind::<M>(id)?;
        self.store.update(id, |s| {
            s.parent = Identity::NONE;
            s.state = backend::DETACHED;
        })?;
        self.pending.borrow_mut().push(Pending {
            identity: id,
            destroy: release::<M>,
        });
        Ok(Detached {
            reference,
            scope: (self as *const Self).cast(),
            marker: PhantomData,
        })
    }
    pub(crate) fn retire_owner<M: ModuleMemory>(
        &self,
        owner: Identity,
        id: Identity,
    ) -> Result<()> {
        self.detach::<M>(owner, id).map(|_| ())
    }
    fn finish(&self) {
        self.no_loans().unwrap_or_else(|e| fatal(e));
        cdk_rsx_engine_hylix::check_no_loans().unwrap_or_else(|_| fatal(Error::Hylix));
        loop {
            let entry = self.pending.borrow_mut().pop();
            let Some(entry) = entry else { break };
            // Drop may enqueue child roots. Never hold the pending/directory
            // borrow across typed user data destruction.
            (entry.destroy)(self, entry.identity).unwrap_or_else(|e| fatal(e));
        }
        self.records.finish().unwrap_or_else(|e| fatal(e));
    }
    pub(crate) fn make_root<M: ModuleMemory>(&self, ticket: Detached<'_, M>) -> Result<()> {
        self.same_scope(&ticket)?;
        let id = ticket.reference.identity;
        self.resolve(ticket.reference)?;
        if self.store.slot(id)?.state != backend::DETACHED {
            return Err(Error::NotDetached);
        }
        if !self.store.root().is_none() {
            return Err(Error::AlreadyInstalled);
        }
        self.store.update(id, |s| {
            s.state = backend::ROOT;
        })?;
        self.pending.borrow_mut().retain(|p| p.identity != id);
        self.store.set_root(id);
        Ok(())
    }
    fn convert<M: ModuleMemory, N: ModuleMemory>(
        &self,
        reference: ModuleRef<M>,
        root: bool,
        _old_key: &MemoryKey<M>,
        _new_key: &MemoryKey<N>,
        data_convert: impl for<'s> FnOnce(&Upgrade<'s>, M::Data) -> Result<N::Data>,
        child_convert: impl for<'s> FnOnce(&Upgrade<'s>, &M::Children, &N::Children) -> Result<()>,
    ) -> Result<ModuleRef<N>> {
        self.no_loans()?;
        let pointer = self.resolve(reference)?;
        let slot = self.store.slot(reference.identity)?;
        let binding_epoch = slot
            .binding_epoch
            .checked_add(1)
            .ok_or(Error::GenerationExhausted)?;
        let expected = if root {
            backend::ROOT
        } else {
            backend::DETACHED
        };
        if slot.state != expected {
            return Err(Error::NotDetached);
        }
        let mut guard = self.store.conversion_guard();
        self.store.update(reference.identity, |s| {
            s.state = backend::CONVERTING;
            s.pointer = 0;
        })?;
        // SAFETY: exact old physical type was admitted at binding, with no loans.
        let owned = unsafe {
            std::boxed::Box::from_raw_in(
                std::ptr::with_exposed_provenance_mut::<PhysicalModule<M>>(pointer),
                Nyxus,
            )
        };
        let PhysicalCell {
            data,
            children: old_children,
        } = *owned;
        let upgrade = Upgrade {
            scope: Scope {
                cx: self,
                marker: PhantomData,
            },
        };
        let data =
            data_convert(&upgrade, data.into_inner()).unwrap_or_else(|_| fatal(Error::Conversion));
        let children = N::Children::default();
        let cell = std::boxed::Box::new_in(
            PhysicalModule::<N> {
                data: RefCell::new(data),
                children,
            },
            Nyxus,
        );
        let (pointer, _) = std::boxed::Box::into_raw_with_allocator(cell);
        // SAFETY: only the kernel binds a closed group, inside its already
        // allocated retained cell. No public bound owner value can escape.
        unsafe { (&(*pointer).children).bind_owner(reference.identity) }
            .unwrap_or_else(|e| fatal(e));
        let physical = N::physical_contract();
        self.store
            .update(reference.identity, |s| {
                s.pointer = pointer.expose_provenance();
                s.binding_epoch = binding_epoch;
                s.semantic = N::CONTRACT;
                s.physical = physical;
            })
            .unwrap_or_else(|e| fatal(e));
        self.store.register_destructor::<N>(reference.identity);
        // Only immutable projections cross application code. Ownership changes
        // use accounted APIs; forgetting a reference cannot strand an owner.
        child_convert(&upgrade, &old_children, unsafe { &(*pointer).children })
            .unwrap_or_else(|_| fatal(Error::Conversion));
        drop(old_children); // all nonadopted owners enter this frame's orphan list
        self.store
            .update(reference.identity, |s| s.state = expected)
            .unwrap_or_else(|e| fatal(e));
        if !root {
            let mut pending = self.pending.borrow_mut();
            let p = pending
                .iter_mut()
                .find(|p| p.identity == reference.identity)
                .unwrap_or_else(|| fatal(Error::NotDetached));
            p.destroy = release::<N>;
        }
        guard.committed = true;
        Ok(ModuleRef {
            identity: reference.identity,
            pointer: pointer.expose_provenance(),
            binding_epoch,
            marker: PhantomData,
        })
    }
    pub(crate) fn convert_root<M: ModuleMemory, N: ModuleMemory>(
        &self,
        root: ModuleRef<M>,
        old_key: &MemoryKey<M>,
        new_key: &MemoryKey<N>,
        data: impl for<'s> FnOnce(&Upgrade<'s>, M::Data) -> Result<N::Data>,
        children: impl for<'s> FnOnce(&Upgrade<'s>, &M::Children, &N::Children) -> Result<()>,
    ) -> Result<ModuleRef<N>> {
        self.convert(root, true, old_key, new_key, data, children)
    }
}
fn release<M: ModuleMemory>(cx: &Context<'_>, id: Identity) -> Result<()> {
    cx.no_loans()?;
    let slot = cx.store.slot(id)?;
    if slot.state != backend::DETACHED || slot.semantic != M::CONTRACT {
        return Err(Error::WrongOwner);
    }
    let old = cx.store.remove(id)?;
    // SAFETY: all scoped views ended; this was admitted as exactly M. The cell
    // drops its ownership fields, enqueuing descendants through the same frame.
    unsafe { backend::destroy::<M>(old.pointer) };
    Ok(())
}

struct Active;
impl Active {
    fn enter(cx: &Context<'_>) -> Result<Self> {
        ACTIVE.with(|active| {
            if !active.get().is_null() {
                return Err(Error::ActiveScope);
            }
            active.set((cx as *const Context<'_>).cast());
            Ok(Self)
        })
    }
}
impl Drop for Active {
    fn drop(&mut self) {
        ACTIVE.set(std::ptr::null());
    }
}
pub(crate) fn retiring<M: ModuleMemory>(owner: Identity, id: Identity) {
    if id.is_none() || DISPOSING.get() {
        return;
    }
    ACTIVE.with(|active| {
        let pointer = active.get();
        assert!(
            !pointer.is_null(),
            "owning child destroyed outside its root frame"
        );
        // SAFETY: Active pins this stack Context until frame finalization. This
        // callback cannot return a reference or run after Active is dropped.
        let cx = unsafe { &*pointer.cast::<Context<'_>>() };
        // A nested converter may already have poisoned this native store. Its
        // outer source owners now drop during unwind; quarantine them without
        // a second panic or any raw destructor dispatch.
        if cx.store.healthy() == Err(Error::Poisoned) {
            return;
        }
        cx.retire_owner::<M>(owner, id).unwrap_or_else(|e| fatal(e));
    });
}
pub fn assert_quiescent() {
    assert!(ACTIVE.get().is_null(), "live retained root frame");
}

/// Only synchronous record retirement/conversion uses this callback. No
/// reference into this Context may escape its already-active execution frame.
pub(crate) fn with_current<R>(f: impl for<'a> FnOnce(&'a Context<'a>) -> R) -> Option<R> {
    let pointer = ACTIVE.get();
    if pointer.is_null() {
        return None;
    }
    // SAFETY: Active owns this stack Context until its callback/frame ends.
    Some(f(unsafe { &*pointer.cast::<Context<'_>>() }))
}

mod sealed {
    pub trait Sealed {
        fn cx(&self) -> &super::Context<'_>;
    }
}
/// Read access is sealed; only the actor can create an execution capability.
pub trait Access: sealed::Sealed {}
pub(crate) fn context<'a>(access: &'a impl Access) -> &'a Context<'a> {
    sealed::Sealed::cx(access)
}
/// Shared-frame loan for trusted capability-checked retained interior cells.
/// Keep this token private beside the actual Ref/RefMut; never expose that guard
/// separately. Forgetting the complete wrapper traps frame finalization.
pub struct Loan<'a> {
    cx: &'a Context<'a>,
}
impl Drop for Loan<'_> {
    fn drop(&mut self) {
        self.cx.unloan();
    }
}
#[doc(hidden)]
pub fn loan(access: &impl Access) -> Loan<'_> {
    let cx = context(access);
    cx.loan();
    Loan { cx }
}
pub struct ReadScope<'s> {
    cx: &'s Context<'s>,
    marker: PhantomData<&'s mut &'s ()>,
}
pub struct Scope<'s> {
    pub(crate) cx: &'s Context<'s>,
    marker: PhantomData<&'s mut &'s ()>,
}
impl sealed::Sealed for ReadScope<'_> {
    fn cx(&self) -> &Context<'_> {
        self.cx
    }
}
impl sealed::Sealed for Scope<'_> {
    fn cx(&self) -> &Context<'_> {
        self.cx
    }
}
impl Access for ReadScope<'_> {}
impl Access for Scope<'_> {}
impl<'s> Scope<'s> {
    /// Lend read access within this execution frame. This does not open a
    /// nested frame or permit mutation through the returned capability.
    pub fn read_only(&self) -> ReadScope<'_> {
        ReadScope {
            cx: self.cx,
            marker: PhantomData,
        }
    }
    pub fn create<M: ModuleMemory>(
        &self,
        _key: &MemoryKey<M>,
        data: M::Data,
    ) -> Result<Detached<'s, M>> {
        let children = M::Children::default();
        let mut cell = std::boxed::Box::new_in(
            PhysicalModule::<M> {
                data: RefCell::new(data),
                children,
            },
            Nyxus,
        );
        let address = (&mut *cell as *mut PhysicalModule<M>).expose_provenance();
        // Keep typed ownership on every recoverable registration error.
        let id = self.cx.store.insert::<M>(address)?;
        let (pointer, _) = std::boxed::Box::into_raw_with_allocator(cell);
        self.cx.pending.borrow_mut().push(Pending {
            identity: id,
            destroy: release::<M>,
        });
        // SAFETY: freshly allocated cell is exclusively constructed here. Any
        // postregistration invariant failure traps rather than returning Err.
        unsafe { (&(*pointer).children).bind_owner(id) }.unwrap_or_else(|e| fatal(e));
        Ok(Detached {
            reference: ModuleRef {
                identity: id,
                pointer: pointer.expose_provenance(),
                binding_epoch: 1,
                marker: PhantomData,
            },
            scope: (self.cx as *const Context<'_>).cast(),
            marker: PhantomData,
        })
    }
}

/// A scope-owned orphan ticket. It is not an owning Rc or a durable owner. The
/// frame retires an unconsumed identity even if this ticket is deliberately forgotten.
pub struct Detached<'s, M: ModuleMemory> {
    pub(crate) reference: ModuleRef<M>,
    scope: *const (),
    marker: PhantomData<&'s mut &'s ()>,
}
impl<M: ModuleMemory> Detached<'_, M> {
    pub fn reference(&self) -> ModuleRef<M> {
        self.reference
    }
}

pub struct Upgrade<'s> {
    scope: Scope<'s>,
}
impl<'s> Upgrade<'s> {
    pub fn scope(&self) -> &Scope<'s> {
        &self.scope
    }
    pub fn convert<M: ModuleMemory, N: ModuleMemory>(
        &self,
        ticket: Detached<'s, M>,
        old_key: &MemoryKey<M>,
        new_key: &MemoryKey<N>,
        data: impl for<'a> FnOnce(&Upgrade<'a>, M::Data) -> Result<N::Data>,
        children: impl for<'a> FnOnce(&Upgrade<'a>, &M::Children, &N::Children) -> Result<()>,
    ) -> Result<Detached<'s, N>> {
        self.scope.cx.same_scope(&ticket)?;
        let reference =
            self.scope
                .cx
                .convert(ticket.reference, false, old_key, new_key, data, children)?;
        Ok(Detached {
            reference,
            scope: ticket.scope,
            marker: PhantomData,
        })
    }
}

pub(crate) fn execute_read<R>(
    store: &Store,
    f: impl for<'s> FnOnce(&ReadScope<'s>) -> Result<R>,
) -> Result<R> {
    let cx = Context::new(store, true);
    let active = Active::enter(&cx)?;
    let result = f(&ReadScope {
        cx: &cx,
        marker: PhantomData,
    });
    cx.no_loans().unwrap_or_else(|e| fatal(e));
    drop(active);
    result
}
pub(crate) fn execute_write<R>(
    store: &Store,
    f: impl for<'s> FnOnce(&Scope<'s>) -> Result<R>,
) -> Result<R> {
    let cx = Context::new(store, false);
    let active = Active::enter(&cx)?;
    let result = f(&Scope {
        cx: &cx,
        marker: PhantomData,
    });
    cx.finish();
    drop(active);
    result
}
