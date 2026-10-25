//! Transient service bindings and short, execution-scoped memory access.
//!
//! On a `Bindings` service, a private `memory: Memory<Mem::State>` field
//! generates `Service::bind(memory: Mem::MemoryHandle, deps...)` in field order.
//! The companion handle's `inner: ModuleRef<State>` must be visible inside the
//! owning module. Its generated View has a private `memory: StateView<A>` field,
//! so operations use generated field methods or `get`/`edit` directly.
//! Binding constructs no persistent object and performs no storage access.
//! Other service dependencies retain borrowed view getters; `#[binding(value)]`
//! returns a borrowed transient value. Without a `Memory<T>` field, `Bindings`
//! leaves constructor composition to the application, as for actor roots.
//! Import this service wrapper from `cdk_rsx_store::binding::Memory`; the crate's
//! top-level `Memory` is the low-level byte-memory backend trait.
//!
//! Persistent edges own data. These views only lend access; copying a view never
//! pins a resource. All writes in one actor call share caches and deferred disposal.
use crate::collections::cell::Cell;
use crate::module::{Module, ModuleRef};
use crate::storage::{Read, Write};
use crate::{Codec, Memory as BackendMemory, MemoryContract, Result, Store, StoreRead, StoreWrite};
use std::{cell::RefCell, rc::Rc};

mod private {
    pub trait Sealed {}
}

/// Infrastructure key: ordinary services cannot obtain raw Store capabilities.
#[doc(hidden)]
pub struct AccessKey(());
const KEY: AccessKey = AccessKey(());

pub trait Access: private::Sealed + Copy {
    type Reader: StoreRead;
    #[doc(hidden)]
    fn read<T>(self, key: AccessKey, f: impl FnOnce(&Self::Reader) -> Result<T>) -> Result<T>;
    /// Internal authority to reuse admitted facts for this whole access scope.
    /// Updates intentionally receive no such authority: another service may
    /// mutate their Store between separate read calls.
    #[doc(hidden)]
    fn immutable_scope(self, key: AccessKey) -> Option<ImmutableScope<Self>>;
}
pub trait MutAccess: Access {
    type Writer: StoreWrite;
    #[doc(hidden)]
    fn write<T>(self, key: AccessKey, f: impl FnOnce(&mut Self::Writer) -> Result<T>) -> Result<T>;
}

/// Sealed proof that an access capability excludes Store mutation throughout
/// its lifetime. It carries that exact capability rather than a transferable
/// flag or a raw Store pointer. Only immutable query bindings can construct it.
///
/// ```compile_fail
/// use cdk_rsx_store::binding::{Access, ImmutableScope};
/// fn forge<A: Access>(access: A) -> ImmutableScope<A> {
///     ImmutableScope { access }
/// }
/// ```
///
/// ```compile_fail
/// use cdk_rsx_store::binding::{Access, AccessKey};
/// fn acquire<A: Access>(access: A) {
///     let _ = access.immutable_scope(AccessKey(()));
/// }
/// ```
#[doc(hidden)]
pub struct ImmutableScope<A: Access> {
    access: A,
}
impl<A: Access> Copy for ImmutableScope<A> {}
impl<A: Access> Clone for ImmutableScope<A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<A: Access> ImmutableScope<A> {
    pub(crate) fn read<T>(self, f: impl FnOnce(&A::Reader) -> Result<T>) -> Result<T> {
        self.access.read(KEY, f)
    }
}

pub struct Query<'a, 's, M: BackendMemory> {
    read: &'a Read<'s, M>,
}
pub struct Update<'a, 'w, 's, M: BackendMemory> {
    write: &'a RefCell<&'w mut Write<'s, M>>,
}
impl<M: BackendMemory> Copy for Query<'_, '_, M> {}
impl<M: BackendMemory> Clone for Query<'_, '_, M> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<M: BackendMemory> Copy for Update<'_, '_, '_, M> {}
impl<M: BackendMemory> Clone for Update<'_, '_, '_, M> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<M: BackendMemory> private::Sealed for Query<'_, '_, M> {}
impl<M: BackendMemory> private::Sealed for Update<'_, '_, '_, M> {}
impl<'s, M: BackendMemory> Access for Query<'_, 's, M> {
    type Reader = Read<'s, M>;
    fn read<T>(self, _: AccessKey, f: impl FnOnce(&Self::Reader) -> Result<T>) -> Result<T> {
        f(self.read)
    }
    fn immutable_scope(self, _: AccessKey) -> Option<ImmutableScope<Self>> {
        Some(ImmutableScope { access: self })
    }
}
impl<'s, M: BackendMemory> Access for Update<'_, '_, 's, M> {
    type Reader = Write<'s, M>;
    fn read<T>(self, _: AccessKey, f: impl FnOnce(&Self::Reader) -> Result<T>) -> Result<T> {
        let frame = self.write.borrow();
        f(&frame)
    }
    fn immutable_scope(self, _: AccessKey) -> Option<ImmutableScope<Self>> {
        None
    }
}
impl<'s, M: BackendMemory> MutAccess for Update<'_, '_, 's, M> {
    type Writer = Write<'s, M>;
    fn write<T>(self, _: AccessKey, f: impl FnOnce(&mut Self::Writer) -> Result<T>) -> Result<T> {
        let mut frame = self.write.borrow_mut();
        f(&mut frame)
    }
}

/// A startup object lends lightweight views; its dependencies are never rebuilt.
pub trait Binding {
    type View<'a, A: Access>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A>;
}
impl<B: Binding> Binding for Rc<B> {
    type View<'a, A: Access>
        = B::View<'a, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        (**self).view(access)
    }
}

/// A service's typed memory identity, with no storage borrow or decoded record.
///
/// Declare a private `Memory<Mem::State>` field under `#[derive(Bindings)]`.
/// The derive accepts `Mem::MemoryHandle` in the generated constructor and lends
/// a private generated field view over [`Bound`] in the service's scoped view. Keep using the opaque
/// `MemoryHandle` for persistent parent attachments; this wrapper is transient.
/// It has no codec, raw-handle getter or lifetime pin.
pub struct Memory<R: MemoryContract> {
    module: ModuleRef<R>,
}
impl<R: MemoryContract> Copy for Memory<R> {}
impl<R: MemoryContract> Clone for Memory<R> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<R: MemoryContract> Memory<R> {
    /// Generated owner-local binding from an already unwrapped module identity.
    #[doc(hidden)]
    pub fn from_module(module: ModuleRef<R>) -> Self {
        Self { module }
    }
}
impl<R: MemoryContract> Binding for Memory<R> {
    type View<'a, A: Access>
        = Bound<R, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Bound<R, A> {
        self.module.view(access)
    }
}

/// Runtime actor binding. Only its persistent root survives an upgrade.
pub struct Actor<R: MemoryContract, B: Binding> {
    root: Module<R>,
    bindings: B,
}
impl<R: MemoryContract, B: Binding> Actor<R, B> {
    pub fn bind<M: BackendMemory>(
        store: &Store<M>,
        root: Module<R>,
        bind: impl FnOnce(Module<R>, &R) -> Result<B>,
    ) -> Result<Self> {
        let bindings = root.read(store, |_, memory| bind(root, memory))?;
        Ok(Self { root, bindings })
    }
    pub fn bindings(&self) -> &B {
        &self.bindings
    }
    pub fn read<'b, M: BackendMemory, T>(
        &'b self,
        store: &Store<M>,
        f: impl for<'a, 's> FnOnce(B::View<'b, Query<'a, 's, M>>) -> Result<T>,
    ) -> Result<T> {
        store.read(self.root.owner(), |read| {
            self.root.check_access(read)?;
            f(self.bindings.view(Query { read }))
        })
    }
    pub fn update<'b, M: BackendMemory, T>(
        &'b self,
        store: &mut Store<M>,
        f: impl for<'a, 'w, 's> FnOnce(B::View<'b, Update<'a, 'w, 's, M>>) -> Result<T>,
    ) -> Result<T> {
        store.write(self.root.owner(), |write| {
            self.root.check_access(write)?;
            write.reclaim_step(8)?;
            let frame = RefCell::new(write);
            // Domain rejection is not a storage failure. Finalize attachments
            // even when the domain returns Err; callers may explicitly trap.
            Ok(f(self.bindings.view(Update { write: &frame })))
        })?
    }
}

enum Target<R: MemoryContract> {
    Root(Module<R>),
    Child(ModuleRef<R>),
}
impl<R: MemoryContract> Copy for Target<R> {}
impl<R: MemoryContract> Clone for Target<R> {
    fn clone(&self) -> Self {
        *self
    }
}
pub struct Bound<R: MemoryContract, A: Access> {
    target: Target<R>,
    access: A,
}
impl<R: MemoryContract, A: Access> Copy for Bound<R, A> {}
impl<R: MemoryContract, A: Access> Clone for Bound<R, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<R: MemoryContract> Binding for Module<R> {
    type View<'a, A: Access>
        = Bound<R, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Bound<R, A> {
        Bound {
            target: Target::Root(*self),
            access,
        }
    }
}
impl<R: MemoryContract> Binding for ModuleRef<R> {
    type View<'a, A: Access>
        = Bound<R, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Bound<R, A> {
        Bound {
            target: Target::Child(*self),
            access,
        }
    }
}
impl<R: MemoryContract, A: Access> Bound<R, A> {
    pub fn get(self) -> Result<R> {
        self.access.read(KEY, |read| match self.target {
            Target::Root(root) => root.read_record(read),
            Target::Child(child) => child.get(read),
        })
    }
    /// Generated owner-local field access. The decoder checks record framing
    /// and decodes only its selected field; no persistent byte borrow escapes.
    #[doc(hidden)]
    pub fn project<T: MemoryField>(
        self,
        decode: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T::Projection<A>> {
        let value = self.access.read(KEY, |read| match self.target {
            Target::Root(root) => root.read_projected(read, decode),
            Target::Child(child) => child.read_projected(read, decode),
        })?;
        Ok(value.into_projection(self.access))
    }
    /// Generated fixed-prefix projection, with a canonical codec fallback for
    /// variable fields. Fixed fields also project from mixed object records.
    #[doc(hidden)]
    pub fn project_layout<T: MemoryField>(
        self,
        offset: Option<usize>,
        decode: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T::Projection<A>> {
        let Some(offset) = offset else {
            return self.project(decode);
        };
        let value: T = self.access.read(KEY, |read| match self.target {
            Target::Root(root) => root.read_object_field(read, offset),
            Target::Child(child) => child.read_object_field(read, offset),
        })?;
        Ok(value.into_projection(self.access))
    }
    pub fn bind<H: Copy>(self, handle: H) -> Collection<H, A> {
        Collection {
            handle,
            access: self.access,
        }
    }
    pub fn service<'b, B: Binding>(self, service: &'b B) -> B::View<'b, A> {
        service.view(self.access)
    }
}

impl<R: MemoryContract, A: MutAccess> Bound<R, A> {
    /// Generated field replacement. Fixed fields write their compiled slot and
    /// adjust only that field's retaining occurrences. Variable fields repack.
    #[doc(hidden)]
    pub fn replace_field<T: Codec>(
        self,
        offset: Option<usize>,
        value: T,
        replace: impl FnOnce(&mut R, T),
    ) -> Result<()> {
        if let Some(offset) = offset.filter(|_| T::OBJECT_SIZE.is_some()) {
            return self.access.write(KEY, |write| match self.target {
                Target::Root(root) => root.write_object_field(write, offset, &value),
                Target::Child(child) => child.write_object_field(write, offset, &value),
            });
        }
        self.edit(|record| {
            replace(record, value);
            Ok(())
        })
    }
}
impl<R: MemoryContract, A: MutAccess> Bound<R, A> {
    /// Pure record edit. A nested memory operation is rejected by the execution
    /// borrow guard, preventing stale snapshot writeback.
    pub fn edit<T>(self, edit: impl FnOnce(&mut R) -> Result<T>) -> Result<T> {
        self.access.write(KEY, |write| match self.target {
            Target::Root(root) => root.edit_record(write, edit),
            Target::Child(child) => child.edit_record(write, edit),
        })
    }
    /// Trusted module constructor: publish the returned handle before the
    /// shared execution ends. The child's saved placement is restored.
    pub fn create<H>(self, create: impl FnOnce(&mut A::Writer) -> Result<H>) -> Result<H> {
        self.access.write(KEY, |write| {
            let storage = match self.target {
                Target::Root(root) => root.record_storage(write)?,
                Target::Child(child) => child.storage(write)?,
            };
            crate::storage::with_storage(write, storage, create)
        })
    }
    pub fn reclaim(self, budget: usize) -> Result<usize> {
        self.access.write(KEY, |write| write.reclaim_step(budget))
    }
}

pub struct Collection<H, A: Access> {
    handle: H,
    access: A,
}
impl<H: Copy, A: Access> Copy for Collection<H, A> {}
impl<H: Copy, A: Access> Clone for Collection<H, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<H, A: Access> Collection<H, A> {
    pub fn bind<T: Copy>(&self, handle: T) -> Collection<T, A> {
        Collection {
            handle,
            access: self.access,
        }
    }
}
impl<T: Codec, A: Access> Collection<Cell<T>, A> {
    pub fn get(&self) -> Result<T> {
        self.access.read(KEY, |read| self.handle.get(read))
    }
}
impl<T: Codec, A: MutAccess> Collection<Cell<T>, A> {
    pub fn set(&self, value: T) -> Result<()> {
        self.access
            .write(KEY, |write| self.handle.set(write, value))
    }
    pub fn edit<TOut>(&self, edit: impl FnOnce(&mut T) -> Result<TOut>) -> Result<TOut> {
        self.access
            .write(KEY, |write| self.handle.edit(write, edit))
    }
}

mod collections;
mod fields;
pub use collections::MapCursor;
pub use fields::MemoryField;
