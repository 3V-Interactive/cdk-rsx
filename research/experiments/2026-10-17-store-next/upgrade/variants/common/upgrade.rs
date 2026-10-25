//! Typed conversion helpers for the standard collections.
//!
//! Import [`UpgradeCollections`] alongside the Store's [`UpgradeContext`] to
//! convert collection contents. The Store owns alias preservation, placement,
//! bounded work and nested continuations; this crate supplies collection access.

use crate::{
    cell::Cell,
    hash_map::{HashMap, HashMapCursor},
    hashing::StableHash,
    map::{FrozenScan, Map, SortedBuilder, SourceEntry},
    nodes::NodeStore,
    radix::{RadixCursor, RadixMap},
};
use cdk_rsx_store::codec::BoundedBytes;
use cdk_rsx_store::module::{CollectionConversion, UpgradeContext};
use cdk_rsx_store::{Codec, Error, ResourceId, Result, StoreRead, StoreWrite};
use core::marker::PhantomData;
use core::ops::Bound::{Excluded, Unbounded};

/// Collection-specific declarations for a root or child memory conversion.
///
/// Converters must be deterministic, bounded and free of external effects. The
/// Store may replay an active declaration after reopening an upgrade; completed
/// entries are not converted again. Shared source identities reuse their first
/// compatible replacement.
pub trait UpgradeCollections {
    /// Rebuild a map with a pure, key-preserving value conversion.
    fn rebuild_map<K, V, U>(
        &mut self,
        previous: Map<K, V>,
        convert: impl Fn(V) -> Result<U> + 'static,
    ) -> Result<Map<K, U>>
    where
        K: Codec + Ord + 'static,
        V: Codec + 'static,
        U: Codec + 'static,
    {
        self.rebuild_map_with(previous, move |_, value| convert(value))
    }

    /// Rebuild a map while converting children or constructing descendants.
    /// Nested collection copies share their parent's work allowance and use
    /// persistent continuations, so reopening resumes the active entry path.
    fn rebuild_map_with<K, V, U>(
        &mut self,
        previous: Map<K, V>,
        convert: impl Fn(&mut UpgradeContext<'_>, V) -> Result<U> + 'static,
    ) -> Result<Map<K, U>>
    where
        K: Codec + Ord + 'static,
        V: Codec + 'static,
        U: Codec + 'static;

    /// Rebuild a hash map with a pure, key-preserving value conversion.
    fn rebuild_hash_map<K, V, U>(
        &mut self,
        previous: HashMap<K, V>,
        convert: impl Fn(V) -> Result<U> + 'static,
    ) -> Result<HashMap<K, U>>
    where
        K: StableHash + Eq + 'static,
        V: Codec + 'static,
        U: Codec + 'static,
    {
        self.rebuild_hash_map_with(previous, move |_, value| convert(value))
    }

    /// Convert hash-map values and their children, preserving keys and aliases.
    /// Continuations store a logical key and reconstruct its current source path.
    /// Equal-hash collision chains retain ordinary hash-map lookup costs.
    fn rebuild_hash_map_with<K, V, U>(
        &mut self,
        previous: HashMap<K, V>,
        convert: impl Fn(&mut UpgradeContext<'_>, V) -> Result<U> + 'static,
    ) -> Result<HashMap<K, U>>
    where
        K: StableHash + Eq + 'static,
        V: Codec + 'static,
        U: Codec + 'static;

    /// Rebuild a radix map with a pure, byte-key-preserving value conversion.
    fn rebuild_radix_map<V, U, const N: usize>(
        &mut self,
        previous: RadixMap<V, N>,
        convert: impl Fn(V) -> Result<U> + 'static,
    ) -> Result<RadixMap<U, N>>
    where
        V: Codec + 'static,
        U: Codec + 'static,
    {
        self.rebuild_radix_map_with(previous, move |_, value| convert(value))
    }

    /// Convert radix-map values and their children with bounded continuations.
    /// Reopening seeks strictly past the last completed byte key.
    fn rebuild_radix_map_with<V, U, const N: usize>(
        &mut self,
        previous: RadixMap<V, N>,
        convert: impl Fn(&mut UpgradeContext<'_>, V) -> Result<U> + 'static,
    ) -> Result<RadixMap<U, N>>
    where
        V: Codec + 'static,
        U: Codec + 'static;

    /// Rebuild nodes while preserving their namespace and logical identities.
    /// Convert links with [`NodeId::rebind`](crate::nodes::NodeId::rebind).
    fn rebuild_nodes<S: Codec + 'static, T: Codec + 'static>(
        &mut self,
        previous: NodeStore<S>,
        convert: impl Fn(S) -> Result<T> + 'static,
    ) -> Result<NodeStore<T>> {
        self.rebuild_nodes_with(previous, move |_, value| convert(value))
    }

    /// Convert node contents with access to child conversion and construction.
    fn rebuild_nodes_with<S: Codec + 'static, T: Codec + 'static>(
        &mut self,
        previous: NodeStore<S>,
        convert: impl Fn(&mut UpgradeContext<'_>, S) -> Result<T> + 'static,
    ) -> Result<NodeStore<T>> {
        let (nodes, anchor) = previous.upgrade_parts();
        Ok(NodeStore::from_upgraded_parts(
            self.rebuild_map_with(nodes, convert)?,
            anchor,
        ))
    }

    /// Convert a cell while preserving shared aliases and storage placement.
    fn convert_cell<S: Codec, T: Codec>(
        &mut self,
        previous: Cell<S>,
        convert: impl FnOnce(&mut UpgradeContext<'_>, &S) -> Result<T>,
    ) -> Result<Cell<T>>;
}

impl UpgradeCollections for UpgradeContext<'_> {
    fn rebuild_map_with<K, V, U>(
        &mut self,
        previous: Map<K, V>,
        convert: impl Fn(&mut UpgradeContext<'_>, V) -> Result<U> + 'static,
    ) -> Result<Map<K, U>>
    where
        K: Codec + Ord + 'static,
        V: Codec + 'static,
        U: Codec + 'static,
    {
        self.rebuild_collection::<MapConversion<K, V, U>>(previous, convert)
    }

    fn rebuild_hash_map_with<K, V, U>(
        &mut self,
        previous: HashMap<K, V>,
        convert: impl Fn(&mut UpgradeContext<'_>, V) -> Result<U> + 'static,
    ) -> Result<HashMap<K, U>>
    where
        K: StableHash + Eq + 'static,
        V: Codec + 'static,
        U: Codec + 'static,
    {
        self.rebuild_collection::<HashMapConversion<K, V, U>>(previous, convert)
    }

    fn rebuild_radix_map_with<V, U, const N: usize>(
        &mut self,
        previous: RadixMap<V, N>,
        convert: impl Fn(&mut UpgradeContext<'_>, V) -> Result<U> + 'static,
    ) -> Result<RadixMap<U, N>>
    where
        V: Codec + 'static,
        U: Codec + 'static,
    {
        self.rebuild_collection::<RadixMapConversion<V, U, N>>(previous, convert)
    }

    fn convert_cell<S: Codec, T: Codec>(
        &mut self,
        previous: Cell<S>,
        convert: impl FnOnce(&mut UpgradeContext<'_>, &S) -> Result<T>,
    ) -> Result<Cell<T>> {
        self.convert_object(previous.object(), convert)
            .map(Cell::from_object)
    }
}

struct MapConversion<K, V, U>(PhantomData<fn() -> (K, V, U)>);

impl<K, V, U> CollectionConversion for MapConversion<K, V, U>
where
    K: Codec + Ord + 'static,
    V: Codec + 'static,
    U: Codec + 'static,
{
    type Source = Map<K, V>;
    type Target = Map<K, U>;
    type Cursor = K;
    type Old = V;
    type New = U;
    type Session = (FrozenScan<K, V>, SortedBuilder<K, U>);
    type Entry = SourceEntry;

    fn source_id(source: Self::Source) -> ResourceId {
        source.id()
    }

    fn target_id(target: Self::Target) -> ResourceId {
        target.id()
    }

    fn target_from_id(id: ResourceId) -> Self::Target {
        Map::from_id(id)
    }

    fn create(source: Self::Source, write: &mut dyn StoreWrite) -> Result<Self::Target> {
        source.len(write)?;
        Map::new(write)
    }

    fn resume(
        source: Self::Source,
        target: Self::Target,
        write: &mut dyn StoreWrite,
        after: Option<&Self::Cursor>,
    ) -> Result<Self::Session> {
        let expected = source.len(write)?;
        Ok((
            FrozenScan::resume(source, write, after)?,
            SortedBuilder::resume(target, write, expected)?,
        ))
    }

    fn next(
        session: &mut Self::Session,
        read: &dyn StoreRead,
    ) -> Result<Option<(Self::Cursor, Self::Entry)>> {
        session.0.next(read)
    }

    fn read(
        source: Self::Source,
        read: &dyn StoreRead,
        cursor: &Self::Cursor,
        entry: Option<Self::Entry>,
    ) -> Result<Self::Old> {
        FrozenScan::read(source, read, cursor, entry)
    }

    fn insert(
        session: &mut Self::Session,
        write: &mut dyn StoreWrite,
        cursor: Self::Cursor,
        value: Self::New,
    ) -> Result<()> {
        session.1.push(write, cursor, value)
    }

    fn finish(session: Self::Session, write: &mut dyn StoreWrite) -> Result<()> {
        session.1.finish(write)
    }

    fn validate(source: Self::Source, target: Self::Target, read: &dyn StoreRead) -> Result<()> {
        if source.len(read)? != target.len(read)? {
            return Err(Error::Corrupt("upgrade map cardinality"));
        }
        Ok(())
    }
}

struct HashMapConversion<K, V, U>(PhantomData<fn() -> (K, V, U)>);

impl<K, V, U> CollectionConversion for HashMapConversion<K, V, U>
where
    K: StableHash + Eq + 'static,
    V: Codec + 'static,
    U: Codec + 'static,
{
    type Source = HashMap<K, V>;
    type Target = HashMap<K, U>;
    type Cursor = K;
    type Old = V;
    type New = U;
    type Session = (HashMapCursor<K, V>, HashMap<K, U>);
    type Entry = ();

    fn source_id(source: Self::Source) -> ResourceId {
        source.id()
    }

    fn target_id(target: Self::Target) -> ResourceId {
        target.id()
    }

    fn target_from_id(id: ResourceId) -> Self::Target {
        HashMap::from_id(id)
    }

    fn create(source: Self::Source, write: &mut dyn StoreWrite) -> Result<Self::Target> {
        source.len(write)?;
        HashMap::new(write)
    }

    fn resume(
        source: Self::Source,
        target: Self::Target,
        write: &mut dyn StoreWrite,
        after: Option<&Self::Cursor>,
    ) -> Result<Self::Session> {
        Ok((
            match after {
                Some(key) => source.cursor_after(write, key)?,
                None => source.cursor(write)?,
            },
            target,
        ))
    }

    fn next(
        session: &mut Self::Session,
        read: &dyn StoreRead,
    ) -> Result<Option<(Self::Cursor, Self::Entry)>> {
        Ok(session.0.next_key(read)?.map(|key| (key, ())))
    }

    fn read(
        source: Self::Source,
        read: &dyn StoreRead,
        cursor: &Self::Cursor,
        _: Option<Self::Entry>,
    ) -> Result<Self::Old> {
        source
            .get(read, cursor)?
            .ok_or(Error::Corrupt("upgrade source entry disappeared"))
    }

    fn insert(
        session: &mut Self::Session,
        write: &mut dyn StoreWrite,
        cursor: Self::Cursor,
        value: Self::New,
    ) -> Result<()> {
        let target = session.1;
        if target.contains_key(write, &cursor)? {
            return Err(Error::Corrupt("upgrade target entry already exists"));
        }
        target.put(write, cursor, value)
    }

    fn finish(_: Self::Session, _: &mut dyn StoreWrite) -> Result<()> {
        Ok(())
    }

    fn validate(source: Self::Source, target: Self::Target, read: &dyn StoreRead) -> Result<()> {
        if source.len(read)? != target.len(read)? {
            return Err(Error::Corrupt("upgrade hash map cardinality"));
        }
        Ok(())
    }
}

struct RadixMapConversion<V, U, const N: usize>(PhantomData<fn() -> (V, U)>);

impl<V: Codec + 'static, U: Codec + 'static, const N: usize> CollectionConversion
    for RadixMapConversion<V, U, N>
{
    type Source = RadixMap<V, N>;
    type Target = RadixMap<U, N>;
    type Cursor = BoundedBytes<N>;
    type Old = V;
    type New = U;
    type Session = (RadixCursor<V, N>, RadixMap<U, N>);
    type Entry = ();

    fn source_id(source: Self::Source) -> ResourceId {
        source.id()
    }

    fn target_id(target: Self::Target) -> ResourceId {
        target.id()
    }

    fn target_from_id(id: ResourceId) -> Self::Target {
        RadixMap::from_id(id)
    }

    fn create(source: Self::Source, write: &mut dyn StoreWrite) -> Result<Self::Target> {
        source.len(write)?;
        RadixMap::new(write)
    }

    fn resume(
        source: Self::Source,
        target: Self::Target,
        write: &mut dyn StoreWrite,
        after: Option<&Self::Cursor>,
    ) -> Result<Self::Session> {
        Ok((
            source.cursor(
                write,
                after.map_or(Unbounded, |key| Excluded(key.as_slice())),
                Unbounded,
            )?,
            target,
        ))
    }

    fn next(
        session: &mut Self::Session,
        read: &dyn StoreRead,
    ) -> Result<Option<(Self::Cursor, Self::Entry)>> {
        session
            .0
            .next_key(read)?
            .map(|key| Ok((BoundedBytes::try_from(key)?, ())))
            .transpose()
    }

    fn read(
        source: Self::Source,
        read: &dyn StoreRead,
        cursor: &Self::Cursor,
        _: Option<Self::Entry>,
    ) -> Result<Self::Old> {
        source
            .get(read, cursor.as_slice())?
            .ok_or(Error::Corrupt("upgrade source entry disappeared"))
    }

    fn insert(
        session: &mut Self::Session,
        write: &mut dyn StoreWrite,
        cursor: Self::Cursor,
        value: Self::New,
    ) -> Result<()> {
        let target = session.1;
        if target.contains_key(write, cursor.as_slice())? {
            return Err(Error::Corrupt("upgrade target entry already exists"));
        }
        target.put(write, cursor.as_slice(), value)
    }

    fn finish(_: Self::Session, _: &mut dyn StoreWrite) -> Result<()> {
        Ok(())
    }

    fn validate(source: Self::Source, target: Self::Target, read: &dyn StoreRead) -> Result<()> {
        if source.len(read)? != target.len(read)? {
            return Err(Error::Corrupt("upgrade radix map cardinality"));
        }
        Ok(())
    }
}
