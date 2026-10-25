//! Typed interpretation of a generated memory-field projection.
use super::*;
use crate::codec::{BoundedBytes, BoundedInt, BoundedNat, BoundedString, BoundedVec};
use crate::collections::{
    blob::{Blob, BlobBuilder},
    log::AppendLog,
    map::{Map, Set},
    nodes::{NodeId, NodeStore},
    sequence::{Deque, HistoryRing},
    spatial::{RTree, Rect, SearchCursor},
};
use crate::{FixedCodec, ResourceId};

/// How an owned decoded memory field appears in an execution-scoped view.
///
/// Collection handles return [`Collection`] with the current access capability;
/// scalar values, ordinary records and opaque child handles return themselves.
/// `Persistent` derives the value implementation. A custom collection codec can
/// implement this trait to provide its own typed view; derives never recognize
/// collection type names or maintain a closed list of supported structures.
pub trait MemoryField: Codec {
    type Projection<A: Access>;
    fn into_projection<A: Access>(self, access: A) -> Self::Projection<A>;
}

macro_rules! value_field {
    ($($ty:ty),* $(,)?) => {$(
        impl MemoryField for $ty {
            type Projection<A: Access> = Self;
            fn into_projection<A: Access>(self, _: A) -> Self { self }
        }
    )*};
}
value_field!(
    u8,
    u16,
    u32,
    u64,
    u128,
    i8,
    i16,
    i32,
    i64,
    i128,
    bool,
    (),
    ResourceId,
    Rect,
    SearchCursor
);

macro_rules! bounded_value_field {
    ($($ty:ident),* $(,)?) => {$(
        impl<const N: usize> MemoryField for $ty<N> {
            type Projection<A: Access> = Self;
            fn into_projection<A: Access>(self, _: A) -> Self { self }
        }
    )*};
}
bounded_value_field!(BoundedBytes, BoundedString, BoundedNat, BoundedInt);

impl<T: Codec> MemoryField for Option<T> {
    type Projection<A: Access> = Self;
    fn into_projection<A: Access>(self, _: A) -> Self {
        self
    }
}
impl<T: FixedCodec, const N: usize> MemoryField for [T; N] {
    type Projection<A: Access> = Self;
    fn into_projection<A: Access>(self, _: A) -> Self {
        self
    }
}
impl<T: Codec, const N: usize> MemoryField for BoundedVec<T, N> {
    type Projection<A: Access> = Self;
    fn into_projection<A: Access>(self, _: A) -> Self {
        self
    }
}
impl<R: MemoryContract> MemoryField for ModuleRef<R> {
    type Projection<A: Access> = Self;
    fn into_projection<A: Access>(self, _: A) -> Self {
        self
    }
}
impl<T> MemoryField for NodeId<T> {
    type Projection<A: Access> = Self;
    fn into_projection<A: Access>(self, _: A) -> Self {
        self
    }
}
#[cfg(feature = "principal")]
impl MemoryField for crate::codec::Principal {
    type Projection<A: Access> = Self;
    fn into_projection<A: Access>(self, _: A) -> Self {
        self
    }
}

macro_rules! tuple_field {
    ($($ty:ident),+) => {
        impl<$($ty: Codec),+> MemoryField for ($($ty,)+) {
            type Projection<A: Access> = Self;
            fn into_projection<A: Access>(self, _: A) -> Self { self }
        }
    };
}
tuple_field!(T0);
tuple_field!(T0, T1);
tuple_field!(T0, T1, T2);
tuple_field!(T0, T1, T2, T3);

macro_rules! collection_field {
    ($($ty:ident),* $(,)?) => {$(
        impl MemoryField for $ty {
            type Projection<A: Access> = Collection<Self, A>;
            fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
                Collection { handle: self, access }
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
                Collection { handle: self, access }
            }
        }
    )*};
}
generic_collection_field!(Cell, Deque, HistoryRing, AppendLog, NodeStore);
impl<K: Codec + Ord, V: Codec> MemoryField for Map<K, V> {
    type Projection<A: Access> = Collection<Self, A>;
    fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
        Collection {
            handle: self,
            access,
        }
    }
}
impl<K: Codec + Ord> MemoryField for Set<K> {
    type Projection<A: Access> = Collection<Self, A>;
    fn into_projection<A: Access>(self, access: A) -> Self::Projection<A> {
        Collection {
            handle: self,
            access,
        }
    }
}
