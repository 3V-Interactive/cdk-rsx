//! Direct typed module tree over Nyxus, with optional Hylix records.
//! Store owns module lifetimes, not each value stored in a native collection.
//!
//! Only data receives a mutable Rust reference. Child ownership lives behind
//! private, accounted attachment slots/maps. Services hold nonowning identities.
#![feature(allocator_ext, btreemap_alloc, rustc_attrs)]
#![allow(internal_features)]
#![deny(unsafe_op_in_unsafe_fn)]

mod backend;
pub mod binding;
mod catalog;
mod children;
pub mod hylix;
mod module_memory;
pub mod reducer;
mod scope;

pub use backend::{PhysicalDirectory, Store};
pub use catalog::{Catalog, catalog};
pub use cdk_rsx_engine_nyxus::{Nyxus, NyxusData};
/// Generate one owner-private frozen memory version.
///
/// `#[memory(owner = crate::inventory)] pub struct Memory;` uses Nyxus and local Data,
/// no children, module path plus marker name as identity, and the declaration's
/// source file.
/// Add `children = Children` for owning attachments, `data = ()` for a root,
/// or `hylix` to store Data through the Hylix engine record adapter.
/// Additional interpretation sources and compiled configuration dependencies
/// use `sources = [include_str!(...)]` and `dependencies = [digest, ...]`.
/// Source capture does not infer arbitrary Ord/Drop/codec equivalence or active
/// cfg values. Those remain explicit semantic authoring obligations.
/// Generic unit markers support type/const parameters, defaults and where
/// clauses, and require nonempty explicit semantic dependencies. Their KEY is
/// an owner-private associated constant (`Memory::<T>::KEY`). Concrete markers
/// can select `key = NAME` or `key = associated` when a version has several
/// owners. Scope/view lifetimes remain outside static memory declarations.
pub use cdk_rsx_store_derive::memory;
pub use children::{ChildMap, ChildSlot, ModuleChildren};

/// Implementation details used by generated memory declarations.
#[doc(hidden)]
pub mod __private {
    pub use crate::module_memory::MODULE_MEMORY_POLICY;
    pub use cdk_rsx_engine_hylix::{Codec, HYLIX_POLICY};
    pub use cdk_rsx_memory_abi::{
        CatalogGroup, CatalogSpec, Declaration, Physical, physical, semantic_contract,
    };
    #[cfg(target_family = "wasm")]
    pub use cdk_rsx_memory_abi::{read_saved_digest, write_saved_digest};
}
pub use scope::{Access, Detached, Loan, ReadScope, Scope, Upgrade, loan};

use std::{
    cell::{Ref, RefCell, RefMut},
    marker::PhantomData,
    ops::{Deref, DerefMut},
};

pub type Result<T> = std::result::Result<T, Error>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Arena,
    AlreadyInstalled,
    NotInstalled,
    Poisoned,
    ActiveScope,
    WrongNamespace,
    Stale,
    WrongContract,
    WrongPhysical,
    Borrowed,
    NotDetached,
    WrongOwner,
    Cycle,
    GenerationExhausted,
    TooManyModules,
    Conversion,
    UnboundChildren,
    Hylix,
}

/// The complete owner-private version contract. Implement through a version file.
///
/// # Safety
/// Data must be a recursively admitted retained representation. Children must
/// contain all owning module attachments, with no aliases or hidden owners.
/// `physical_contract` must certify the complete `PhysicalModule<Self>` layout,
/// including private container structures, for this exact target/compiler ABI.
pub unsafe trait ModuleMemory: Sized + 'static {
    type Data: NyxusData;
    type Children: ModuleChildren;
    const CONTRACT: [u8; 32];
    fn physical_contract() -> [u8; 32];
}

/// A module owner's unforgeable-in-safe-code permission to view its records.
/// This zero-sized key stays private inside the owner's memory folder.
/// ```compile_fail
/// use cdk_rsx_store::{MemoryKey, ModuleMemory};
/// fn steal_owner_key<M: ModuleMemory>() -> MemoryKey<M> { MemoryKey::new() }
/// ```
pub struct MemoryKey<M: ModuleMemory>(PhantomData<fn() -> M>);
impl<M: ModuleMemory> MemoryKey<M> {
    /// # Safety
    /// Only the memory owner may construct or expose this key. Keep it private;
    /// exposing it delegates access to the owner's otherwise opaque record.
    pub const unsafe fn new() -> Self {
        Self(PhantomData)
    }
}

/// Opaque stable identity. It carries no ownership and cannot be deserialized.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Identity {
    namespace: u64,
    slot: u64,
    generation: u64,
}
impl Identity {
    const NONE: Self = Self {
        namespace: 0,
        slot: 0,
        generation: 0,
    };
    fn is_none(self) -> bool {
        self.generation == 0
    }
}

/// Reflection root for a module's physical retained representation. Fields stay
/// private so neither a parent nor a service can move an ownership container out.
#[repr(C)]
pub struct PhysicalCell<D: NyxusData, C: ModuleChildren> {
    data: RefCell<D>,
    children: C,
}
/// This alias names the actual allocated cell. The concrete carrier avoids
/// unresolved associated projections in the compiler's private-layout evidence.
pub type PhysicalModule<M> = PhysicalCell<<M as ModuleMemory>::Data, <M as ModuleMemory>::Children>;

/// A nonowning process-local service binding. Binding checks the full physical
/// contract once; each scoped access checks identity/generation/current pointer.
/// Cloning this capability never pins persistent state.
pub struct ModuleRef<M: ModuleMemory> {
    identity: Identity,
    pointer: usize,
    binding_epoch: u64,
    marker: PhantomData<fn() -> M>,
}
impl<M: ModuleMemory> Copy for ModuleRef<M> {}
impl<M: ModuleMemory> Clone for ModuleRef<M> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<M: ModuleMemory> ModuleRef<M> {
    pub fn identity(&self) -> Identity {
        self.identity
    }
    pub fn read<'a>(
        &self,
        access: &'a impl Access,
        _key: &MemoryKey<M>,
    ) -> Result<Data<'a, M::Data>> {
        let cx = scope::context(access);
        let cell = cx.resolve::<M>(*self)?;
        // SAFETY: resolve checks the live slot before constructing this pointer;
        // retirement waits until the shared frame ends, and the guard cannot escape.
        let cell = unsafe { &*(std::ptr::with_exposed_provenance::<PhysicalModule<M>>(cell)) };
        let value = if cx.read_only() {
            // SAFETY: this Context exposes only ReadScope, and Active rejects
            // every nested root frame, including those of another Store. No
            // Scope or conversion can coexist with these shared references.
            // The ordinary live-loan fence still prevents frame completion
            // with a forgotten Data guard. Check the existing RefCell state so
            // even a preexisting mutable loan rejects before exposing Data.
            DataValue::ReadOnly(
                unsafe { cell.data.try_borrow_unguarded() }.map_err(|_| Error::Borrowed)?,
            )
        } else {
            // Read access in a write frame must exclude later writes through
            // another service binding, so it retains the dynamic borrow.
            DataValue::Borrowed(cell.data.try_borrow().map_err(|_| Error::Borrowed)?)
        };
        cx.loan();
        Ok(Data { value, cx })
    }
    pub fn write<'a>(
        &self,
        access: &'a Scope<'_>,
        _key: &MemoryKey<M>,
    ) -> Result<DataMut<'a, M::Data>> {
        let cx = access.cx;
        let cell = cx.resolve::<M>(*self)?;
        // SAFETY: same frame/lifetime invariant as read. Scope is write-only.
        let cell = unsafe { &*(std::ptr::with_exposed_provenance::<PhysicalModule<M>>(cell)) };
        let value = cell.data.try_borrow_mut().map_err(|_| Error::Borrowed)?;
        cx.loan();
        Ok(DataMut { value, cx })
    }
    pub fn children<'a>(
        &self,
        access: &'a impl Access,
        _key: &MemoryKey<M>,
    ) -> Result<Children<'a, M::Children>> {
        let cx = scope::context(access);
        let cell = cx.resolve::<M>(*self)?;
        // SAFETY: the cell lives to frame end. Only an immutable projection is
        // exposed; every ownership mutation additionally needs a Scope.
        let value =
            unsafe { &(*(std::ptr::with_exposed_provenance::<PhysicalModule<M>>(cell))).children };
        cx.loan();
        Ok(Children { value, cx })
    }
}

pub struct Data<'a, T> {
    value: DataValue<'a, T>,
    cx: &'a scope::Context<'a>,
}
enum DataValue<'a, T> {
    ReadOnly(&'a T),
    Borrowed(Ref<'a, T>),
}
impl<T> Deref for Data<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        match &self.value {
            DataValue::ReadOnly(value) => value,
            DataValue::Borrowed(value) => value,
        }
    }
}
impl<T> Drop for Data<'_, T> {
    fn drop(&mut self) {
        self.cx.unloan();
    }
}
pub struct DataMut<'a, T> {
    value: RefMut<'a, T>,
    cx: &'a scope::Context<'a>,
}
impl<T> Deref for DataMut<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.value
    }
}
impl<T> DerefMut for DataMut<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.value
    }
}
impl<T> Drop for DataMut<'_, T> {
    fn drop(&mut self) {
        self.cx.unloan();
    }
}
/// Owning groups have no mutable projection, even in an update:
/// ```compile_fail
/// use cdk_rsx_store::*;
/// fn move_owners<M: ModuleMemory>(actor: &Actor<M>, key: &MemoryKey<M>) {
///     actor.with(|cx,root| {
///         let mut children = root.children(cx,key)?;
///         let _stolen = std::mem::take(&mut *children);
///         Ok(())
///     }).unwrap();
/// }
/// ```
pub struct Children<'a, T> {
    value: &'a T,
    cx: &'a scope::Context<'a>,
}
impl<T> Deref for Children<'_, T> {
    type Target = T;
    fn deref(&self) -> &T {
        self.value
    }
}
impl<T> Drop for Children<'_, T> {
    fn drop(&mut self) {
        self.cx.unloan();
    }
}

/// A typed active-root service owner; the retained store owns the actual root.
/// Dropping/rebuilding Actor changes no persistent reference counts.
/// Read-only access cannot mutate Data or child ownership, and typed guards
/// cannot leave the shared root frame:
/// ```compile_fail
/// use cdk_rsx_store::*;
/// fn mutate_query<M: ModuleMemory>(actor: &Actor<M>, key: &MemoryKey<M>) {
///     actor.read(|cx,root| {
///         let mut data = root.read(cx,key)?;
///         let _write = &mut *data;
///         Ok(())
///     }).unwrap();
/// }
/// ```
/// ```compile_fail
/// use cdk_rsx_store::*;
/// fn query_detach<M: ModuleMemory>(slot: &ChildSlot<M>, cx: &ReadScope<'_>) {
///     slot.clear(cx).unwrap();
/// }
/// ```
/// ```compile_fail
/// use cdk_rsx_store::*;
/// fn escape<M: ModuleMemory>(actor: &Actor<M>, key: &MemoryKey<M>) {
///     let _escaped = actor.read(|cx,root| root.read(cx,key));
/// }
/// ```
/// ```compile_fail
/// use cdk_rsx_store::*;
/// fn delayed_access<M: ModuleMemory>(actor: &Actor<M>, key: &MemoryKey<M>) {
///     let _future = actor.read(|cx,root| Ok(async move {
///         let data = root.read(cx,key).unwrap();
///         std::future::pending::<()>().await;
///         drop(data);
///     }));
/// }
/// ```
pub struct Actor<M: ModuleMemory> {
    store: Store,
    root: ModuleRef<M>,
}
impl<M: ModuleMemory> Actor<M> {
    pub fn root(&self) -> ModuleRef<M> {
        self.root
    }
    pub fn store(&self) -> &Store {
        &self.store
    }
    pub fn read<R>(
        &self,
        f: impl for<'s> FnOnce(&ReadScope<'s>, ModuleRef<M>) -> Result<R>,
    ) -> Result<R> {
        self.store.read(|cx| f(cx, self.root))
    }
    pub fn with<R>(
        &self,
        f: impl for<'s> FnOnce(&Scope<'s>, ModuleRef<M>) -> Result<R>,
    ) -> Result<R> {
        self.store.with(|cx| f(cx, self.root))
    }
    pub fn upgrade<N: ModuleMemory>(
        self,
        old_key: &MemoryKey<M>,
        new_key: &MemoryKey<N>,
        data: impl for<'s> FnOnce(&Upgrade<'s>, M::Data) -> Result<N::Data>,
        children: impl for<'s> FnOnce(&Upgrade<'s>, &M::Children, &N::Children) -> Result<()>,
    ) -> Result<Actor<N>> {
        let root = self
            .store
            .upgrade_root(self.root, old_key, new_key, data, children)?;
        Ok(Actor {
            store: self.store,
            root,
        })
    }
}

/// No live root frame or typed view may cross a reset boundary.
pub fn assert_quiescent() {
    scope::assert_quiescent();
}

pub(crate) fn fatal(error: Error) -> ! {
    panic!("Store invariant: {error:?}")
}

/// Concise named ownership fields without giving callers mutable projections.
/// Individual fields may be ChildSlot, ChildMap, (), or another generated group.
#[macro_export]
macro_rules! module_children {
    ($(#[$attr:meta])* $vis:vis struct $name:ident { $($fvis:vis $field:ident : $ty:ty),* $(,)? }) => {
        $(#[$attr])* $vis struct $name { $($fvis $field: $ty),* }
        impl Default for $name { fn default() -> Self { Self { $($field: Default::default()),* } } }
        // SAFETY: the generated group delegates every attachment to its closed
        // field container; it exposes no mutable ownership projection.
        unsafe impl $crate::ModuleChildren for $name {
            unsafe fn bind_owner(&self, owner: $crate::Identity) -> $crate::Result<()> {
                $(unsafe { $crate::ModuleChildren::bind_owner(&self.$field, owner)?; })* Ok(())
            }
        }
        unsafe impl $crate::__private::CatalogGroup for $name {}
    }
}

#[cfg(test)]
mod tests;

pub const MODULE_POLICY: [u8; 32] = cdk_rsx_memory_abi::semantic_contract(
    "cdk-rsx-store-module-policy-v3",
    &[],
    &[
        cdk_rsx_store_derive::__package_policy!(),
        cdk_rsx_source_policy::source_policy!(
            "../Cargo.toml",
            "lib.rs",
            "backend.rs",
            "scope.rs",
            "children.rs",
            "catalog.rs",
            "binding.rs",
            "hylix.rs"
        ),
        cdk_rsx_platform::profile::__PROFILE_POLICY,
        // Native Store does not bind the executor's Wasm root control.
        #[cfg(target_family = "wasm")]
        cdk_rsx_executor::__ROOT_POLICY,
    ],
);
