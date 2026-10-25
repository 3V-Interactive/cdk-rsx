//! Small owned encodings for collection workspaces.
//!
//! This is transient byte ownership, not a persisted representation. Keeping
//! short encodings inline avoids a separate allocation for every decoded key
//! while preserving the exact saved bytes, including for custom codecs.

use super::{Codec, to_bytes};
use crate::Result;
use core::ops::Deref;

const INLINE_BYTES: usize = 32;

#[derive(Clone, Debug)]
enum Repr {
    Inline { len: u8, bytes: [u8; INLINE_BYTES] },
    Heap(Vec<u8>),
}

/// An owned encoding with inline storage for up to 32 bytes.
///
/// Collection authors can retain or clone small encoded fields without a heap
/// allocation. Larger encodings use one owned byte vector. This container has
/// no codec or persistent identity; it belongs only to transient workspaces.
#[derive(Clone, Debug)]
pub struct EncodedBytes(Repr);

impl EncodedBytes {
    /// Preserve an existing encoding exactly. The caller validates its codec
    /// and bound; this constructor neither decodes nor re-encodes the bytes.
    pub fn from_slice(bytes: &[u8]) -> Self {
        if bytes.len() <= INLINE_BYTES {
            let mut inline = [0; INLINE_BYTES];
            inline[..bytes.len()].copy_from_slice(bytes);
            Self(Repr::Inline {
                len: bytes.len() as u8,
                bytes: inline,
            })
        } else {
            Self(Repr::Heap(bytes.to_vec()))
        }
    }

    /// Encode a bounded value into owned storage. Small exact-width codecs use
    /// `encode_fixed` directly; built-in scalar encoders allocate nothing.
    /// Custom `encode_fixed` implementations retain responsibility for their
    /// own temporary work. Variable or larger encodings use `to_bytes` and move
    /// its allocation, rather than copying it into a second vector.
    ///
    /// Invalid fixed-width declarations fail during compilation:
    /// ```compile_fail
    /// use cdk_rsx_store::{Codec, Result, codec::EncodedBytes};
    /// struct Invalid;
    /// impl Codec for Invalid {
    ///     const SCHEMA: u64 = 1;
    ///     const MAX_SIZE: usize = 1;
    ///     const FIXED_SIZE: Option<usize> = Some(2);
    ///     fn encode(&self, _: &mut Vec<u8>) -> Result<()> { Ok(()) }
    ///     fn decode(_: &[u8]) -> Result<Self> { Ok(Self) }
    /// }
    /// let _ = EncodedBytes::from_value(&Invalid);
    /// ```
    pub fn from_value<T: Codec>(value: &T) -> Result<Self> {
        let () = T::VALIDATE;
        let () = const {
            if let Some(size) = T::FIXED_SIZE {
                assert!(size <= T::MAX_SIZE, "fixed encoding exceeds maximum size");
            }
        };
        if let Some(size) = T::FIXED_SIZE {
            if size <= INLINE_BYTES {
                let mut bytes = [0; INLINE_BYTES];
                value.encode_fixed(&mut bytes[..size])?;
                return Ok(Self(Repr::Inline {
                    len: size as u8,
                    bytes,
                }));
            }
        }
        let bytes = to_bytes(value)?;
        if bytes.len() <= INLINE_BYTES {
            Ok(Self::from_slice(&bytes))
        } else {
            Ok(Self(Repr::Heap(bytes)))
        }
    }

    pub fn as_slice(&self) -> &[u8] {
        match &self.0 {
            Repr::Inline { len, bytes } => &bytes[..usize::from(*len)],
            Repr::Heap(bytes) => bytes,
        }
    }

    pub fn len(&self) -> usize {
        self.as_slice().len()
    }

    pub fn is_empty(&self) -> bool {
        self.as_slice().is_empty()
    }
}

impl AsRef<[u8]> for EncodedBytes {
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

impl Deref for EncodedBytes {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}
