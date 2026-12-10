use crate::{Encoded, Error, MAX_FIXED_LEN, Scalar};
use alloc::vec::Vec;

/// Owned encoded bytes in a caller-sized inline buffer.
///
/// Generated Args construct this with `encode_stack::<CAPACITY>()`, using their
/// existing checked encoder. Only the completed prefix is exposed or replied;
/// spare capacity is private. Construction initializes the complete capacity
/// and allocates no heap storage.
pub struct StackEncoded<const CAPACITY: usize> {
    bytes: [u8; CAPACITY],
    length: usize,
}

impl<const CAPACITY: usize> StackEncoded<CAPACITY> {
    /// Encode once into owned inline storage and publish its exact prefix.
    ///
    /// An encoder error publishes no output. The successful slice must begin at
    /// this destination and fit its capacity; a foreign or shifted slice fails
    /// with [`Error::Bounds`]. Generated Args retain all their ordinary field,
    /// child and output-size checks through `encode_into`.
    pub fn encode_with(
        encode: impl for<'output> FnOnce(&'output mut [u8]) -> Result<&'output [u8], Error>,
    ) -> Result<Self, Error> {
        let mut bytes = [0; CAPACITY];
        let pointer = bytes.as_ptr();
        let length = {
            let written = encode(&mut bytes)?;
            if written.as_ptr() != pointer || written.len() > CAPACITY {
                return Err(Error::Bounds);
            }
            written.len()
        };
        Ok(Self { bytes, length })
    }

    /// Completed encoded length, excluding unused capacity.
    pub const fn len(&self) -> usize {
        self.length
    }

    pub const fn is_empty(&self) -> bool {
        self.length == 0
    }

    /// Borrow only the completed encoded prefix.
    pub fn as_slice(&self) -> &[u8] {
        &self.bytes[..self.length]
    }
}

impl<const CAPACITY: usize> AsRef<[u8]> for StackEncoded<CAPACITY> {
    fn as_ref(&self) -> &[u8] {
        self.as_slice()
    }
}

/// Allocate zeroed message output fallibly for generated client builders.
/// Request opening and lazy reads do not use this helper or allocate output.
pub fn allocate(length: usize) -> Result<Encoded, Error> {
    if length > u32::MAX as usize {
        return Err(Error::Limit);
    }
    let mut output = Vec::new();
    output
        .try_reserve_exact(length)
        .map_err(|_| Error::Allocation)?;
    output.resize(length, 0);
    Ok(output)
}

/// Fixed-layout construction in reusable caller storage.
///
/// Generated builders supply every declared field and propagate every error
/// before publishing [`Self::finish`]. Variable data is appended in declaration
/// order, with cumulative payload-relative ends in the fixed area. The last
/// variable field omits its end because the exact message length supplies it.
pub struct Builder<'output, const N: usize> {
    storage: &'output mut [u8],
    length: usize,
}

impl<'output, const N: usize> Builder<'output, N> {
    /// Initialize exactly the fixed area; spare storage remains untouched.
    pub fn new(storage: &'output mut [u8]) -> Result<Self, Error> {
        const {
            assert!(N <= MAX_FIXED_LEN);
        }
        storage.get_mut(..N).ok_or(Error::BufferTooSmall)?.fill(0);
        Ok(Self { storage, length: N })
    }

    /// Write one generated scalar field without changing payload placement.
    pub fn scalar<T: Scalar>(&mut self, offset: usize, value: T) -> Result<(), Error> {
        let end = offset.checked_add(T::WIDTH).ok_or(Error::Bounds)?;
        if end > N {
            return Err(Error::Bounds);
        }
        value.write_le(&mut self.storage[offset..end])
    }

    /// Append a bounded byte field and write its optional payload-end boundary.
    /// A refusal occurs before modifying this field's boundary or body.
    pub fn bytes<const MAX: usize>(
        &mut self,
        boundary: Option<usize>,
        bytes: &[u8],
    ) -> Result<(), Error> {
        if bytes.len() > MAX || bytes.len() > u32::MAX as usize {
            return Err(Error::Limit);
        }
        let boundary_end = match boundary {
            Some(offset) => {
                let end = offset.checked_add(4).ok_or(Error::Bounds)?;
                if end > N {
                    return Err(Error::Bounds);
                }
                Some(end)
            }
            None => None,
        };
        let end = self.length.checked_add(bytes.len()).ok_or(Error::Limit)?;
        if end > u32::MAX as usize {
            return Err(Error::Limit);
        }
        self.storage
            .get_mut(self.length..end)
            .ok_or(Error::BufferTooSmall)?
            .copy_from_slice(bytes);
        if let (Some(offset), Some(boundary_end)) = (boundary, boundary_end) {
            self.storage[offset..boundary_end].copy_from_slice(&((end - N) as u32).to_le_bytes());
        }
        self.length = end;
        Ok(())
    }

    /// Encode one bounded child directly into its final payload region.
    /// The boundary and published length advance only after complete success.
    /// Partial writes after an encoder error remain outside the finished prefix.
    pub fn encoded<const MAX: usize>(
        &mut self,
        boundary: Option<usize>,
        length: usize,
        encode: impl for<'region> FnOnce(&'region mut [u8]) -> Result<&'region [u8], Error>,
    ) -> Result<(), Error> {
        if length > MAX || length > u32::MAX as usize {
            return Err(Error::Limit);
        }
        let boundary_end = match boundary {
            Some(offset) => {
                let end = offset.checked_add(4).ok_or(Error::Bounds)?;
                if end > N {
                    return Err(Error::Bounds);
                }
                Some(end)
            }
            None => None,
        };
        let end = self.length.checked_add(length).ok_or(Error::Limit)?;
        if end > u32::MAX as usize {
            return Err(Error::Limit);
        }
        let output = self
            .storage
            .get_mut(self.length..end)
            .ok_or(Error::BufferTooSmall)?;
        let expected_pointer = output.as_ptr();
        let written = encode(output)?;
        if written.as_ptr() != expected_pointer || written.len() != length {
            return Err(Error::Bounds);
        }
        if let (Some(offset), Some(boundary_end)) = (boundary, boundary_end) {
            self.storage[offset..boundary_end].copy_from_slice(&((end - N) as u32).to_le_bytes());
        }
        self.length = end;
        Ok(())
    }

    /// Encode one bounded child directly into the remaining payload region
    /// without a separate pre-pass to compute its length.
    /// The boundary and published length advance only after complete success.
    pub fn write_encoded<const MAX: usize>(
        &mut self,
        boundary: Option<usize>,
        encode: impl for<'region> FnOnce(&'region mut [u8]) -> Result<&'region [u8], Error>,
    ) -> Result<(), Error> {
        let boundary_end = match boundary {
            Some(offset) => {
                let end = offset.checked_add(4).ok_or(Error::Bounds)?;
                if end > N {
                    return Err(Error::Bounds);
                }
                Some(end)
            }
            None => None,
        };
        let output = self
            .storage
            .get_mut(self.length..)
            .ok_or(Error::BufferTooSmall)?;
        let expected_pointer = output.as_ptr();
        let available = output.len();
        let written = encode(output)?;
        let length = written.len();
        if written.as_ptr() != expected_pointer || length > available {
            return Err(Error::Bounds);
        }
        if length > MAX || length > u32::MAX as usize {
            return Err(Error::Limit);
        }
        let end = self.length.checked_add(length).ok_or(Error::Limit)?;
        if end > u32::MAX as usize {
            return Err(Error::Limit);
        }
        if let (Some(offset), Some(boundary_end)) = (boundary, boundary_end) {
            self.storage[offset..boundary_end].copy_from_slice(&((end - N) as u32).to_le_bytes());
        }
        self.length = end;
        Ok(())
    }

    /// Append UTF-8 text under its declared byte bound.
    pub fn text<const MAX: usize>(
        &mut self,
        boundary: Option<usize>,
        text: &str,
    ) -> Result<(), Error> {
        self.bytes::<MAX>(boundary, text.as_bytes())
    }

    /// Return only bytes written by the completed generated builder.
    /// Caller storage may be reused after the returned loan ends.
    pub fn finish(self) -> &'output [u8] {
        &self.storage[..self.length]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unaligned_storage_contains_only_scalars_boundaries_and_payload() {
        let mut storage = [0xa5; 24];
        let payload = [0, 255, 17, 33];
        let mut builder = Builder::<13>::new(&mut storage[1..]).unwrap();
        builder.scalar(0, true).unwrap();
        builder.scalar(1, u64::MAX).unwrap();
        builder.bytes::<4>(Some(9), &payload).unwrap();
        builder.bytes::<1>(None, b"z").unwrap();
        let encoded = builder.finish();
        assert_eq!(&encoded[..9], &[1, 255, 255, 255, 255, 255, 255, 255, 255]);
        assert_eq!(&encoded[9..13], &4_u32.to_le_bytes());
        assert_eq!(&encoded[13..], &[0, 255, 17, 33, b'z']);
        assert_eq!(storage[0], 0xa5);
        assert_eq!(storage[19..], [0xa5; 5]);
    }

    #[test]
    fn short_fixed_area_refuses_before_writes() {
        let mut storage = [0xa5; 7];
        assert!(matches!(
            Builder::<8>::new(&mut storage),
            Err(Error::BufferTooSmall)
        ));
        assert_eq!(storage, [0xa5; 7]);
    }

    #[test]
    fn zero_fixed_area_and_maximum_fixed_area_leave_spare_storage_untouched() {
        let mut storage = [0xa5; 2049];
        assert!(Builder::<0>::new(&mut storage).unwrap().finish().is_empty());
        assert_eq!(storage, [0xa5; 2049]);
        Builder::<2048>::new(&mut storage).unwrap().finish();
        assert!(storage[..2048].iter().all(|byte| *byte == 0));
        assert_eq!(storage[2048], 0xa5);
    }
}
