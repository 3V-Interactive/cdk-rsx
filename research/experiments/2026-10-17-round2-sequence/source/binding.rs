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
pub type DequeView<T, A> = SequenceView<Deque<T>, A>;
pub type HistoryRingView<T, A> = SequenceView<HistoryRing<T>, A>;
pub type AppendLogView<T, A> = SequenceView<AppendLog<T>, A>;
pub type NodeStoreView<T, A> = Collection<NodeStore<T>, A>;
pub type RTreeView<A> = Collection<RTree, A>;

use crate::{
    blob::{Blob, BlobBuilder, BlobStats},
    log::{AppendLog, LogPage, PruneProgress},
    map::{Map, Set},
    nodes::{NodeId, NodeStore},
    sequence::{Deque, HistoryRing},
    spatial::{RTree, Rect, SearchCursor, SearchPage},
};

mod blob;
mod cell;
mod log;
mod map;
mod nodes;
mod sequence;
mod set;
mod spatial;

pub use blob::BlobCursor;
pub use log::AppendLogIter;
pub use map::{MapCursor, MapKeys, MapReverseCursor, MapReverseKeys, MapValues};
pub use nodes::{NodeIds, NodeIter};
pub use sequence::{DequeIter, HistoryRingIter, SequenceIter, SequenceView};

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
        = SequenceView<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        SequenceView::new(*self, access)
    }
}

impl<T: Codec> Binding for HistoryRing<T> {
    type View<'a, A: Access>
        = SequenceView<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        SequenceView::new(*self, access)
    }
}

impl<T: Codec> Binding for AppendLog<T> {
    type View<'a, A: Access>
        = SequenceView<Self, A>
    where
        Self: 'a;
    fn view<A: Access>(&self, access: A) -> Self::View<'_, A> {
        SequenceView::new(*self, access)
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
generic_collection_field!(Cell, NodeStore);
macro_rules! sequence_field {
    ($($ty:ident),* $(,)?) => {$(
        impl<T: Codec> MemoryField for $ty<T> {
            type Projection<A: Access> = SequenceView<Self, A>;
            fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
                SequenceView::new(self, access)
            }
        }
    )*};
}
sequence_field!(Deque, HistoryRing, AppendLog);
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
