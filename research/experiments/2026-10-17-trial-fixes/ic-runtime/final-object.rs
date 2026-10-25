//! Typed persistent objects for module records and collection implementations.
//!
//! This is the Store's shared record engine: allocation, compiled object layout,
//! field projection and retaining-edge bookkeeping. Application collections can
//! provide their own typed facade without duplicating this machinery.
//!
//! An object handle is an alias, not an owning Rust pointer. Persisting the handle
//! retains it through its codec reference visitor. The final detached attachment
//! schedules retirement at scope end. Trusted infrastructure may instead request
//! [`Object::retire`] explicitly.
use crate::codec::object;
use crate::storage::{BlockWrite, MAX_ALLOCATION, ObjectType, allocation_capacity, mutation};
use crate::{Codec, Error, FixedCodec, ResourceId, ResourceMeta, Result, StoreRead, StoreWrite};
use core::marker::PhantomData;
use std::collections::BTreeMap;

/// The shared storage primitive for a separately mutable persistent value.
/// The handle is cheap to copy even when
/// `T` is not `Copy`; reading produces a decoded, detached value.
pub struct Object<T: Codec> {
    resource: ResourceId,
    marker: PhantomData<fn() -> T>,
}

impl<T: Codec> Copy for Object<T> {}
impl<T: Codec> Clone for Object<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Codec> PartialEq for Object<T> {
    fn eq(&self, other: &Self) -> bool {
        self.resource == other.resource
    }
}
impl<T: Codec> Eq for Object<T> {}
impl<T: Codec> core::fmt::Debug for Object<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("Object").field(&self.resource).finish()
    }
}

impl<T: Codec> Object<T> {
    pub const KIND: u32 = 40;
    const VALUE_SCHEMA: u64 = object::schema::<T>();
    const VALUE_VALIDATE: () = {
        crate::codec::validate_codec::<T>();
        assert!(
            T::OBJECT_PREFIX_SIZE as u64 <= MAX_ALLOCATION,
            "Object object prefix exceeds allocation capacity"
        );
    };

    fn object_type() -> Option<ObjectType> {
        let () = Self::VALUE_VALIDATE;
        T::OBJECT_SIZE.map(|size| ObjectType {
            kind: Self::KIND,
            schema: Self::VALUE_SCHEMA,
            size,
        })
    }

    /// Create and initialize an object. A mutation failure traps the host execution.
    pub fn new(store: &mut (impl StoreWrite + ?Sized), value: T) -> Result<Self> {
        let () = Self::VALUE_VALIDATE;
        mutation(store, |store| {
            object::with_encoded(&value, |bytes| {
                let resource = match Self::REFERENCE_DEPTH {
                    Some(depth) => store.create_ranked(Self::KIND, Self::VALUE_SCHEMA, depth)?,
                    None => store.create(Self::KIND, Self::VALUE_SCHEMA)?,
                };
                let object = Self::from_resource(resource);
                let mut meta = store.meta(resource)?;
                for (target, count) in references(&value)? {
                    for _ in 0..count {
                        store.retain(object.resource, target)?;
                    }
                }
                if !bytes.is_empty() {
                    let block = store.alloc_initialized(
                        object.resource,
                        capacity::<T>(bytes.len())?,
                        bytes,
                    )?;
                    meta.root = Some(block);
                }
                meta.len = bytes.len() as u64;
                meta.revision = 1;
                store.set_meta(object.resource, meta)?;
                Ok(object)
            })
        })
    }

    /// Reconstruct a typed handle. Its owner, kind and schema are checked when
    /// accessing it; this function does not assert that the resource exists.
    pub const fn from_resource(resource: ResourceId) -> Self {
        Self {
            resource,
            marker: PhantomData,
        }
    }

    pub const fn resource(&self) -> ResourceId {
        self.resource
    }

    pub fn get(&self, store: &(impl StoreRead + ?Sized)) -> Result<T> {
        if let Some(layout) = Self::object_type() {
            return self.read_object_range(store, layout, 0, layout.size, T::decode_object);
        }
        let meta = self.metadata(store)?;
        self.read_value(store, &meta)
    }

    /// Trusted typed projections share the complete Object identity/length checks.
    pub(crate) fn read_with<R>(
        &self,
        store: &(impl StoreRead + ?Sized),
        decode: impl FnOnce(&[u8]) -> Result<R>,
    ) -> Result<R> {
        if T::OBJECT_SIZE.is_some() || T::OBJECT_PREFIX_SIZE != 0 {
            let value = self.get(store)?;
            return crate::codec::with_encoded(&value, decode);
        }
        let meta = self.metadata(store)?;
        self.decode_value(store, &meta, decode)
    }

    pub(crate) fn read_object_field<F: Codec>(
        &self,
        store: &(impl StoreRead + ?Sized),
        offset: usize,
    ) -> Result<F> {
        let size = F::OBJECT_SIZE.ok_or(Error::Codec("variable object field"))?;
        self.check_prefix_range(offset, size)?;
        if let Some(layout) = Self::object_type() {
            return self.read_object_range(store, layout, offset, size, F::decode_object);
        }
        let meta = self.metadata(store)?;
        match meta.root {
            Some(block) => crate::storage::read_block_with(
                store,
                self.resource,
                block,
                offset as u64,
                size,
                F::decode_object,
            ),
            None if size == 0 => F::decode_object(&[]),
            None => Err(Error::Corrupt("cell object prefix missing")),
        }
    }

    fn read_object_range<R>(
        &self,
        store: &(impl StoreRead + ?Sized),
        layout: ObjectType,
        offset: usize,
        len: usize,
        decode: impl FnOnce(&[u8]) -> Result<R>,
    ) -> Result<R> {
        let mut decode = Some(decode);
        let mut result = None;
        store.with_object_bytes(self.resource, layout, offset, len, &mut |bytes| {
            let decode = decode
                .take()
                .ok_or(Error::Corrupt("repeated object callback"))?;
            result = Some(decode(bytes)?);
            Ok(())
        })?;
        result.ok_or(Error::Corrupt("missing object callback"))
    }

    pub(crate) fn write_object_field<F: Codec>(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        offset: usize,
        value: &F,
    ) -> Result<()> {
        let size = F::OBJECT_SIZE.ok_or(Error::InvalidInput(
            "direct field write requires a fixed object field",
        ))?;
        self.check_prefix_range(offset, size)?;
        mutation(store, |store| {
            object::with_encoded(value, |bytes| {
                let old_refs = if F::REFERENCE_DEPTH == Some(0) {
                    BTreeMap::new()
                } else {
                    references(&self.read_object_field::<F>(store, offset)?)?
                };
                let new_refs = references(value)?;
                // The ledger counts occurrences for the complete resource. Only
                // this field's delta is applied: other fields may alias targets.
                for (&target, &count) in &new_refs {
                    for _ in old_refs.get(&target).copied().unwrap_or(0)..count {
                        store.retain(self.resource, target)?;
                    }
                }
                if let Some(layout) = Self::object_type() {
                    store.write_object_bytes(self.resource, layout, offset, bytes)?;
                } else {
                    let mut meta = self.metadata(store)?;
                    meta.revision = meta.revision.checked_add(1).ok_or(Error::Overflow)?;
                    let block = meta
                        .root
                        .ok_or(Error::Corrupt("cell object prefix missing"))?;
                    store.write_blocks(
                        self.resource,
                        &[BlockWrite {
                            block,
                            offset: offset as u64,
                            data: bytes,
                        }],
                        Some(meta),
                    )?;
                }
                for (&target, &count) in &old_refs {
                    for _ in new_refs.get(&target).copied().unwrap_or(0)..count {
                        store.release(self.resource, target)?;
                    }
                }
                Ok(())
            })
        })
    }

    fn check_prefix_range(&self, offset: usize, size: usize) -> Result<()> {
        let () = Self::VALUE_VALIDATE;
        if offset.checked_add(size).ok_or(Error::Bounds)? > T::OBJECT_PREFIX_SIZE {
            return Err(Error::Bounds);
        }
        Ok(())
    }

    /// Replace the value and adjust every retaining occurrence. An existing
    /// allocation is reused when the new encoding fits. A mutation failure traps
    /// execution; mutations never rely on `Drop`.
    pub fn set(&self, store: &mut (impl StoreWrite + ?Sized), value: T) -> Result<()> {
        mutation(store, |store| {
            object::with_encoded(&value, |bytes| {
                if T::REFERENCE_DEPTH == Some(0) {
                    if let Some(layout) = Self::object_type() {
                        return store.write_object_bytes(self.resource, layout, 0, bytes);
                    }
                }
                let meta = self.metadata(store)?;
                let old_refs = if T::REFERENCE_DEPTH == Some(0) {
                    // A compile-time leaf contract cannot hold persistent edges.
                    BTreeMap::new()
                } else {
                    references(&self.read_value(store, &meta)?)?
                };
                self.replace(store, meta, old_refs, references(&value)?, bytes)
            })
        })
    }

    fn replace(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        mut meta: ResourceMeta,
        old_refs: BTreeMap<ResourceId, usize>,
        new_refs: BTreeMap<ResourceId, usize>,
        bytes: &[u8],
    ) -> Result<()> {
        let revision = meta.revision.checked_add(1).ok_or(Error::Overflow)?;
        let old_block = meta.root;
        let mut initialized = false;
        let root = match (bytes.is_empty(), old_block) {
            (true, _) => None,
            (false, Some(block))
                if store.block_len(self.resource, block)? >= bytes.len() as u64 =>
            {
                Some(block)
            }
            (false, _) => {
                initialized = true;
                Some(store.alloc_initialized(self.resource, capacity::<T>(bytes.len())?, bytes)?)
            }
        };
        // Add pins before removing any old pins. Multiplicities are meaningful:
        // two fields referring to one target are two retaining occurrences.
        for (&target, &count) in &new_refs {
            let before = old_refs.get(&target).copied().unwrap_or(0);
            for _ in before..count {
                store.retain(self.resource, target)?;
            }
        }
        meta.root = root;
        meta.len = bytes.len() as u64;
        meta.revision = revision;
        if let Some(block) = root.filter(|_| !initialized) {
            store.write_blocks(
                self.resource,
                &[BlockWrite {
                    block,
                    offset: 0,
                    data: bytes,
                }],
                Some(meta),
            )?;
        } else {
            store.set_meta(self.resource, meta)?;
        }
        for (&target, &count) in &old_refs {
            let after = new_refs.get(&target).copied().unwrap_or(0);
            for _ in after..count {
                store.release(self.resource, target)?;
            }
        }
        if let Some(block) = old_block.filter(|block| Some(*block) != root) {
            store.free(self.resource, block)?;
        }
        Ok(())
    }

    /// Edit a detached bounded value and explicitly write it back on success.
    /// An error from `edit` itself performs no persistent writes and does not
    /// change persistent state. A writeback failure traps execution.
    pub fn edit<R>(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        edit: impl FnOnce(&mut T) -> Result<R>,
    ) -> Result<R> {
        let meta = self.metadata(store)?;
        let mut value = self.read_value(store, &meta)?;
        let old_refs = references(&value)?;
        let result = edit(&mut value)?;
        mutation(store, |store| {
            object::with_encoded(&value, |bytes| {
                if T::REFERENCE_DEPTH == Some(0) {
                    if let Some(layout) = Self::object_type() {
                        return store.write_object_bytes(self.resource, layout, 0, bytes);
                    }
                }
                self.replace(store, meta, old_refs, references(&value)?, bytes)
            })
        })?;
        Ok(result)
    }

    /// Schedule bounded reclamation of this object. Referenced children are
    /// unpinned by reclamation, not automatically retired with their parent.
    pub fn retire(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        mutation(store, |store| {
            self.metadata(store)?;
            store.retire(self.resource)
        })
    }

    /// Request bounded disposal of the object and its referenced descendants.
    /// A pinned object stays usable until its final retaining reference is released.
    pub fn dispose(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        mutation(store, |store| {
            self.metadata(store)?;
            store.dispose(self.resource)
        })
    }

    fn metadata(&self, store: &(impl StoreRead + ?Sized)) -> Result<ResourceMeta> {
        let meta = store.meta(self.resource)?;
        if meta.kind != Self::KIND {
            return Err(Error::WrongKind);
        }
        if meta.schema != Self::VALUE_SCHEMA {
            return Err(Error::SchemaMismatch);
        }
        if meta.len < T::OBJECT_PREFIX_SIZE as u64 || meta.len > T::OBJECT_MAX_SIZE as u64 {
            return Err(Error::Corrupt("cell value length"));
        }
        if meta.root.is_none() && meta.len != 0 {
            return Err(Error::Corrupt("cell root missing"));
        }
        Ok(meta)
    }

    fn read_value(&self, store: &(impl StoreRead + ?Sized), meta: &ResourceMeta) -> Result<T> {
        self.decode_value(store, meta, object::decode::<T>)
    }

    fn decode_value<R>(
        &self,
        store: &(impl StoreRead + ?Sized),
        meta: &ResourceMeta,
        decode: impl FnOnce(&[u8]) -> Result<R>,
    ) -> Result<R> {
        let len = usize::try_from(meta.len).map_err(|_| Error::Capacity)?;
        match meta.root {
            Some(block) => {
                crate::storage::read_block_with(store, self.resource, block, 0, len, decode)
            }
            None => decode(&[]),
        }
    }
}

fn capacity<T: Codec>(length: usize) -> Result<u64> {
    if let Some(size) = T::OBJECT_SIZE {
        return Ok(size as u64);
    }
    // Reserve initialized headroom within the smallest physical allocation
    // class. Rounding payload bytes before accounting for the block header can
    // unnecessarily double that class. Existing blocks still use block_len.
    Ok(allocation_capacity(length as u64)?.min(T::OBJECT_MAX_SIZE as u64))
}

fn references<T: Codec>(value: &T) -> Result<BTreeMap<ResourceId, usize>> {
    let mut counts = BTreeMap::<ResourceId, usize>::new();
    if T::REFERENCE_DEPTH == Some(0) {
        return Ok(counts);
    }
    let mut overflow = false;
    value.visit_references(&mut |target| {
        let count = counts.entry(target).or_default();
        match count.checked_add(1) {
            Some(next) => *count = next,
            None => overflow = true,
        }
    });
    if overflow {
        Err(Error::Overflow)
    } else {
        Ok(counts)
    }
}

// Module records and external Cell facades share one resource/handle contract.
// Extracting their storage engine does not introduce a second persisted format.
impl<T: Codec> Codec for Object<T> {
    const GRAPH: crate::codec::graph::ContractGraph = {
        crate::codec::graph::ContractGraph::new(
            &const {
                crate::codec::graph::ContractNode {
                    anchor: None,
                    value: crate::codec::graph::Shape {
                        local: crate::codec::ContractHash::codec("cell", 1, Self::MAX_SIZE, None)
                            .finish(),
                        children: &[ResourceId::GRAPH.value(), T::GRAPH.object()],
                    },
                    object: crate::codec::graph::Shape {
                        local: crate::codec::object::hash(
                            "cell-handle",
                            Self::OBJECT_SIZE,
                            Self::OBJECT_ALIGN,
                        )
                        .finish(),
                        children: &[ResourceId::GRAPH.object(), T::GRAPH.object()],
                    },
                }
            },
        )
    };
    const REFERENCE_GRAPH: crate::codec::graph::ReferenceGraph = {
        crate::codec::graph::ReferenceGraph::new(
            &const {
                crate::codec::graph::ReferenceNode {
                    anchor: None,
                    edges: Some(1),
                    children: &[T::REFERENCE_GRAPH],
                }
            },
        )
    };
    const SCHEMA: u64 = Self::GRAPH.schema();
    const CONTRACT: crate::codec::ContractId = Self::GRAPH.contract();
    const OBJECT_CONTRACT: crate::codec::ContractId = Self::GRAPH.object_contract();
    const REFERENCE_DEPTH: Option<u32> = Self::REFERENCE_GRAPH.depth();

    const MAX_SIZE: usize = ResourceId::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(ResourceId::SIZE);
    const OBJECT_ALIGN: usize = 8;

    const VALIDATE: () = Self::VALUE_VALIDATE;
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        self.resource.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        Ok(Self::from_resource(ResourceId::decode(bytes)?))
    }
    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        self.resource.encode_fixed(out)
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        visitor(self.resource);
    }
}
impl<T: Codec> FixedCodec for Object<T> {
    const SIZE: usize = ResourceId::SIZE;
}
