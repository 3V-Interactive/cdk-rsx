//! Typed nodes with logical links inside one explicitly owned collection.
//!
//! A [`NodeId`] is a non-owning address, not a store resource reference. Its
//! codec does not depend on the node type, so recursive node types have finite
//! schemas. The owning [`NodeStore`] includes the complete node schema and
//! retains its map and namespace anchor. Logical cycles need no tracing GC:
//! the store owns every node until an explicit removal or store retirement.
//!
//! Node serials come from the store's monotonic token allocator. Failed commands
//! may leave gaps, but an ID leaked from one never aliases a later inserted node.

use cdk_rsx_store::profile::{Phase, Span};
use super::{
    cell::Cell,
    map::{Map, MapCursor},
};
use cdk_rsx_store::codec::{combine_schema, hash_schema_name};
use cdk_rsx_store::storage::mutation;
use cdk_rsx_store::{Codec, Error, FixedCodec, ResourceId, Result, StoreRead, StoreWrite};
use core::{cmp::Ordering, hash::Hash, marker::PhantomData, ops::Bound};

/// A non-owning, store-qualified logical node address.
///
/// Access requires the matching [`NodeStore`]. Keeping an ID does not retain the
/// store or prevent removal of that node. The phantom type requires no codec,
/// permitting `Node { children: BoundedVec<NodeId<Node>, 8> }`.
pub struct NodeId<T> {
    namespace: ResourceId,
    serial: u64,
    marker: PhantomData<fn() -> T>,
}

impl<T> Copy for NodeId<T> {}
impl<T> Clone for NodeId<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T> PartialEq for NodeId<T> {
    fn eq(&self, other: &Self) -> bool {
        self.namespace == other.namespace && self.serial == other.serial
    }
}
impl<T> Eq for NodeId<T> {}
impl<T> PartialOrd for NodeId<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<T> Ord for NodeId<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.namespace, self.serial).cmp(&(other.namespace, other.serial))
    }
}
impl<T> Hash for NodeId<T> {
    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {
        self.namespace.hash(state);
        self.serial.hash(state);
    }
}
impl<T> core::fmt::Debug for NodeId<T> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("NodeId")
            .field("namespace", &self.namespace)
            .field("serial", &self.serial)
            .finish()
    }
}

impl<T> NodeId<T> {
    fn new(namespace: ResourceId, serial: u64) -> Self {
        Self {
            namespace,
            serial,
            marker: PhantomData,
        }
    }

    /// Preserve this logical identity while converting a node store's schema.
    ///
    /// Use in a typed store-rebuild converter for links to converted nodes. This
    /// changes only the Rust marker; it does not create a node or assert that the
    /// target exists. Access through `NodeStore<U>` still validates that store's
    /// complete node schema and this ID's namespace.
    pub fn rebind<U>(self) -> NodeId<U> {
        NodeId::new(self.namespace, self.serial)
    }
}

impl<T> Codec for NodeId<T> {
    const SCHEMA: u64 = combine_schema(
        hash_schema_name("icrustmem.nodes.logical-id"),
        ResourceId::SCHEMA,
    );
    const MAX_SIZE: usize = ResourceId::MAX_SIZE + u64::MAX_SIZE;
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const OBJECT_ALIGN: usize = ResourceId::OBJECT_ALIGN;
    // Logical addresses are deliberately independent of T to permit cycles.
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::object::hash(
        "logical-node-id",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .child(Self::CONTRACT)
    .child(ResourceId::OBJECT_CONTRACT)
    .child(u64::OBJECT_CONTRACT)
    .finish();
    const REFERENCE_DEPTH: Option<u32> = Some(0);

    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        self.namespace.encode(out)?;
        self.serial.encode(out)
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::SIZE {
            return Err(Error::Codec("node ID length"));
        }
        let namespace = ResourceId::decode(&bytes[..ResourceId::SIZE])?;
        let serial = u64::decode(&bytes[ResourceId::SIZE..])?;
        if serial == 0 {
            return Err(Error::Codec("node ID serial must be positive"));
        }
        Ok(Self::new(namespace, serial))
    }

    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        if out.len() != Self::SIZE {
            return Err(Error::Codec("node ID length"));
        }
        self.namespace.encode_fixed(&mut out[..ResourceId::SIZE])?;
        self.serial.encode_fixed(&mut out[ResourceId::SIZE..])
    }

    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.encode_fixed(out)
    }

    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes)
    }

    // The namespace identifies a logical address space, not a retaining edge.
}

impl<T> FixedCodec for NodeId<T> {
    const SIZE: usize = Self::MAX_SIZE;
}

/// An owning collection of typed nodes and their stable logical IDs.
///
/// Node values have the map's bounded codec requirements. Store large payloads
/// behind ordinary resource handles. Those handles retain their targets normally;
/// logical [`NodeId`] links do not participate in the store's retention graph.
///
/// The namespace is distinct from physical storage identity.
/// [`UpgradeCollections::rebuild_nodes`](crate::upgrade::UpgradeCollections::rebuild_nodes)
/// preserves its anchor when converting node storage; creating a fresh store
/// intentionally creates a new namespace. This API does not expose an unchecked
/// constructor from arbitrary replacement maps.
pub struct NodeStore<T: Codec> {
    nodes: Map<u64, T>,
    anchor: Cell<()>,
}

impl<T: Codec> Copy for NodeStore<T> {}
impl<T: Codec> Clone for NodeStore<T> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<T: Codec> core::fmt::Debug for NodeStore<T> {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter
            .debug_struct("NodeStore")
            .field("nodes", &self.nodes)
            .field("namespace", &self.anchor.resource())
            .finish()
    }
}

impl<T: Codec> NodeStore<T> {
    pub(crate) fn upgrade_parts(self) -> (Map<u64, T>, Cell<()>) {
        (self.nodes, self.anchor)
    }

    pub(crate) fn from_upgraded_parts(nodes: Map<u64, T>, anchor: Cell<()>) -> Self {
        Self { nodes, anchor }
    }

    /// Create a store in the current module's storage placement.
    pub fn new(store: &mut (impl StoreWrite + ?Sized)) -> Result<Self> {
        mutation(store, |store| {
            let nodes = Map::new(store)?;
            Ok(Self {
                nodes,
                anchor: Cell::new(store, ())?,
            })
        })
    }

    /// Insert one node with an ID never reused after a committed insertion.
    /// Aborted executions restore the identity counter with the rest of memory.
    pub fn insert(&self, store: &mut (impl StoreWrite + ?Sized), value: T) -> Result<NodeId<T>> {
        let _profile_span = Span::enter(Phase::NodeInsert);
        mutation(store, |store| {
            self.anchor.get(store)?;
            let serial = store.fresh_token()?;
            self.nodes.put(store, serial, value)?;
            Ok(NodeId::new(self.anchor.resource(), serial))
        })
    }

    fn check_id(&self, id: NodeId<T>) -> Result<u64> {
        if id.namespace != self.anchor.resource() {
            return Err(Error::InvalidInput("node ID belongs to another store"));
        }
        Ok(id.serial)
    }

    /// Decode a detached value. Removed node IDs return `None`.
    pub fn get(&self, store: &(impl StoreRead + ?Sized), id: NodeId<T>) -> Result<Option<T>> {
        let _profile_span = Span::enter(Phase::NodeGet);
        self.nodes.get(store, &self.check_id(id)?)
    }

    pub fn contains(&self, store: &(impl StoreRead + ?Sized), id: NodeId<T>) -> Result<bool> {
        self.nodes.contains_key(store, &self.check_id(id)?)
    }

    /// Edit one bounded node. Missing nodes return [`Error::NotFound`].
    pub fn edit<R>(
        &self,
        store: &mut (impl StoreWrite + ?Sized),
        id: NodeId<T>,
        edit: impl FnOnce(&mut T) -> Result<R>,
    ) -> Result<R> {
        let serial = self.check_id(id)?;
        let mut value = self.nodes.get(store, &serial)?.ok_or(Error::NotFound)?;
        let result = edit(&mut value)?;
        mutation(store, |store| self.nodes.put(store, serial, value))?;
        Ok(result)
    }

    /// Remove one node. Logical links to it are not rewritten; later reads of
    /// its ID return `None`. Removing a node releases its ordinary resource pins.
    pub fn remove(&self, store: &mut (impl StoreWrite + ?Sized), id: NodeId<T>) -> Result<bool> {
        let _profile_span = Span::enter(Phase::NodeRemove);
        self.nodes.remove(store, &self.check_id(id)?)
    }

    pub fn len(&self, store: &(impl StoreRead + ?Sized)) -> Result<u64> {
        self.nodes.len(store)
    }

    pub fn is_empty(&self, store: &(impl StoreRead + ?Sized)) -> Result<bool> {
        self.nodes.is_empty(store)
    }

    /// Read at most `limit` nodes in allocation-token order, beginning after a
    /// previous page's last ID. A removed node remains a valid continuation.
    ///
    /// Pages observe the current store, not a snapshot. Insertions after the
    /// continuation may appear on later pages; removed nodes are skipped.
    pub fn scan(
        &self,
        store: &(impl StoreRead + ?Sized),
        after: Option<NodeId<T>>,
        limit: usize,
    ) -> Result<Vec<(NodeId<T>, T)>> {
        let after = after.map(|id| self.check_id(id)).transpose()?;
        let lower = after.as_ref().map_or(Bound::Unbounded, Bound::Excluded);
        Ok(self
            .nodes
            .range(store, lower, Bound::Unbounded, limit)?
            .into_iter()
            .map(|(serial, value)| (NodeId::new(self.anchor.resource(), serial), value))
            .collect())
    }

    /// Stream nodes in allocation-token order without materializing pages.
    /// The cursor owns no persistent borrow or retaining reference.
    pub fn cursor(&self, store: &(impl StoreRead + ?Sized)) -> Result<NodeCursor<T>> {
        self.cursor_from(store, None)
    }

    /// Seek once to the node after `after`, then stream in allocation order.
    /// Removed IDs remain valid continuations; an ID from another namespace
    /// is rejected. Changing this node store invalidates an existing cursor.
    pub fn cursor_from(
        &self,
        store: &(impl StoreRead + ?Sized),
        after: Option<NodeId<T>>,
    ) -> Result<NodeCursor<T>> {
        let after = after.map(|id| self.check_id(id)).transpose()?;
        let lower = after.as_ref().map_or(Bound::Unbounded, Bound::Excluded);
        Ok(NodeCursor {
            namespace: self.anchor.resource(),
            inner: self.nodes.cursor(store, lower)?,
        })
    }

    /// Retire both backing resources after all owning store handles are removed.
    /// Bounded reclamation subsequently releases ordinary resource references in
    /// nodes. Their targets require the application's explicit disposal policy.
    pub fn retire(&self, store: &mut (impl StoreWrite + ?Sized)) -> Result<()> {
        mutation(store, |store| {
            self.nodes.len(store)?;
            store.retire(self.nodes.id())?;
            self.anchor.retire(store)
        })
    }
}

/// A transient, revision-checked node traversal backed by the map leaf cursor.
/// Each step releases its Store borrow. IDs and values are owned snapshots;
/// holding them does not retain the node store or the values' resource handles.
pub struct NodeCursor<T: Codec> {
    namespace: ResourceId,
    inner: MapCursor<u64, T>,
}

impl<T: Codec> NodeCursor<T> {
    pub fn next(&mut self, store: &(impl StoreRead + ?Sized)) -> Result<Option<(NodeId<T>, T)>> {
        Ok(self
            .inner
            .next(store)?
            .map(|(serial, value)| (NodeId::new(self.namespace, serial), value)))
    }

    /// Advance without fetching or decoding the node's value.
    pub fn next_id(&mut self, store: &(impl StoreRead + ?Sized)) -> Result<Option<NodeId<T>>> {
        Ok(self
            .inner
            .next_key(store)?
            .map(|serial| NodeId::new(self.namespace, serial)))
    }

    /// Reuse admission only under an immutable scope or uninterrupted read.
    pub(crate) fn next_admitted(
        &mut self,
        store: &(impl StoreRead + ?Sized),
    ) -> Result<Option<(NodeId<T>, T)>> {
        Ok(self
            .inner
            .next_admitted(store)?
            .map(|(serial, value)| (NodeId::new(self.namespace, serial), value)))
    }

    pub(crate) fn next_id_admitted(
        &mut self,
        store: &(impl StoreRead + ?Sized),
    ) -> Result<Option<NodeId<T>>> {
        Ok(self
            .inner
            .next_key_admitted(store)?
            .map(|serial| NodeId::new(self.namespace, serial)))
    }
}

impl<T: Codec> Codec for NodeStore<T> {
    const CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::ContractHash::codec(
        "node-store",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .child(<Map<u64, T>>::CONTRACT)
    .child(<Cell<()>>::CONTRACT)
    .finish();
    const SCHEMA: u64 = combine_schema(
        combine_schema(
            hash_schema_name("icrustmem.nodes.store"),
            <Map<u64, T>>::SCHEMA,
        ),
        <Cell<()>>::SCHEMA,
    );
    const MAX_SIZE: usize = ResourceId::MAX_SIZE * 2;
    const FIXED_SIZE: Option<usize> = Some(Self::MAX_SIZE);
    const OBJECT_ALIGN: usize = ResourceId::OBJECT_ALIGN;
    const OBJECT_CONTRACT: cdk_rsx_store::codec::ContractId = cdk_rsx_store::codec::object::hash(
        "node-store-handle",
        Self::OBJECT_SIZE,
        Self::OBJECT_ALIGN,
    )
    .child(Self::CONTRACT)
    .child(<Map<u64, T>>::OBJECT_CONTRACT)
    .child(<Cell<()>>::OBJECT_CONTRACT)
    .finish();
    const VALIDATE: () = <Map<u64, T>>::VALIDATE;
    const REFERENCE_DEPTH: Option<u32> = cdk_rsx_store::codec::reference_depth_max(
        <Map<u64, T>>::REFERENCE_DEPTH,
        <Cell<()>>::REFERENCE_DEPTH,
    );

    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        self.nodes.encode(out)?;
        self.anchor.encode(out)
    }

    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        if bytes.len() != Self::SIZE {
            return Err(Error::Codec("node store handle length"));
        }
        Ok(Self {
            nodes: Map::decode(&bytes[..ResourceId::SIZE])?,
            anchor: Cell::decode(&bytes[ResourceId::SIZE..])?,
        })
    }

    fn encode_fixed(&self, out: &mut [u8]) -> Result<()> {
        let () = Self::VALIDATE;
        if out.len() != Self::SIZE {
            return Err(Error::Codec("node store handle length"));
        }
        self.nodes.encode_fixed(&mut out[..ResourceId::SIZE])?;
        self.anchor.encode_fixed(&mut out[ResourceId::SIZE..])
    }

    fn encode_object(&self, out: &mut [u8]) -> Result<()> {
        self.encode_fixed(out)
    }

    fn decode_object(bytes: &[u8]) -> Result<Self> {
        Self::decode(bytes)
    }

    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        self.nodes.visit_references(visitor);
        self.anchor.visit_references(visitor);
    }
}

impl<T: Codec> FixedCodec for NodeStore<T> {
    const SIZE: usize = Self::MAX_SIZE;
}
