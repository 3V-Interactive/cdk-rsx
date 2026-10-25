//! Compiled persistent object layouts, independent of Rust's native ABI.
//!
//! Layout version two uses little-endian leaves, alignment of at most eight,
//! name-hash order for record fields, and explicit tagged unions. Padding is
//! zeroed on writes and ignored on reads: it is not application state. Mixed
//! records use a fixed prefix and packed canonical variable-field tails.
use super::{Codec, ContractHash};
use crate::{Error, Result};

pub const ABI_VERSION: u64 = 2;
/// Larger bounded byte/text values keep variable storage and capacity growth.
pub const INLINE_BYTES_LIMIT: usize = 256;

#[doc(hidden)]
pub const fn schema<T: Codec>() -> u64 {
    let digest = T::OBJECT_CONTRACT;
    super::combine_schema(
        T::SCHEMA,
        u64::from_le_bytes([
            digest[0], digest[1], digest[2], digest[3], digest[4], digest[5], digest[6], digest[7],
        ]),
    )
}

#[doc(hidden)]
pub const fn hash(domain: &str, size: Option<usize>, align: usize) -> ContractHash {
    let hash = ContractHash::codec("rsx-object-layout", ABI_VERSION, 0, Some(0))
        .bytes(domain.as_bytes())
        .u64(align as u64);
    match size {
        Some(size) => hash.u64(1).u64(size as u64),
        None => hash.u64(0),
    }
}

#[doc(hidden)]
pub const fn align_up(size: usize, align: usize) -> usize {
    assert!(
        align.is_power_of_two() && align <= 8,
        "object alignment must be 1, 2, 4 or 8"
    );
    match size.checked_add(align - 1) {
        Some(size) => size & !(align - 1),
        None => panic!("object layout size overflow"),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ObjectLayout<const N: usize> {
    pub size: Option<usize>,
    pub prefix: usize,
    pub align: usize,
    pub offsets: [usize; N],
    pub fixed: [bool; N],
}
impl<const N: usize> ObjectLayout<N> {
    pub const fn field_offset(self, index: usize) -> Option<usize> {
        if self.fixed[index] {
            Some(self.offsets[index])
        } else {
            None
        }
    }
    pub const fn maximum(self, variable_bounds: [usize; N]) -> usize {
        let mut maximum = self.prefix;
        let mut index = 0;
        while index < N {
            if !self.fixed[index] {
                maximum = match maximum.checked_add(variable_bounds[index]) {
                    Some(maximum) => maximum,
                    None => panic!("object maximum size overflow"),
                };
            }
            index += 1;
        }
        maximum
    }
}

/// Compute the complete layout during const evaluation. Field order is supplied
/// by the derive's frozen name-ID ordering, not source order or native layout.
#[doc(hidden)]
pub const fn record_layout<const N: usize>(fields: [(Option<usize>, usize); N]) -> ObjectLayout<N> {
    let mut result = ObjectLayout {
        size: Some(0),
        prefix: 0,
        align: 1,
        offsets: [0; N],
        fixed: [false; N],
    };
    let mut cursor = 0;
    let mut fixed = true;
    let mut index = 0;
    while index < N {
        let (size, declared_align) = fields[index];
        let _ = align_up(0, declared_align);
        let align = if size.is_some() { declared_align } else { 4 };
        cursor = align_up(cursor, align);
        result.offsets[index] = cursor;
        if align > result.align {
            result.align = align;
        }
        match size {
            Some(size) => {
                result.fixed[index] = true;
                cursor = match cursor.checked_add(size) {
                    Some(cursor) => cursor,
                    None => panic!("object layout size overflow"),
                }
            }
            None => {
                fixed = false;
                cursor = match cursor.checked_add(8) {
                    Some(cursor) => cursor,
                    None => panic!("object layout size overflow"),
                };
            }
        }
        index += 1;
    }
    result.prefix = align_up(cursor, result.align);
    result.size = if fixed { Some(result.prefix) } else { None };
    result
}

/// A four-byte little-endian tag followed by one aligned payload slot.
#[doc(hidden)]
pub const fn union_layout<const N: usize>(
    variants: [(Option<usize>, usize); N],
) -> ObjectLayout<1> {
    let mut align = 4;
    let mut maximum = 0;
    let mut fixed = true;
    let mut index = 0;
    while index < N {
        let (size, alignment) = variants[index];
        let _ = align_up(0, alignment);
        if alignment > align {
            align = alignment;
        }
        match size {
            Some(size) => {
                if size > maximum {
                    maximum = size;
                }
            }
            None => fixed = false,
        }
        index += 1;
    }
    let offset = align_up(4, align);
    let size = match offset.checked_add(maximum) {
        Some(size) => align_up(size, align),
        None => panic!("object layout size overflow"),
    };
    ObjectLayout {
        size: if fixed { Some(size) } else { None },
        prefix: if fixed { size } else { 0 },
        align,
        offsets: [offset],
        fixed: [fixed],
    }
}

#[doc(hidden)]
pub const fn validate<T: Codec>() {
    let _ = align_up(0, T::OBJECT_ALIGN);
    if let Some(size) = T::OBJECT_SIZE {
        assert!(
            size == T::OBJECT_PREFIX_SIZE && size == T::OBJECT_MAX_SIZE,
            "fixed object bounds must equal its exact size"
        );
        assert!(
            size <= u32::MAX as usize,
            "object maximum exceeds u32 addressable length"
        );
    }
    assert!(
        T::OBJECT_PREFIX_SIZE <= T::OBJECT_MAX_SIZE,
        "object prefix exceeds its maximum size"
    );
    assert!(
        T::OBJECT_MAX_SIZE <= u32::MAX as usize,
        "object maximum exceeds u32 addressable length"
    );
}

#[doc(hidden)]
#[inline]
pub fn check_size(bytes: &[u8], size: Option<usize>) -> Result<()> {
    if size != Some(bytes.len()) {
        return Err(Error::Codec("wrong object representation length"));
    }
    Ok(())
}

/// Lend a value's object encoding. Small fixed representations use stack
/// workspace; variable values use their ordinary bounded codec.
pub fn with_encoded<T: Codec, R>(
    value: &T,
    use_bytes: impl FnOnce(&[u8]) -> Result<R>,
) -> Result<R> {
    const { super::validate_codec::<T>() };
    match T::OBJECT_SIZE {
        Some(size) if size <= 128 => {
            let mut bytes = [0u8; 128];
            value.encode_object(&mut bytes[..size])?;
            use_bytes(&bytes[..size])
        }
        Some(size) => {
            let mut bytes = vec![0; size];
            value.encode_object(&mut bytes)?;
            use_bytes(&bytes)
        }
        None => {
            let mut bytes = Vec::with_capacity(T::OBJECT_PREFIX_SIZE);
            value.encode_object_variable(&mut bytes)?;
            if bytes.len() < T::OBJECT_PREFIX_SIZE || bytes.len() > T::OBJECT_MAX_SIZE {
                return Err(Error::Codec("object exceeds declared bounds"));
            }
            use_bytes(&bytes)
        }
    }
}

/// Decode the representation selected at compile time for this codec.
#[inline]
pub fn decode<T: Codec>(bytes: &[u8]) -> Result<T> {
    const { super::validate_codec::<T>() };
    match T::OBJECT_SIZE {
        Some(_) => T::decode_object(bytes),
        None if T::OBJECT_PREFIX_SIZE != 0 => T::decode_object(bytes),
        None => T::decode(bytes),
    }
}

/// Append a canonical field tail and install its relative range in the prefix.
#[doc(hidden)]
pub fn encode_tail<T: Codec>(
    value: &T,
    out: &mut Vec<u8>,
    start: usize,
    offset: usize,
) -> Result<()> {
    let tail = out.len();
    value.encode(out)?;
    let len = out
        .len()
        .checked_sub(tail)
        .ok_or(Error::Codec("object tail encoding"))?;
    if len > T::MAX_SIZE {
        return Err(Error::Codec("object tail exceeds field bound"));
    }
    let relative = u32::try_from(tail - start).map_err(|_| Error::Capacity)?;
    let len = u32::try_from(len).map_err(|_| Error::Capacity)?;
    out[start + offset..start + offset + 4].copy_from_slice(&relative.to_le_bytes());
    out[start + offset + 4..start + offset + 8].copy_from_slice(&len.to_le_bytes());
    Ok(())
}

/// Decode exactly the next packed tail. Reject gaps, overlaps and oversized
/// ranges before handing the canonical field bytes to its codec.
#[doc(hidden)]
pub fn decode_tail<T: Codec>(bytes: &[u8], offset: usize, cursor: &mut usize) -> Result<T> {
    let descriptor = bytes
        .get(offset..offset.checked_add(8).ok_or(Error::Bounds)?)
        .ok_or(Error::Codec("object tail descriptor"))?;
    let begin = u32::from_le_bytes(descriptor[..4].try_into().unwrap()) as usize;
    let len = u32::from_le_bytes(descriptor[4..].try_into().unwrap()) as usize;
    if begin != *cursor || len > T::MAX_SIZE {
        return Err(Error::Codec("noncanonical object tail"));
    }
    let end = begin.checked_add(len).ok_or(Error::Bounds)?;
    let tail = bytes
        .get(begin..end)
        .ok_or(Error::Codec("object tail bounds"))?;
    let value = T::decode(tail)?;
    *cursor = end;
    Ok(value)
}
