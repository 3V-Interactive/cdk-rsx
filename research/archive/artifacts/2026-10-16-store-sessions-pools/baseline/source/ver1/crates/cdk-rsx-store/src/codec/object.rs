//! Compiled persistent object layouts, independent of Rust's native ABI.
//!
//! Layout version one uses little-endian leaves, alignment of at most eight,
//! name-hash order for record fields, and explicit tagged unions. Padding is
//! zeroed on writes and ignored on reads: it is not application state. Variable
//! codecs without a fixed object representation retain their bounded encoding.
use super::{Codec, ContractHash};
use crate::{Error, Result};

pub const ABI_VERSION: u64 = 1;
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
    pub align: usize,
    pub offsets: [usize; N],
}
impl<const N: usize> ObjectLayout<N> {
    pub const fn field_offset(self, index: usize) -> Option<usize> {
        match self.size {
            Some(_) => Some(self.offsets[index]),
            None => None,
        }
    }
}

/// Compute the complete layout during const evaluation. Field order is supplied
/// by the derive's frozen name-ID ordering, not source order or native layout.
#[doc(hidden)]
pub const fn record_layout<const N: usize>(fields: [(Option<usize>, usize); N]) -> ObjectLayout<N> {
    let mut result = ObjectLayout {
        size: Some(0),
        align: 1,
        offsets: [0; N],
    };
    let mut cursor = 0;
    let mut fixed = true;
    let mut index = 0;
    while index < N {
        let (size, align) = fields[index];
        cursor = align_up(cursor, align);
        result.offsets[index] = cursor;
        if align > result.align {
            result.align = align;
        }
        match size {
            Some(size) => {
                cursor = match cursor.checked_add(size) {
                    Some(cursor) => cursor,
                    None => panic!("object layout size overflow"),
                }
            }
            None => fixed = false,
        }
        index += 1;
    }
    result.size = if fixed {
        Some(align_up(cursor, result.align))
    } else {
        None
    };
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
        align,
        offsets: [offset],
    }
}

#[doc(hidden)]
pub const fn validate<T: Codec>() {
    let _ = align_up(0, T::OBJECT_ALIGN);
    if let Some(size) = T::OBJECT_SIZE {
        assert!(
            size <= u32::MAX as usize,
            "object maximum exceeds u32 addressable length"
        );
    }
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
        None => super::with_encoded(value, use_bytes),
    }
}

/// Decode the representation selected at compile time for this codec.
#[inline]
pub fn decode<T: Codec>(bytes: &[u8]) -> Result<T> {
    const { super::validate_codec::<T>() };
    match T::OBJECT_SIZE {
        Some(_) => T::decode_object(bytes),
        None => T::decode(bytes),
    }
}
