//! One bounded mutable value behind a durable identity.
//!
//! Cell supplies collection-facing operations over the Store's shared typed
//! object engine. A saved handle retains its value; copying a transient handle
//! does not. The last detached attachment schedules retirement at scope end.
use cdk_rsx_store::codec::ContractId;
use cdk_rsx_store::object::Object;
use cdk_rsx_store::{Codec, FixedCodec, ResourceId, Result, StoreRead, StoreWrite};

/// A separately mutable persistent value. Reads return an owned snapshot.
#[repr(transparent)]
pub struct Cell<T: Codec>(Object<T>);

impl<T: Codec> Copy for Cell<T> {}
impl<T: Codec> Clone for Cell<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Codec> PartialEq for Cell<T> {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
    }
}
impl<T: Codec> Eq for Cell<T> {}
impl<T: Codec> core::fmt::Debug for Cell<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Cell").field(&self.resource()).finish()
    }
}

impl<T: Codec> Cell<T> {
    pub const KIND: u32 = Object::<T>::KIND;

    /// Initialize a cell. A persistent mutation failure traps the execution.
    #[inline]
    pub fn new(store: &mut (impl StoreWrite + ?Sized), value: T) -> Result<Self> {
        Object::new(store, value).map(Self)
    }
    /// Reconstruct a typed identity; access checks its owner and stored contract.
    pub const fn from_resource(resource: ResourceId) -> Self {
        Self(Object::from_resource(resource))
    }
    pub const fn resource(&self) -> ResourceId {
        self.0.resource()
    }
    #[inline]
    pub fn get(&self, store: &(impl StoreRead + ?Sized)) -> Result<T> {
        self.0.get(store)
    }
    /// Replace the value, reusing its allocation when the encoding fits.
    #[inline]
    pub fn set(&self, store: &mut (impl StoreWrite + ?Sized), value: T) -> Result<()> {
        self.0.set(store, value)
    }
    /// Replace the saved value and return its previous owned snapshot.
    /// The returned snapshot does not retain referenced resources by itself;
    /// reattach any moved handles before the enclosing write scope ends.
    #[inline]
    pub fn replace(&self, store: &mut (impl StoreWrite + ?Sized), value: T) -> Result<T> {
        self.0
            .edit(store, |current| Ok(core::mem::replace(current, value)))
    }
    /// Edit an owned snapshot and save it when the callback succeeds.
    #[inline]
    pub fn edit<R>(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        edit: impl FnOnce(&mut T) -> Result<R>,
    ) -> Result<R> {
        self.0.edit(store, edit)
    }
    /// Schedule bounded reclamation and release the value's saved references.
    #[inline]
    pub fn retire(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        self.0.retire(store)
    }
    /// Request bounded disposal of this cell and its referenced descendants.
    #[inline]
    pub fn dispose(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        self.0.dispose(store)
    }
    pub(crate) const fn object(self) -> Object<T> {
        self.0
    }
    pub(crate) const fn from_object(object: Object<T>) -> Self {
        Self(object)
    }
}

impl<T: Codec> Codec for Cell<T> {
    const SCHEMA: u64 = Object::<T>::SCHEMA;
    const MAX_SIZE: usize = Object::<T>::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Object::<T>::FIXED_SIZE;
    const OBJECT_SIZE: Option<usize> = Object::<T>::OBJECT_SIZE;
    const OBJECT_PREFIX_SIZE: usize = Object::<T>::OBJECT_PREFIX_SIZE;
    const OBJECT_MAX_SIZE: usize = Object::<T>::OBJECT_MAX_SIZE;
    const OBJECT_ALIGN: usize = Object::<T>::OBJECT_ALIGN;
    const OBJECT_CONTRACT: ContractId = Object::<T>::OBJECT_CONTRACT;
    const CONTRACT: ContractId = Object::<T>::CONTRACT;
    const REFERENCE_DEPTH: Option<u32> = Object::<T>::REFERENCE_DEPTH;
    const VALIDATE: () = Object::<T>::VALIDATE;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Object::decode(bytes).map(Self)
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_fixed(out)
    }
    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.0.encode_object(out)
    }
    fn encode_object_variable(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode_object_variable(out)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Object::decode_object(bytes).map(Self)
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        self.0.visit_references(visitor)
    }
}
impl<T: Codec> FixedCodec for Cell<T> {
    const SIZE: usize = Object::<T>::SIZE;
}
