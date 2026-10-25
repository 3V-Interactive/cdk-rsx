//! Scoped views for the built-in collection handles.
//!
//! A view holds the execution capability, never a long-lived Store borrow.
//! Its fields stay private so services see only the collection's typed methods.
use crate::cell::Cell;
use cdk_rsx_store::binding::{Access, Binding, CollectionAccess, MemoryField, MutAccess};
use cdk_rsx_store::{Codec, Result, StoreRead};
use std::iter::FusedIterator;

/// An execution-scoped view of a built-in collection.
///
/// Type aliases below give each specialized view a concise name. Custom
/// collection crates own their views and use the same `CollectionAccess` API.
pub struct Collection<H, A: Access> {
    scope: CollectionAccess<H, A>,
}
impl<H: Copy, A: Access> Copy for Collection<H, A> {}
impl<H: Copy, A: Access> Clone for Collection<H, A> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<H, A: Access> Collection<H, A> {
    pub fn bind<T: MemoryField>(&self, handle: T) -> T::Projection<A> {
        self.scope.bind(handle)
    }
}
pub type MapView<K, V, A> = Collection<Map<K, V>, A>;
pub type SetView<K, A> = Collection<Set<K>, A>;
pub type CellView<T, A> = Collection<Cell<T>, A>;
pub type BlobView<A> = Collection<Blob, A>;
pub type BlobBuilderView<A> = Collection<BlobBuilder, A>;
pub type DequeView<T, A> = Collection<Deque<T>, A>;
pub type HistoryRingView<T, A> = Collection<HistoryRing<T>, A>;
pub type AppendLogView<T, A> = Collection<AppendLog<T>, A>;
pub type NodeStoreView<T, A> = Collection<NodeStore<T>, A>;
pub type RTreeView<A> = Collection<RTree, A>;
/// A hash map scoped to its caller's access capability.
/// ```compile_fail
/// use cdk_rsx_collections::binding::HashMapView;
/// use cdk_rsx_store::binding::Access;
/// fn mutate<A: Access>(view: HashMapView<u64, u64, A>) { view.put(1, 2).unwrap(); }
/// ```
pub type HashMapView<K, V, A> = Collection<HashMap<K, V>, A>;
/// ```compile_fail
/// use cdk_rsx_collections::binding::HashSetView;
/// use cdk_rsx_store::binding::Access;
/// fn mutate<A: Access>(view: HashSetView<u64, A>) { view.insert(1).unwrap(); }
/// ```
pub type HashSetView<K, A> = Collection<HashSet<K>, A>;
/// ```compile_fail
/// use cdk_rsx_collections::binding::RadixMapView;
/// use cdk_rsx_store::binding::Access;
/// fn mutate<A: Access>(view: RadixMapView<u64, A>) { view.put(b"key", 2).unwrap(); }
/// ```
pub type RadixMapView<V, A, const MAX_KEY: usize = 1024> = Collection<RadixMap<V, MAX_KEY>, A>;
/// ```compile_fail
/// use cdk_rsx_collections::binding::BloomFilterView;
/// use cdk_rsx_store::binding::Access;
/// fn mutate<A: Access>(view: BloomFilterView<u64, A>) { view.insert(&1).unwrap(); }
/// ```
pub type BloomFilterView<K, A> = Collection<BloomFilter<K>, A>;

use crate::{
    blob::{Blob, BlobBuilder, BlobStats},
    bloom::BloomFilter,
    hash_map::{HashMap, HashSet},
    hashing::StableHash,
    log::{AppendLog, LogPage, PruneProgress},
    map::{Map, Set},
    nodes::{NodeId, NodeStore},
    radix::RadixMap,
    sequence::{Deque, HistoryRing},
    spatial::{RTree, Rect, SearchCursor, SearchPage},
};

mod blob;
mod bloom;
mod cell;
mod hash;
mod hash_set;
mod log;
mod map;
mod nodes;
mod radix;
mod sequence;
mod set;
mod spatial;

pub use blob::BlobCursor;
pub use hash::{HashMapCursor, HashMapKeys, HashMapValues};
pub use hash_set::HashSetIter;
pub use log::AppendLogIter;
pub use map::{MapCursor, MapKeys, MapReverseCursor, MapReverseKeys, MapValues};
pub use nodes::{NodeIds, NodeIter};
pub use radix::{RadixIter, RadixKeys, RadixValues};
pub use sequence::{DequeIter, HistoryRingIter, SequenceIter};

impl<K: Codec + Ord, V: Codec> Binding for Map<K, V> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}

impl<T: Codec> Binding for Cell<T> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}

impl<T: Codec> Binding for Deque<T> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}

impl<T: Codec> Binding for HistoryRing<T> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}

impl<T: Codec> Binding for AppendLog<T> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}

impl<T: Codec> Binding for NodeStore<T> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}

impl<K: Codec + Ord> Binding for Set<K> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}

impl Binding for Blob {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}

impl Binding for BlobBuilder {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}

impl Binding for RTree {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}

macro_rules! collection_field {
    ($($ty:ident),* $(,)?) => {$(
        impl MemoryField for $ty {
            type Projection<A: Access> = Collection<Self, A>;
            fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
                Collection { scope: CollectionAccess::new(self, access) }
            }
        }
    )*};
}
collection_field!(Blob, BlobBuilder, RTree);
macro_rules! generic_collection_field {
    ($($ty:ident),* $(,)?) => {$(
        impl<T: Codec> MemoryField for $ty<T> {
            type Projection<A: Access> = Collection<Self, A>;
            fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
                Collection { scope: CollectionAccess::new(self, access) }
            }
        }
    )*};
}
generic_collection_field!(Cell, Deque, HistoryRing, AppendLog, NodeStore);
impl<K: Codec + Ord, V: Codec> MemoryField for Map<K, V> {
    type Projection<A: Access> = MapView<K, V, A>;
    fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
        Collection {
            scope: CollectionAccess::new(self, access),
        }
    }
}
impl<K: Codec + Ord> MemoryField for Set<K> {
    type Projection<A: Access> = SetView<K, A>;
    fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
        Collection {
            scope: CollectionAccess::new(self, access),
        }
    }
}
impl<T> MemoryField for NodeId<T> {
    type Projection<A: Access> = Self;
    fn into_projection<A: Access>(self, _: A) -> Self {
        self
    }
}
impl MemoryField for Rect {
    type Projection<A: Access> = Self;
    fn into_projection<A: Access>(self, _: A) -> Self {
        self
    }
}
impl MemoryField for SearchCursor {
    type Projection<A: Access> = Self;
    fn into_projection<A: Access>(self, _: A) -> Self {
        self
    }
}

impl<K: StableHash + Eq, V: Codec> Binding for HashMap<K, V> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}
impl<K: StableHash + Eq, V: Codec> MemoryField for HashMap<K, V> {
    type Projection<A: Access> = HashMapView<K, V, A>;
    fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
        Collection {
            scope: CollectionAccess::new(self, access),
        }
    }
}
impl<K: StableHash + Eq> Binding for HashSet<K> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}
impl<K: StableHash + Eq> MemoryField for HashSet<K> {
    type Projection<A: Access> = HashSetView<K, A>;
    fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
        Collection {
            scope: CollectionAccess::new(self, access),
        }
    }
}
impl<V: Codec, const MAX_KEY: usize> Binding for RadixMap<V, MAX_KEY> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}
impl<V: Codec, const MAX_KEY: usize> MemoryField for RadixMap<V, MAX_KEY> {
    type Projection<A: Access> = RadixMapView<V, A, MAX_KEY>;
    fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
        Collection {
            scope: CollectionAccess::new(self, access),
        }
    }
}
impl<K: StableHash> Binding for BloomFilter<K> {
    type View<'a, A: Access>
        = Collection<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        Collection {
            scope: CollectionAccess::new(*self, access),
        }
    }
}
impl<K: StableHash> MemoryField for BloomFilter<K> {
    type Projection<A: Access> = BloomFilterView<K, A>;
    fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
        Collection {
            scope: CollectionAccess::new(self, access),
        }
    }
}
