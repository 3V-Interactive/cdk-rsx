//! Typed child modules stored behind ordinary durable handles.
use super::*;
use crate::codec::{combine_schema, hash_schema_name, to_bytes};
use crate::storage::{mutation, with_storage};
use crate::{Codec, FixedCodec, Storage};

/// A nested module's separately placed memory. This is an alias, not a root
/// registration: persist it in a parent record, map, or object to retain it.
/// The child shares its parent's allocation owner and write capability.
pub struct ModuleRef<R: MemoryContract> {
    object: Object<Versioned<R>>,
}

impl<R: MemoryContract> Copy for ModuleRef<R> {}
impl<R: MemoryContract> Clone for ModuleRef<R> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<R: MemoryContract> PartialEq for ModuleRef<R> {
    fn eq(&self, other: &Self) -> bool {
        self.object == other.object
    }
}
impl<R: MemoryContract> Eq for ModuleRef<R> {}
impl<R: MemoryContract> core::fmt::Debug for ModuleRef<R> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("ModuleRef").field(&self.resource()).finish()
    }
}

impl<R: MemoryContract> ModuleRef<R> {
    /// Construct child memory in the enclosing module's allocation scope.
    pub fn new<S: StoreWrite + ?Sized>(
        store: &mut S,
        init: impl FnOnce(&mut S) -> Result<R>,
    ) -> Result<Self> {
        Self::new_in(store, store.current_storage(), init)
    }

    /// Construct child memory and its resources in the selected storage. The
    /// choice is saved with the child resource; later updates recover it.
    /// Nested constructors can explicitly choose a different storage.
    pub fn new_in<S: StoreWrite + ?Sized>(
        store: &mut S,
        storage: Storage,
        init: impl FnOnce(&mut S) -> Result<R>,
    ) -> Result<Self> {
        let () = Self::VALIDATE;
        with_storage(store, storage, |store| {
            let value = init(store)?;
            Ok(Self {
                object: Object::new(store, Versioned(value))?,
            })
        })
    }

    /// Reconstruct a typed handle. Access checks the store, owner, schema and
    /// memory revision; constructing a handle does not assert it exists.
    pub const fn from_resource(resource: ResourceId) -> Self {
        Self {
            object: Object::from_resource(resource),
        }
    }

    pub const fn resource(&self) -> ResourceId {
        self.object.resource()
    }

    pub fn storage(&self, store: &(impl StoreRead + ?Sized)) -> Result<Storage> {
        store.storage(self.resource())
    }

    /// Decode a detached snapshot. Mutating that snapshot alone does not write
    /// back the child record; use `update` for owning-component mutations.
    pub fn get(&self, store: &(impl StoreRead + ?Sized)) -> Result<R> {
        Ok(self.object.get(store)?.0)
    }

    pub(crate) fn read_projected<T>(
        &self,
        store: &(impl StoreRead + ?Sized),
        decode: impl FnOnce(&[u8]) -> Result<T>,
    ) -> Result<T> {
        self.object.read_with(store, decode)
    }

    pub(crate) fn read_object_field<T: Codec>(
        &self,
        store: &(impl StoreRead + ?Sized),
        offset: usize,
    ) -> Result<T> {
        self.object.read_object_field(store, offset)
    }

    pub(crate) fn read_object_field_with<T: Codec, U>(
        &self,
        store: &(impl StoreRead + ?Sized),
        offset: usize,
        decode: impl FnOnce(&[u8]) -> Result<U>,
    ) -> Result<U> {
        self.object
            .read_object_field_with::<T, U>(store, offset, decode)
    }

    pub(crate) fn write_object_field<T: Codec>(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        offset: usize,
        value: &T,
    ) -> Result<()> {
        self.object.write_object_field(store, offset, value)
    }

    pub fn read<S: StoreRead + ?Sized, T>(
        &self,
        store: &S,
        read: impl FnOnce(&S, &R) -> Result<T>,
    ) -> Result<T> {
        read(store, &self.get(store)?)
    }

    /// Run the child owner's commit hook inside the caller's write scope.
    /// Newly created resources inherit this child's saved placement. Child
    /// changes and root writeback share the same error/rollback boundary.
    pub fn update<S: StoreWrite + ?Sized, T>(
        &self,
        store: &mut S,
        update: impl FnOnce(&mut S, &mut R) -> Result<T>,
    ) -> Result<T> {
        mutation(store, |store| {
            let storage = self.storage(store)?;
            with_storage(store, storage, |store| {
                let mut value = self.get(store)?;
                let original = to_bytes(&value)?;
                let result = update(store, &mut value)?;
                if to_bytes(&value)? != original {
                    self.object.set(store, Versioned(value))?;
                }
                Ok(result)
            })
        })
    }

    pub(crate) fn edit_record<T>(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        edit: impl FnOnce(&mut R) -> Result<T>,
    ) -> Result<T> {
        self.object.edit(store, |value| edit(&mut value.0))
    }

    /// Retire an unpinned child record. Reclamation releases its outgoing pins;
    /// application policy must explicitly retire discarded descendant resources.
    pub fn retire(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        self.object.retire(store)
    }

    /// Dispose this module's reachable resources in bounded maintenance turns.
    /// Other persistent aliases keep shared resources alive until their final
    /// release. A disposal request never invalidates a still-pinned module.
    pub fn dispose(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        self.object.dispose(store)
    }
}

// Reuse the object's bounded encoding, refcounting and resizing machinery while
// checking semantic child revisions as well as the record's structural schema.
struct Versioned<R: MemoryContract>(R);
impl<R: MemoryContract> Codec for Versioned<R> {
    const CONTRACT: crate::codec::ContractId = crate::codec::ContractHash::codec(
        "module-memory",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .u64(R::VERSION as u64)
    .child(R::OBJECT_CONTRACT)
    .finish();
    const SCHEMA: u64 = combine_schema(
        combine_schema(hash_schema_name("icrustmem.module-memory"), R::SCHEMA),
        R::VERSION as u64,
    );
    const MAX_SIZE: usize = R::MAX_SIZE;
    const OBJECT_SIZE: Option<usize> = R::OBJECT_SIZE;
    const OBJECT_PREFIX_SIZE: usize = R::OBJECT_PREFIX_SIZE;
    const OBJECT_MAX_SIZE: usize = R::OBJECT_MAX_SIZE;
    const OBJECT_ALIGN: usize = R::OBJECT_ALIGN;
    const OBJECT_CONTRACT: crate::codec::ContractId =
        crate::codec::object::hash("versioned-module", Self::OBJECT_SIZE, Self::OBJECT_ALIGN)
            .u64(R::VERSION as u64)
            .child(R::OBJECT_CONTRACT)
            .finish();
    const REFERENCE_DEPTH: Option<u32> = R::REFERENCE_DEPTH;
    const VALIDATE: () = {
        assert!(R::VERSION > 0, "memory version must be positive");
        crate::codec::validate_codec::<R>();
    };
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.0.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        Ok(Self(R::decode(bytes)?))
    }
    fn encode_object(&self, bytes: &mut [u8]) -> Result<()> {
        self.0.encode_object(bytes)
    }
    fn encode_object_variable(&self, bytes: &mut Vec<u8>) -> Result<()> {
        self.0.encode_object_variable(bytes)
    }
    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Ok(Self(R::decode_object(bytes)?))
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        self.0.visit_references(visitor);
    }
}

impl<R: MemoryContract> Codec for ModuleRef<R> {
    const CONTRACT: crate::codec::ContractId = crate::codec::ContractHash::codec(
        "module-handle",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .child(<Object<Versioned<R>>>::CONTRACT)
    .finish();
    const SCHEMA: u64 = combine_schema(
        hash_schema_name("icrustmem.module-handle"),
        <Object<Versioned<R>>>::SCHEMA,
    );
    const MAX_SIZE: usize = ResourceId::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(ResourceId::SIZE);
    const OBJECT_ALIGN: usize = 8;
    const REFERENCE_DEPTH: Option<u32> = <Object<Versioned<R>> as Codec>::REFERENCE_DEPTH;
    const VALIDATE: () = <Versioned<R> as Codec>::VALIDATE;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        self.resource().encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        Ok(Self::from_resource(ResourceId::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.resource().encode_fixed(out)
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        visitor(self.resource());
    }
}
impl<R: MemoryContract> FixedCodec for ModuleRef<R> {
    const SIZE: usize = ResourceId::SIZE;
}
