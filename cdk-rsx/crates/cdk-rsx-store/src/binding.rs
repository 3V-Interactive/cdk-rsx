//! Borrowed service views over one actor access frame.
//!
//! Bind a service once with its owner's private memory key. Each endpoint lends
//! the existing service its root frame; projecting another service reuses that
//! frame. These helpers never open a scope, allocate, clone a service Rc or pin
//! a module. No view or data guard can cross the frame's boundary.

use crate::{Access, Children, Data, DataMut, MemoryKey, ModuleMemory, ModuleRef, Result, Scope};

pub mod transition;

mod actor_type {
    pub trait Sealed {}
    impl<M: crate::ModuleMemory> Sealed for crate::Actor<M> {}
}

/// Type projection used by generated root services. Only an actual Actor can
/// supply this association; aliases preserve the underlying type proof.
/// ```compile_fail
/// use cdk_rsx_store::{ModuleMemory, binding::ActorMemory};
/// struct Pretend<M: ModuleMemory>(std::marker::PhantomData<M>);
/// impl<M: ModuleMemory> ActorMemory for Pretend<M> { type Memory = M; }
/// ```
#[doc(hidden)]
pub trait ActorMemory: actor_type::Sealed {
    type Memory: ModuleMemory;
}
impl<M: ModuleMemory> ActorMemory for crate::Actor<M> {
    type Memory = M;
}

/// Static root certificate generated from a service's actual Actor field.
/// It exposes no access to the actor or its Store.
///
/// # Safety
/// Memory must be the module type of the Actor used by this service's scoped
/// read/with methods. Admission uses its complete catalog before opening saved
/// pointers. Implement through `#[cdk_rsx::service(actor = field)]`.
pub unsafe trait RootService: Service {
    type Memory: ModuleMemory;
}
// SAFETY: sharing a service preserves its actor and static memory association.
unsafe impl<S: RootService + ?Sized> RootService for std::rc::Rc<S> {
    type Memory = S::Memory;
}

/// A service lends a statically typed view of itself in the caller's existing
/// actor frame. Implementations must not open a frame or acquire ownership.
pub trait Service {
    type View<'a, A: Access + 'a>
    where
        Self: 'a;
    fn view<'a, A: Access + 'a>(&'a self, access: &'a A) -> Self::View<'a, A>;
}
impl<S: Service + ?Sized> Service for std::rc::Rc<S> {
    type View<'a, A: Access + 'a>
        = S::View<'a, A>
    where
        Self: 'a;
    #[inline]
    fn view<'a, A: Access + 'a>(&'a self, access: &'a A) -> Self::View<'a, A> {
        (**self).view(access)
    }
}

/// A transient service's binding to its own opaque module memory.
///
/// The owner keeps both this field and its MemoryKey private. Sharing a service
/// exposes its public methods, not its memory or its permission to mutate it.
/// This binding does not implement NyxusData and is never persisted.
/// ```compile_fail
/// use cdk_rsx_store::{ModuleMemory, NyxusData, binding::Memory};
/// fn retained<T: NyxusData>() {}
/// fn save_service<M: ModuleMemory>() { retained::<Memory<M>>(); }
/// ```
pub struct Memory<M: ModuleMemory> {
    reference: ModuleRef<M>,
    key: &'static MemoryKey<M>,
}
impl<M: ModuleMemory> Memory<M> {
    pub const fn bind(reference: ModuleRef<M>, key: &'static MemoryKey<M>) -> Self {
        Self { reference, key }
    }

    #[inline]
    pub fn view<'a, A: Access>(&'a self, access: &'a A) -> MemoryView<'a, A, M> {
        MemoryView {
            memory: self,
            access,
        }
    }
}

/// A borrowed binding plus the current read or update capability.
///
/// Constructing or projecting a view performs no persistent access. The existing
/// module access primitive checks identity and borrowing when read/write runs.
/// Queries cannot acquire mutable views:
/// ```compile_fail
/// use cdk_rsx_store::{ModuleMemory, ReadScope, binding::Memory};
/// fn query_write<M: ModuleMemory>(memory: &Memory<M>, scope: &ReadScope) {
///     let view = memory.view(scope);
///     let _guard = view.write().unwrap();
/// }
/// ```
/// Even an unused view cannot escape its actor frame:
/// ```compile_fail
/// use cdk_rsx_store::{Actor, ModuleMemory, binding::Memory};
/// fn escape<M: ModuleMemory>(actor: &Actor<M>, memory: &Memory<M>) {
///     let _view = actor.read(|scope, _| Ok(memory.view(scope))).unwrap();
/// }
/// ```
pub struct MemoryView<'a, A: Access, M: ModuleMemory> {
    memory: &'a Memory<M>,
    access: &'a A,
}
impl<A: Access, M: ModuleMemory> Copy for MemoryView<'_, A, M> {}
impl<A: Access, M: ModuleMemory> Clone for MemoryView<'_, A, M> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<'a, A: Access, M: ModuleMemory> MemoryView<'a, A, M> {
    #[inline]
    pub fn access(&self) -> &'a A {
        self.access
    }
    #[inline]
    pub fn read(&self) -> Result<Data<'a, M::Data>> {
        self.memory.reference.read(self.access, self.memory.key)
    }

    #[inline]
    pub fn children(&self) -> Result<Children<'a, M::Children>> {
        self.memory.reference.children(self.access, self.memory.key)
    }

    /// Lend this same frame to another already-bound service's memory.
    #[inline]
    pub fn project<N: ModuleMemory>(&self, memory: &'a Memory<N>) -> MemoryView<'a, A, N> {
        memory.view(self.access)
    }
}
impl<'a, 's, M: ModuleMemory> MemoryView<'a, Scope<'s>, M> {
    #[inline]
    pub fn write(&self) -> Result<DataMut<'a, M::Data>> {
        self.memory.reference.write(self.access, self.memory.key)
    }

    /// Capability for owner-local create/move/attach operations. Queries have
    /// neither this method nor write(); ordinary business callers use services.
    #[inline]
    pub fn scope(&self) -> &'a Scope<'s> {
        self.access
    }
}
