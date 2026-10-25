//! Typed interpretation of a generated memory-field projection.
use super::*;
use crate::codec::{BoundedBytes, BoundedInt, BoundedNat, BoundedString, BoundedVec};
use crate::{FixedCodec, ResourceId};

/// How an owned decoded memory field appears in an execution-scoped view.
///
/// Collection handles return their implementation-defined scoped view;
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
    ResourceId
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
// Object is the trusted record-engine handle, not an application collection
// view. Collection crates wrap it and provide their own scoped projection.
impl<T: Codec> MemoryField for crate::object::Object<T> {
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
