const NATIVE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("collections.rs");

use super::{Nyxus, NyxusData};
use core::{
    fmt,
    ops::{Deref, DerefMut},
};
use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{MapAccess, SeqAccess, Visitor},
    ser::{SerializeMap, SerializeSeq},
};
use std::{
    alloc::AllocError,
    collections::{BTreeMap, BTreeSet, VecDeque},
};

/// A native Vec whose buffer always uses the explicit Nyxus allocator.
#[repr(transparent)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Vec<T: NyxusData> {
    inner: std::vec::Vec<T, Nyxus>,
}
/// A native ordered map with Nyxus nodes and recursively Nyxus values.
#[repr(transparent)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Map<K: NyxusData, V: NyxusData> {
    inner: BTreeMap<K, V, Nyxus>,
}
/// A native ordered set with Nyxus nodes.
#[repr(transparent)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Set<T: NyxusData> {
    inner: BTreeSet<T, Nyxus>,
}
/// A native double-ended queue whose buffer remains Nyxus after any growth.
#[repr(transparent)]
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Queue<T: NyxusData> {
    inner: VecDeque<T, Nyxus>,
}

macro_rules! container {
    ($name:ident<$($t:ident),+>, $inner:ty) => {
        impl<$($t: NyxusData),+> $name<$($t),+> {
            pub const fn new() -> Self { Self::new_in(Nyxus) }
            pub const fn new_in(allocator: Nyxus) -> Self { Self { inner: <$inner>::new_in(allocator) } }
            pub fn from_std(inner: $inner) -> Self { Self { inner } }
            pub fn into_std(self) -> $inner { self.inner }
        }
        impl<$($t: NyxusData),+> Default for $name<$($t),+> {
            fn default() -> Self { Self::new() }
        }
        impl<$($t: NyxusData),+> Deref for $name<$($t),+> {
            type Target = $inner;
            fn deref(&self) -> &Self::Target { &self.inner }
        }
        impl<$($t: NyxusData),+> DerefMut for $name<$($t),+> {
            fn deref_mut(&mut self) -> &mut Self::Target { &mut self.inner }
        }
        impl<$($t: NyxusData),+> From<$inner> for $name<$($t),+> {
            fn from(inner: $inner) -> Self { Self::from_std(inner) }
        }
        impl<$($t: NyxusData),+> IntoIterator for $name<$($t),+> {
            type Item = <$inner as IntoIterator>::Item;
            type IntoIter = <$inner as IntoIterator>::IntoIter;
            fn into_iter(self) -> Self::IntoIter { self.inner.into_iter() }
        }
        impl<'a, $($t: NyxusData),+> IntoIterator for &'a $name<$($t),+> {
            type Item = <&'a $inner as IntoIterator>::Item;
            type IntoIter = <&'a $inner as IntoIterator>::IntoIter;
            fn into_iter(self) -> Self::IntoIter { (&self.inner).into_iter() }
        }
        // SAFETY: the only owned carrier is the std container instantiated with
        // permanent Nyxus; every key/value satisfies the recursive contract.
        unsafe impl<$($t: NyxusData),+> NyxusData for $name<$($t),+> {
            const __NYXUS_POLICY: [u8; 32] = NATIVE_POLICY;
        }
    };
}
container!(Vec<T>, std::vec::Vec<T, Nyxus>);
container!(Map<K,V>, BTreeMap<K,V,Nyxus>);
container!(Set<T>, BTreeSet<T,Nyxus>);
container!(Queue<T>, VecDeque<T,Nyxus>);
macro_rules! mutable_iterator {
    ($name:ident<$($t:ident),+>, $inner:ty) => {
        impl<'a, $($t: NyxusData),+> IntoIterator for &'a mut $name<$($t),+> {
            type Item = <&'a mut $inner as IntoIterator>::Item;
            type IntoIter = <&'a mut $inner as IntoIterator>::IntoIter;
            fn into_iter(self) -> Self::IntoIter { (&mut self.inner).into_iter() }
        }
    };
}
mutable_iterator!(Vec<T>, std::vec::Vec<T, Nyxus>);
mutable_iterator!(Map<K,V>, BTreeMap<K,V,Nyxus>);
mutable_iterator!(Queue<T>, VecDeque<T,Nyxus>);

impl<T: NyxusData> Vec<T> {
    pub fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_in(capacity, Nyxus)
    }
    pub fn with_capacity_in(capacity: usize, allocator: Nyxus) -> Self {
        Self {
            inner: std::vec::Vec::with_capacity_in(capacity, allocator),
        }
    }
    pub fn split_off(&mut self, at: usize) -> Self {
        Self::from_std(self.inner.split_off(at))
    }
    pub fn into_boxed_slice(self) -> Box<[T]> {
        Box::from_std(self.inner.into_boxed_slice())
    }
    /// Move admitted elements from a transient container, allocating its buffer
    /// in Nyxus. No allocator-relabeling or raw-pointer cast occurs.
    pub fn from_transient(values: std::vec::Vec<T>) -> Self {
        values.into_iter().collect()
    }
    pub fn into_transient(self) -> std::vec::Vec<T> {
        self.into_iter().collect()
    }
}
impl<T: NyxusData> std::borrow::Borrow<[T]> for Vec<T> {
    fn borrow(&self) -> &[T] {
        self
    }
}
impl<T: NyxusData> AsRef<[T]> for Vec<T> {
    fn as_ref(&self) -> &[T] {
        self
    }
}
impl<T: NyxusData> Queue<T> {
    pub fn with_capacity(capacity: usize) -> Self {
        Self::with_capacity_in(capacity, Nyxus)
    }
    pub fn with_capacity_in(capacity: usize, allocator: Nyxus) -> Self {
        Self {
            inner: VecDeque::with_capacity_in(capacity, allocator),
        }
    }
    pub fn split_off(&mut self, at: usize) -> Self {
        Self::from_std(self.inner.split_off(at))
    }
}
impl<K: NyxusData + Ord, V: NyxusData> Map<K, V> {
    pub fn split_off<Q: Ord + ?Sized>(&mut self, key: &Q) -> Self
    where
        K: std::borrow::Borrow<Q>,
    {
        Self::from_std(self.inner.split_off(key))
    }
}
impl<T: NyxusData + Ord> Set<T> {
    pub fn split_off<Q: Ord + ?Sized>(&mut self, key: &Q) -> Self
    where
        T: std::borrow::Borrow<Q>,
    {
        Self::from_std(self.inner.split_off(key))
    }
}
macro_rules! sequence {
    ($name:ident $(, $bound:ident)?) => {
        impl<T: NyxusData $(+ $bound)?> FromIterator<T> for $name<T> {
            fn from_iter<I: IntoIterator<Item=T>>(values: I) -> Self {
                let mut result = Self::new(); result.inner.extend(values); result
            }
        }
        impl<T: NyxusData $(+ $bound)?> Extend<T> for $name<T> {
            fn extend<I: IntoIterator<Item=T>>(&mut self, values: I) { self.inner.extend(values); }
        }
        impl<T: NyxusData $(+ $bound)?, const N: usize> From<[T;N]> for $name<T> {
            fn from(values: [T;N]) -> Self { values.into_iter().collect() }
        }
        impl<T: NyxusData + Serialize> Serialize for $name<T> {
            fn serialize<S: Serializer>(&self, serializer:S) -> Result<S::Ok,S::Error> {
                let mut out=serializer.serialize_seq(Some(self.inner.len()))?;
                for value in &self.inner { out.serialize_element(value)?; }
                out.end()
            }
        }
        impl<'de,T: NyxusData + Deserialize<'de> $(+ $bound)?> Deserialize<'de> for $name<T> {
            fn deserialize<D:Deserializer<'de>>(deserializer:D)->Result<Self,D::Error> {
                struct Read<T>(core::marker::PhantomData<T>);
                impl<'de,T:NyxusData+Deserialize<'de> $(+ $bound)?> Visitor<'de> for Read<T> {
                    type Value=$name<T>;
                    fn expecting(&self,f:&mut fmt::Formatter<'_>)->fmt::Result { f.write_str("a Nyxus sequence") }
                    fn visit_seq<A:SeqAccess<'de>>(self,mut input:A)->Result<Self::Value,A::Error> {
                        let mut result=$name::new();
                        while let Some(value)=input.next_element()? { result.extend(core::iter::once(value)); }
                        Ok(result)
                    }
                }
                deserializer.deserialize_seq(Read(core::marker::PhantomData))
            }
        }
    };
}
sequence!(Vec);
sequence!(Queue);
sequence!(Set, Ord);
impl<K: NyxusData + Ord, V: NyxusData> FromIterator<(K, V)> for Map<K, V> {
    fn from_iter<I: IntoIterator<Item = (K, V)>>(values: I) -> Self {
        let mut result = Self::new();
        result.inner.extend(values);
        result
    }
}
impl<K: NyxusData + Ord, V: NyxusData> Extend<(K, V)> for Map<K, V> {
    fn extend<I: IntoIterator<Item = (K, V)>>(&mut self, values: I) {
        self.inner.extend(values);
    }
}
impl<K: NyxusData + Serialize, V: NyxusData + Serialize> Serialize for Map<K, V> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut out = serializer.serialize_map(Some(self.inner.len()))?;
        for (key, value) in &self.inner {
            out.serialize_entry(key, value)?;
        }
        out.end()
    }
}
impl<'de, K: NyxusData + Deserialize<'de> + Ord, V: NyxusData + Deserialize<'de>> Deserialize<'de>
    for Map<K, V>
{
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Read<K, V>(core::marker::PhantomData<(K, V)>);
        impl<'de, K: NyxusData + Deserialize<'de> + Ord, V: NyxusData + Deserialize<'de>>
            Visitor<'de> for Read<K, V>
        {
            type Value = Map<K, V>;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a Nyxus ordered map")
            }
            fn visit_map<A: MapAccess<'de>>(self, mut input: A) -> Result<Self::Value, A::Error> {
                let mut result = Map::new();
                while let Some((key, value)) = input.next_entry()? {
                    result.insert(key, value);
                }
                Ok(result)
            }
        }
        deserializer.deserialize_map(Read(core::marker::PhantomData))
    }
}

/// An immutable shared native value allocated with Nyxus. Interior-mutability
/// cells are excluded by the NyxusData bound. Cloning preserves std Rc counts.
#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Rc<T: NyxusData + ?Sized> {
    inner: std::rc::Rc<T, Nyxus>,
}
#[repr(transparent)]
pub struct Weak<T: NyxusData + ?Sized> {
    inner: std::rc::Weak<T, Nyxus>,
}
impl<T: NyxusData> Rc<T> {
    pub fn new(value: T) -> Self {
        Self::new_in(value, Nyxus)
    }
    pub fn new_in(value: T, allocator: Nyxus) -> Self {
        Self {
            inner: std::rc::Rc::new_in(value, allocator),
        }
    }
    pub fn try_new(value: T) -> Result<Self, AllocError> {
        std::rc::Rc::try_new_in(value, Nyxus).map(Self::from_std)
    }
    pub fn try_unwrap(this: Self) -> Result<T, Self> {
        std::rc::Rc::try_unwrap(this.inner).map_err(Self::from_std)
    }
    pub fn make_mut(this: &mut Self) -> &mut T
    where
        T: Clone,
    {
        std::rc::Rc::make_mut(&mut this.inner)
    }
}
impl<T: NyxusData + ?Sized> Rc<T> {
    pub fn from_std(inner: std::rc::Rc<T, Nyxus>) -> Self {
        Self { inner }
    }
    pub fn into_std(self) -> std::rc::Rc<T, Nyxus> {
        self.inner
    }
    pub fn strong_count(this: &Self) -> usize {
        std::rc::Rc::strong_count(&this.inner)
    }
    pub fn weak_count(this: &Self) -> usize {
        std::rc::Rc::weak_count(&this.inner)
    }
    pub fn ptr_eq(this: &Self, other: &Self) -> bool {
        std::rc::Rc::ptr_eq(&this.inner, &other.inner)
    }
    pub fn downgrade(this: &Self) -> Weak<T> {
        Weak {
            inner: std::rc::Rc::downgrade(&this.inner),
        }
    }
    pub fn get_mut(this: &mut Self) -> Option<&mut T> {
        std::rc::Rc::get_mut(&mut this.inner)
    }
    pub fn as_ptr(this: &Self) -> *const T {
        std::rc::Rc::as_ptr(&this.inner)
    }
}
impl<T: NyxusData + ?Sized> Clone for Rc<T> {
    fn clone(&self) -> Self {
        Self::from_std(self.inner.clone())
    }
}
impl<T: NyxusData + ?Sized> Deref for Rc<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.inner
    }
}
impl<T: NyxusData + ?Sized> AsRef<T> for Rc<T> {
    fn as_ref(&self) -> &T {
        self
    }
}
impl<T: NyxusData + ?Sized> Clone for Weak<T> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
        }
    }
}
impl<T: NyxusData + ?Sized> Weak<T> {
    pub fn upgrade(&self) -> Option<Rc<T>> {
        self.inner.upgrade().map(Rc::from_std)
    }
    pub fn strong_count(&self) -> usize {
        self.inner.strong_count()
    }
    pub fn weak_count(&self) -> usize {
        self.inner.weak_count()
    }
    pub fn ptr_eq(&self, other: &Self) -> bool {
        self.inner.ptr_eq(&other.inner)
    }
}
impl<T: NyxusData> Default for Weak<T> {
    fn default() -> Self {
        Self {
            inner: std::rc::Weak::new_in(Nyxus),
        }
    }
}
// SAFETY: concrete typed counts/payloads all use Nyxus and admitted data;
// the marker's associated constant prevents a trait-object/vtable payload.
unsafe impl<T: NyxusData + ?Sized> NyxusData for Rc<T> {
    const __NYXUS_POLICY: [u8; 32] = NATIVE_POLICY;
}
unsafe impl<T: NyxusData + ?Sized> NyxusData for Weak<T> {
    const __NYXUS_POLICY: [u8; 32] = NATIVE_POLICY;
}
impl<T: NyxusData + Serialize + ?Sized> Serialize for Rc<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (**self).serialize(serializer)
    }
}
impl<'de, T: NyxusData + Deserialize<'de>> Deserialize<'de> for Rc<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::new)
    }
}

/// An owning native Box with an explicit Nyxus allocation.
#[repr(transparent)]
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Box<T: NyxusData + ?Sized> {
    inner: std::boxed::Box<T, Nyxus>,
}
impl<T: NyxusData> Box<T> {
    pub fn new(value: T) -> Self {
        Self::new_in(value, Nyxus)
    }
    pub fn new_in(value: T, allocator: Nyxus) -> Self {
        Self {
            inner: std::boxed::Box::new_in(value, allocator),
        }
    }
    pub fn into_inner(self) -> T {
        *self.inner
    }
}
impl<T: NyxusData + ?Sized> Box<T> {
    pub fn from_std(inner: std::boxed::Box<T, Nyxus>) -> Self {
        Self { inner }
    }
    pub fn into_std(self) -> std::boxed::Box<T, Nyxus> {
        self.inner
    }
}
impl<T: NyxusData + Clone> Clone for Box<T> {
    fn clone(&self) -> Self {
        Self::new((**self).clone())
    }
}
impl<T: NyxusData + ?Sized> Deref for Box<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.inner
    }
}
impl<T: NyxusData + ?Sized> DerefMut for Box<T> {
    fn deref_mut(&mut self) -> &mut T {
        &mut self.inner
    }
}
// SAFETY: the exact native owning Box uses Nyxus for admitted T.
unsafe impl<T: NyxusData + ?Sized> NyxusData for Box<T> {
    const __NYXUS_POLICY: [u8; 32] = NATIVE_POLICY;
}
impl<T: NyxusData + Serialize + ?Sized> Serialize for Box<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        (**self).serialize(serializer)
    }
}
impl<'de, T: NyxusData + Deserialize<'de>> Deserialize<'de> for Box<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        T::deserialize(deserializer).map(Self::new)
    }
}
