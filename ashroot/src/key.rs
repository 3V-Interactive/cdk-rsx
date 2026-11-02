//! Resource-free keys with canonical, target-independent fixed encodings.
//!
//! Encoded bytes identify keys; ordered indexes compare `Ord`, not byte order.
//! In particular, little-endian integer bytes are not lexicographically sorted.
use crate::{Error, Result};
use cdk_rsx_engine_nyxus::NyxusData;
use core::cmp::Ordering;

const KEY_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("key.rs");

/// A small owning-free value suitable for a row ID or index key on every backend.
///
/// `encode` receives exactly `WIDTH` bytes and fills every byte. `decode` accepts
/// exactly that width and rejects noncanonical encodings and invalid values.
/// Encoded bytes need not have the same ordering as `Ord`.
///
/// # Safety
/// Values own no allocations, references, code pointers, stable offsets or other
/// resources, and permit no interior mutation. Encoding is deterministic and
/// injective over equality: equal keys have exactly equal canonical bytes, and
/// distinct keys have distinct bytes. `Ord` is total and agrees with `Eq`.
/// `POLICY` covers encoding, validity, comparison and all interpretation helpers.
/// `WIDTH` and encoded meaning do not depend on the target pointer width.
pub unsafe trait Key: Copy + Ord + NyxusData + 'static {
    const WIDTH: usize;
    const POLICY: [u8; 32];
    fn encode(&self, out: &mut [u8]);
    fn decode(bytes: &[u8]) -> Result<Self>;
}

/// A key with actual inclusive extrema for bounded ordered index operations.
///
/// Implementations must supply the least and greatest values under their `Ord`.
/// A sentinel outside the valid key domain is not an acceptable bound.
///
/// # Safety
/// MIN and MAX are actual inclusive extrema. Ordered index equality/reverse
/// lookup uses them and must never omit a valid primary identity.
pub unsafe trait PrimaryKey: Key {
    const MIN: Self;
    const MAX: Self;
}

const fn policy(name: &str, width: usize, children: &[[u8; 32]]) -> [u8; 32] {
    // Width is a contract input, not an implicit native-size interpretation.
    let mut width_input = [0; 32];
    let width_bytes = (width as u64).to_le_bytes();
    let mut index = 0;
    while index < width_bytes.len() {
        width_input[index] = width_bytes[index];
        index += 1;
    }
    let source = cdk_rsx_memory_abi::semantic_contract(name, &[], &[KEY_POLICY, width_input]);
    cdk_rsx_memory_abi::semantic_contract(
        "ashroot-key-children-v1",
        &[],
        &[
            source,
            cdk_rsx_memory_abi::semantic_contract(name, &[], children),
        ],
    )
}

macro_rules! integer_keys {
    ($($ty:ty),+ $(,)?) => {$(
        // SAFETY: exact-width LE bytes canonically identify every integer;
        // integers own nothing, and their ordinary comparison is a total order.
        unsafe impl Key for $ty {
            const WIDTH: usize = core::mem::size_of::<Self>();
            const POLICY: [u8; 32] = policy(
                concat!("ashroot-", stringify!($ty), "-le-v1"), Self::WIDTH, &[],
            );
            fn encode(&self, out: &mut [u8]) {
                out.copy_from_slice(&self.to_le_bytes());
            }
            fn decode(bytes: &[u8]) -> Result<Self> {
                Ok(Self::from_le_bytes(bytes.try_into().map_err(|_| Error::InvalidKey)?))
            }
        }
        unsafe impl PrimaryKey for $ty {
            const MIN: Self = <$ty>::MIN;
            const MAX: Self = <$ty>::MAX;
        }
    )+ };
}
integer_keys!(u8, u16, u32, u64, u128, i8, i16, i32, i64, i128);

// SAFETY: unit has one resource-free value and one zero-byte encoding.
unsafe impl Key for () {
    const WIDTH: usize = 0;
    const POLICY: [u8; 32] = policy("ashroot-unit-v1", 0, &[]);
    fn encode(&self, out: &mut [u8]) {
        assert!(out.is_empty(), "unit key width");
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.is_empty() {
            Ok(())
        } else {
            Err(Error::InvalidKey)
        }
    }
}
unsafe impl PrimaryKey for () {
    const MIN: Self = ();
    const MAX: Self = ();
}

// SAFETY: only 0 and 1 decode, and bool's order is false before true.
unsafe impl Key for bool {
    const WIDTH: usize = 1;
    const POLICY: [u8; 32] = policy("ashroot-bool-01-v1", 1, &[]);
    fn encode(&self, out: &mut [u8]) {
        out.copy_from_slice(&[u8::from(*self)]);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        match bytes {
            [0] => Ok(false),
            [1] => Ok(true),
            _ => Err(Error::InvalidKey),
        }
    }
}
unsafe impl PrimaryKey for bool {
    const MIN: Self = false;
    const MAX: Self = true;
}

macro_rules! tuple_key {
    ($name:literal; $($ty:ident $value:ident $field:tt),+ $(,)?) => {
        // SAFETY: fixed field widths make concatenation injective. All fields
        // are resource-free keys; tuple Ord is lexicographic and agrees with Eq.
        unsafe impl<$($ty: Key),+> Key for ($($ty,)+) {
            const WIDTH: usize = {
                let width = 0usize;
                $(let width = width.checked_add($ty::WIDTH).expect("tuple key width overflow");)+
                width
            };
            const POLICY: [u8; 32] = policy($name, Self::WIDTH, &[$($ty::POLICY),+]);
            fn encode(&self, out: &mut [u8]) {
                assert_eq!(out.len(), Self::WIDTH, "tuple key width");
                let mut rest = out;
                $(
                    let (field, remaining) = rest.split_at_mut($ty::WIDTH);
                    self.$field.encode(field);
                    rest = remaining;
                )+
                let _ = rest;
            }
            fn decode(bytes: &[u8]) -> Result<Self> {
                if bytes.len() != Self::WIDTH { return Err(Error::InvalidKey); }
                let mut rest = bytes;
                $(
                    let (field, remaining) = rest.split_at($ty::WIDTH);
                    let $value = $ty::decode(field)?;
                    rest = remaining;
                )+
                let _ = rest;
                Ok(($($value,)+))
            }
        }
        unsafe impl<$($ty: PrimaryKey),+> PrimaryKey for ($($ty,)+) {
            const MIN: Self = ($($ty::MIN,)+);
            const MAX: Self = ($($ty::MAX,)+);
        }
    };
}
tuple_key!("ashroot-tuple2-v1"; A a 0, B b 1);
tuple_key!("ashroot-tuple3-v1"; A a 0, B b 1, C c 2);
tuple_key!("ashroot-tuple4-v1"; A a 0, B b 1, C c 2, D d 3);

/// At most `N` UTF-8 bytes stored inline, with lexicographic text ordering.
///
/// Encoding is a little-endian `u32` length followed by exactly `N` bytes. Every
/// byte after the text is zero; decoders reject nonzero padding. Bounds count
/// bytes, so construction never truncates a code point or a string.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Text<const N: usize> {
    len: u32,
    bytes: [u8; N],
}
impl<const N: usize> Text<N> {
    /// Copy a complete string into the inline key, rejecting excess byte length.
    pub fn new(text: &str) -> Result<Self> {
        let len = u32::try_from(text.len()).map_err(|_| Error::InvalidKey)?;
        if text.len() > N {
            return Err(Error::InvalidKey);
        }
        let mut bytes = [0; N];
        bytes[..text.len()].copy_from_slice(text.as_bytes());
        Ok(Self { len, bytes })
    }
    pub fn as_str(&self) -> &str {
        // SAFETY: fields are private; new and decode admit only complete UTF-8.
        unsafe { core::str::from_utf8_unchecked(self.as_bytes()) }
    }
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len as usize]
    }
    pub fn len(&self) -> usize {
        self.len as usize
    }
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }
}
impl<const N: usize> TryFrom<&str> for Text<N> {
    type Error = Error;
    fn try_from(text: &str) -> Result<Self> {
        Self::new(text)
    }
}
impl<const N: usize> AsRef<str> for Text<N> {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}
impl<const N: usize> PartialOrd for Text<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<const N: usize> Ord for Text<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.as_bytes().cmp(other.as_bytes())
    }
}
// SAFETY: the complete value is inline scalar data. The key policy includes its
// private validity, encoding, padding and comparison interpretation.
unsafe impl<const N: usize> NyxusData for Text<N> {
    const __NYXUS_POLICY: [u8; 32] = <Self as Key>::POLICY;
}
// SAFETY: construction and decoding preserve UTF-8 and zero padding. Length
// disambiguates trailing NUL characters, so equality and canonical bytes agree.
unsafe impl<const N: usize> Key for Text<N> {
    const WIDTH: usize = {
        assert!(N <= u32::MAX as usize - 4, "text key width exceeds u32");
        N.checked_add(4).expect("text key width overflow")
    };
    const POLICY: [u8; 32] = policy("ashroot-text-u32-zero-tail-v1", Self::WIDTH, &[]);
    fn encode(&self, out: &mut [u8]) {
        assert_eq!(out.len(), Self::WIDTH, "text key width");
        out[..4].copy_from_slice(&self.len.to_le_bytes());
        out[4..].copy_from_slice(&self.bytes);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() != Self::WIDTH {
            return Err(Error::InvalidKey);
        }
        let len = u32::from_le_bytes(bytes[..4].try_into().map_err(|_| Error::InvalidKey)?);
        let end = len as usize;
        if end > N || bytes[4 + end..].iter().any(|byte| *byte != 0) {
            return Err(Error::InvalidKey);
        }
        core::str::from_utf8(&bytes[4..4 + end]).map_err(|_| Error::InvalidKey)?;
        let mut payload = [0; N];
        payload.copy_from_slice(&bytes[4..]);
        Ok(Self {
            len,
            bytes: payload,
        })
    }
}

/// Reverse a key's ordering while preserving its exact canonical encoding.
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Desc<K: Key>(pub K);
impl<K: Key> PartialOrd for Desc<K> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<K: Key> Ord for Desc<K> {
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.cmp(&self.0)
    }
}
// SAFETY: the wrapper adds no resources or mutation to the resource-free key.
unsafe impl<K: Key> NyxusData for Desc<K> {
    const __NYXUS_POLICY: [u8; 32] = <Self as Key>::POLICY;
}
// SAFETY: byte identity and equality are unchanged; reversing a total order
// preserves totality and its agreement with Eq.
unsafe impl<K: Key> Key for Desc<K> {
    const WIDTH: usize = K::WIDTH;
    const POLICY: [u8; 32] = policy("ashroot-descending-v1", K::WIDTH, &[K::POLICY]);
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        K::decode(bytes).map(Self)
    }
}
unsafe impl<K: PrimaryKey> PrimaryKey for Desc<K> {
    const MIN: Self = Self(K::MAX);
    const MAX: Self = Self(K::MIN);
}

/// Local adapter avoids imposing SDK codec traits on every application key.
#[cfg(any(feature = "hylix", feature = "minima"))]
#[repr(transparent)]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Encoded<K: Key>(pub K);
#[cfg(any(feature = "hylix", feature = "minima"))]
// SAFETY: the sole field is resource-free admitted data.
unsafe impl<K: Key> NyxusData for Encoded<K> {
    const __NYXUS_POLICY: [u8; 32] = policy("ashroot-encoded-key-v1", K::WIDTH, &[K::POLICY]);
}
#[cfg(feature = "hylix")]
impl<K: Key> cdk_rsx_engine_hylix::Codec for Encoded<K> {
    const SIZE: usize = K::WIDTH;
    const __CODEC_POLICY: [u8; 32] = policy("ashroot-hylix-key-v1", K::WIDTH, &[K::POLICY]);
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_hylix::Result<Self> {
        K::decode(bytes)
            .map(Self)
            .map_err(|_| cdk_rsx_engine_hylix::Error::Bounds)
    }
}
#[cfg(feature = "hylix")]
// SAFETY: keys contain no stable owning edges; snapshots and retirement are inert.
unsafe impl<K: Key> cdk_rsx_engine_hylix::HylixValue for Encoded<K> {
    fn retire(self, _: &mut dyn cdk_rsx_engine_hylix::Storage) -> cdk_rsx_engine_hylix::Result<()> {
        Ok(())
    }
}
#[cfg(feature = "minima")]
impl<K: Key> cdk_rsx_engine_minima::Fixed for Encoded<K> {
    const WIDTH: usize = K::WIDTH;
    const CONTRACT: [u8; 32] = policy("ashroot-minima-key-v1", K::WIDTH, &[K::POLICY]);
    fn encode(&self, out: &mut [u8]) {
        self.0.encode(out);
    }
    fn decode(bytes: &[u8]) -> cdk_rsx_engine_minima::Result<Self> {
        K::decode(bytes)
            .map(Self)
            .map_err(|_| cdk_rsx_engine_minima::Error::Bounds)
    }
}
#[cfg(feature = "minima")]
// SAFETY: Key explicitly requires canonical Eq bytes and total Ord.
unsafe impl<K: Key> cdk_rsx_engine_minima::FixedKey for Encoded<K> {}

#[cfg(all(test, any(feature = "hylix", feature = "minima")))]
mod adapter_tests {
    use super::*;

    #[test]
    fn backend_adapters_preserve_canonical_key_bytes() {
        let key = (Desc(-9i32), Text::<6>::new("é").unwrap());
        let mut canonical = vec![0; <(Desc<i32>, Text<6>) as Key>::WIDTH];
        key.encode(&mut canonical);
        let encoded = Encoded(key);
        #[cfg(feature = "hylix")]
        {
            use cdk_rsx_engine_hylix::Codec;
            let mut bytes = vec![0xa5; <Encoded<(Desc<i32>, Text<6>)> as Codec>::SIZE];
            Codec::encode(&encoded, &mut bytes);
            assert_eq!(bytes, canonical);
            assert_eq!(
                <Encoded<(Desc<i32>, Text<6>)> as Codec>::decode(&bytes).unwrap(),
                encoded
            );
            bytes[4..8].copy_from_slice(&7u32.to_le_bytes());
            assert!(<Encoded<(Desc<i32>, Text<6>)> as Codec>::decode(&bytes).is_err());
        }
        #[cfg(feature = "minima")]
        {
            use cdk_rsx_engine_minima::Fixed;
            let mut bytes = vec![0xa5; <Encoded<(Desc<i32>, Text<6>)> as Fixed>::WIDTH];
            Fixed::encode(&encoded, &mut bytes);
            assert_eq!(bytes, canonical);
            assert_eq!(
                <Encoded<(Desc<i32>, Text<6>)> as Fixed>::decode(&bytes).unwrap(),
                encoded
            );
            bytes[4..8].copy_from_slice(&7u32.to_le_bytes());
            assert!(<Encoded<(Desc<i32>, Text<6>)> as Fixed>::decode(&bytes).is_err());
        }
    }
}
