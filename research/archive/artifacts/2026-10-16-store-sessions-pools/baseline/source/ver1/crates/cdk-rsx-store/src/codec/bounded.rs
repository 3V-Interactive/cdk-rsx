//! Bounded transient values with canonical persistent representations.
use super::{combine_schema, encode_sized, hash_schema_name, take_sized, validate_codec_bound};
use crate::{Codec, Error, ResourceId, Result};
use core::cmp::Ordering;

/// An inline vector with at most `N` values. The bound is part of its schema.
///
/// Each value has its own length prefix, so variable-size codecs and resource
/// handles work without padding. Large collections should use a persistent
/// Map or Deque instead of copying the entire vector on each read/write.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BoundedVec<T, const N: usize>(Vec<T>);

impl<T: Codec, const N: usize> BoundedVec<T, N> {
    pub fn new(values: Vec<T>) -> Result<Self> {
        let () = Self::VALIDATE;
        if values.len() > N {
            return Err(Error::Codec("vector exceeds declared element bound"));
        }
        Ok(Self(values))
    }
    pub fn push(&mut self, value: T) -> Result<()> {
        let () = Self::VALIDATE;
        if self.0.len() == N {
            return Err(Error::Capacity);
        }
        self.0.push(value);
        Ok(())
    }
    pub fn pop(&mut self) -> Option<T> {
        self.0.pop()
    }
    pub fn as_slice(&self) -> &[T] {
        &self.0
    }
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.0
    }
    pub fn into_vec(self) -> Vec<T> {
        self.0
    }
}
impl<T: Codec, const N: usize> Default for BoundedVec<T, N> {
    fn default() -> Self {
        let () = Self::VALIDATE;
        Self(Vec::new())
    }
}
impl<T: Codec, const N: usize> TryFrom<Vec<T>> for BoundedVec<T, N> {
    type Error = Error;
    fn try_from(values: Vec<T>) -> Result<Self> {
        Self::new(values)
    }
}
impl<T, const N: usize> AsRef<[T]> for BoundedVec<T, N> {
    fn as_ref(&self) -> &[T] {
        &self.0
    }
}
impl<T, const N: usize> core::ops::Deref for BoundedVec<T, N> {
    type Target = [T];
    fn deref(&self) -> &[T] {
        &self.0
    }
}
impl<T: Codec, const N: usize> Codec for BoundedVec<T, N> {
    const CONTRACT: crate::codec::ContractId = crate::codec::ContractHash::codec(
        "bounded-vector",
        Self::SCHEMA,
        Self::MAX_SIZE,
        Self::REFERENCE_DEPTH,
    )
    .u64(N as u64)
    .child(T::CONTRACT)
    .finish();
    const SCHEMA: u64 = combine_schema(
        combine_schema(hash_schema_name("icrustmem.v1.bounded-vector"), T::SCHEMA),
        N as u64,
    );
    const MAX_SIZE: usize = 4 + N * (4 + T::MAX_SIZE);
    const REFERENCE_DEPTH: Option<u32> = if N == 0 { Some(0) } else { T::REFERENCE_DEPTH };
    const VALIDATE: () = {
        let () = T::VALIDATE;
        assert!(N <= u32::MAX as usize, "vector count exceeds u32 framing");
        validate_codec_bound(Self::MAX_SIZE);
    };
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        let start = out.len();
        let result = (|| {
            (self.0.len() as u32).encode(out)?;
            for value in &self.0 {
                encode_sized(value, out)?;
            }
            Ok(())
        })();
        if result.is_err() {
            out.truncate(start);
        }
        result
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        if bytes.len() < 4 || bytes.len() > Self::MAX_SIZE {
            return Err(Error::Codec("invalid vector length"));
        }
        let count = u32::decode(&bytes[..4])? as usize;
        let mut bytes = &bytes[4..];
        // Validate mandatory element prefixes before allocating. Even a
        // zero-sized codec needs four bytes per element in this format.
        if count > N || count > bytes.len() / 4 {
            return Err(Error::Codec("invalid vector element count"));
        }
        // Do not reserve `count * size_of::<T>()` from untrusted prefixes:
        // a tiny malformed payload may name a large count of large values.
        // Decode each element before growing the native vector.
        let mut values = Vec::new();
        for _ in 0..count {
            values.push(T::decode(take_sized(&mut bytes, T::MAX_SIZE)?)?);
        }
        if !bytes.is_empty() {
            return Err(Error::Codec("trailing vector bytes"));
        }
        Ok(Self(values))
    }
    fn visit_references(&self, visitor: &mut dyn FnMut(ResourceId)) {
        for value in &self.0 {
            value.visit_references(visitor);
        }
    }
}

/// An unsigned integer whose magnitude occupies at most `N` bytes (`8*N` bits).
///
/// This is a bounded numeric domain, not Motoko's unbounded `Nat`. Choose a
/// bound from the application contract and use checked operations/conversions.
/// The canonical encoding is the shortest little-endian magnitude; zero is
/// empty. Larger bounds change the codec schema even if a value still fits.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BoundedNat<const N: usize>(Vec<u8>);
impl<const N: usize> BoundedNat<N> {
    pub fn zero() -> Self {
        let () = Self::VALIDATE;
        Self(Vec::new())
    }
    /// Accept a little-endian magnitude, discarding redundant high zero bytes.
    /// The normalized magnitude must fit the declared bound.
    pub fn from_le_bytes(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        let end = bytes
            .iter()
            .rposition(|byte| *byte != 0)
            .map_or(0, |i| i + 1);
        if end > N {
            return Err(Error::Overflow);
        }
        Ok(Self(bytes[..end].to_vec()))
    }
    pub fn from_u128(value: u128) -> Result<Self> {
        Self::from_le_bytes(&value.to_le_bytes())
    }
    pub fn as_le_bytes(&self) -> &[u8] {
        &self.0
    }
    pub fn is_zero(&self) -> bool {
        self.0.is_empty()
    }
    pub fn to_u128(&self) -> Result<u128> {
        if self.0.len() > 16 {
            return Err(Error::Overflow);
        }
        let mut bytes = [0u8; 16];
        bytes[..self.0.len()].copy_from_slice(&self.0);
        Ok(u128::from_le_bytes(bytes))
    }
    pub fn checked_add(&self, other: &Self) -> Option<Self> {
        let len = self.0.len().max(other.0.len());
        let mut result = Vec::with_capacity(len);
        let mut carry = 0u16;
        for index in 0..len {
            let sum = u16::from(self.0.get(index).copied().unwrap_or(0))
                + u16::from(other.0.get(index).copied().unwrap_or(0))
                + carry;
            result.push(sum as u8);
            carry = sum >> 8;
        }
        if carry != 0 {
            if len == N {
                return None;
            }
            result.push(carry as u8);
        }
        Some(Self(result))
    }
    pub fn checked_sub(&self, other: &Self) -> Option<Self> {
        if self < other {
            return None;
        }
        let mut result = Vec::with_capacity(self.0.len());
        let mut borrow = 0i16;
        for (index, &left) in self.0.iter().enumerate() {
            let difference =
                i16::from(left) - i16::from(other.0.get(index).copied().unwrap_or(0)) - borrow;
            result.push(difference as u8);
            borrow = i16::from(difference < 0);
        }
        while result.last() == Some(&0) {
            result.pop();
        }
        Some(Self(result))
    }
}
impl<const N: usize> Default for BoundedNat<N> {
    fn default() -> Self {
        Self::zero()
    }
}
impl<const N: usize> Ord for BoundedNat<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .len()
            .cmp(&other.0.len())
            .then_with(|| self.0.iter().rev().cmp(other.0.iter().rev()))
    }
}
impl<const N: usize> PartialOrd for BoundedNat<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<const N: usize> TryFrom<u128> for BoundedNat<N> {
    type Error = Error;
    fn try_from(value: u128) -> Result<Self> {
        Self::from_u128(value)
    }
}
impl<const N: usize> Codec for BoundedNat<N> {
    const SCHEMA: u64 = combine_schema(hash_schema_name("icrustmem.v1.bounded-nat.le"), N as u64);
    const MAX_SIZE: usize = N;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    const VALIDATE: () = {
        assert!(N > 0, "integer magnitude bound must be positive");
        validate_codec_bound(Self::MAX_SIZE);
    };
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        out.extend_from_slice(&self.0);
        Ok(())
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        if bytes.len() > N || bytes.last() == Some(&0) {
            return Err(Error::Codec("noncanonical or oversized natural magnitude"));
        }
        Ok(Self(bytes.to_vec()))
    }
}

/// A signed integer with at most `N` magnitude bytes. The range is symmetric:
/// `-(2^(8*N)-1)..=2^(8*N)-1`. There is only one representation of zero.
///
/// The canonical encoding is a sign byte (0 positive, 1 negative) followed by
/// the shortest little-endian magnitude. Zero encodes as a single zero byte.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BoundedInt<const N: usize> {
    negative: bool,
    magnitude: BoundedNat<N>,
}
impl<const N: usize> BoundedInt<N> {
    pub fn from_parts(negative: bool, magnitude: BoundedNat<N>) -> Self {
        let () = Self::VALIDATE;
        Self {
            negative: negative && !magnitude.is_zero(),
            magnitude,
        }
    }
    pub fn from_i128(value: i128) -> Result<Self> {
        Ok(Self::from_parts(
            value < 0,
            BoundedNat::from_u128(value.unsigned_abs())?,
        ))
    }
    pub fn magnitude(&self) -> &BoundedNat<N> {
        &self.magnitude
    }
    pub fn is_negative(&self) -> bool {
        self.negative
    }
    pub fn to_i128(&self) -> Result<i128> {
        let magnitude = self.magnitude.to_u128()?;
        if self.negative && magnitude == 1u128 << 127 {
            return Ok(i128::MIN);
        }
        let magnitude = i128::try_from(magnitude).map_err(|_| Error::Overflow)?;
        Ok(if self.negative { -magnitude } else { magnitude })
    }
    pub fn negated(&self) -> Self {
        Self::from_parts(!self.negative, self.magnitude.clone())
    }
    pub fn checked_add(&self, other: &Self) -> Option<Self> {
        if self.negative == other.negative {
            return Some(Self::from_parts(
                self.negative,
                self.magnitude.checked_add(&other.magnitude)?,
            ));
        }
        if self.magnitude >= other.magnitude {
            Some(Self::from_parts(
                self.negative,
                self.magnitude.checked_sub(&other.magnitude)?,
            ))
        } else {
            Some(Self::from_parts(
                other.negative,
                other.magnitude.checked_sub(&self.magnitude)?,
            ))
        }
    }
    pub fn checked_sub(&self, other: &Self) -> Option<Self> {
        self.checked_add(&other.negated())
    }
}
impl<const N: usize> Default for BoundedInt<N> {
    fn default() -> Self {
        Self::from_parts(false, BoundedNat::zero())
    }
}
impl<const N: usize> Ord for BoundedInt<N> {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self.negative, other.negative) {
            (true, false) => Ordering::Less,
            (false, true) => Ordering::Greater,
            (false, false) => self.magnitude.cmp(&other.magnitude),
            (true, true) => other.magnitude.cmp(&self.magnitude),
        }
    }
}
impl<const N: usize> PartialOrd for BoundedInt<N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl<const N: usize> TryFrom<i128> for BoundedInt<N> {
    type Error = Error;
    fn try_from(value: i128) -> Result<Self> {
        Self::from_i128(value)
    }
}
impl<const N: usize> Codec for BoundedInt<N> {
    const SCHEMA: u64 = combine_schema(
        hash_schema_name("icrustmem.v1.bounded-int.sign-le"),
        N as u64,
    );
    const MAX_SIZE: usize = N + 1;
    const REFERENCE_DEPTH: Option<u32> = Some(0);
    const VALIDATE: () = {
        let () = BoundedNat::<N>::VALIDATE;
        validate_codec_bound(Self::MAX_SIZE);
    };
    fn encode(&self, out: &mut Vec<u8>) -> Result<()> {
        let () = Self::VALIDATE;
        out.push(u8::from(self.negative));
        self.magnitude.encode(out)
    }
    fn decode(bytes: &[u8]) -> Result<Self> {
        let () = Self::VALIDATE;
        let Some((&sign, bytes)) = bytes.split_first() else {
            return Err(Error::Codec("missing integer sign"));
        };
        if sign > 1 || (sign == 1 && bytes.is_empty()) {
            return Err(Error::Codec("invalid sign or negative zero"));
        }
        Ok(Self {
            negative: sign == 1,
            magnitude: BoundedNat::decode(bytes)?,
        })
    }
}
