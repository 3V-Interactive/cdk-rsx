use crate::{Encoded, Error, MAGIC, MAX_HEADER_LEN, PREFIX_LEN, Scalar};
use alloc::vec::Vec;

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
/// order; descriptors contain byte offsets relative to the start of the message.
pub struct Builder<'output, const N: usize> {
    storage: &'output mut [u8],
    length: usize,
}

impl<'output, const N: usize> Builder<'output, N> {
    /// Initialize exactly the compiled header, leaving spare storage untouched.
    pub fn new(storage: &'output mut [u8], schema: [u8; 16]) -> Result<Self, Error> {
        const {
            assert!(N >= PREFIX_LEN && N <= MAX_HEADER_LEN);
        }
        let header = storage.get_mut(..N).ok_or(Error::BufferTooSmall)?;
        header.fill(0);
        header[..4].copy_from_slice(&MAGIC);
        header[4..8].copy_from_slice(&(N as u32).to_le_bytes());
        header[8..PREFIX_LEN].copy_from_slice(&schema);
        Ok(Self { storage, length: N })
    }

    /// Write one generated scalar field without changing payload placement.
    pub fn scalar<T: Scalar>(&mut self, offset: usize, value: T) -> Result<(), Error> {
        let end = offset.checked_add(T::WIDTH).ok_or(Error::Bounds)?;
        if offset < PREFIX_LEN || end > N {
            return Err(Error::Bounds);
        }
        value.write_le(&mut self.storage[offset..end])
    }

    /// Append a bounded byte field and write its fixed-header descriptor.
    /// A refusal occurs before modifying this field's descriptor or body.
    pub fn bytes<const MAX: usize>(
        &mut self,
        descriptor_offset: usize,
        bytes: &[u8],
    ) -> Result<(), Error> {
        if bytes.len() > MAX || bytes.len() > u32::MAX as usize {
            return Err(Error::Limit);
        }
        let descriptor_end = descriptor_offset.checked_add(8).ok_or(Error::Bounds)?;
        if descriptor_offset < PREFIX_LEN || descriptor_end > N {
            return Err(Error::Bounds);
        }
        let end = self.length.checked_add(bytes.len()).ok_or(Error::Limit)?;
        if end > u32::MAX as usize {
            return Err(Error::Limit);
        }
        let output = self
            .storage
            .get_mut(self.length..end)
            .ok_or(Error::BufferTooSmall)?;
        output.copy_from_slice(bytes);
        // Descriptor integers are message-relative offsets and byte lengths,
        // never pointers or runtime field identities. They remain u32 on both
        // Wasm targets and native hosts; consumers use the same static schema.
        self.storage[descriptor_offset..descriptor_offset + 4]
            .copy_from_slice(&(self.length as u32).to_le_bytes());
        self.storage[descriptor_offset + 4..descriptor_end]
            .copy_from_slice(&(bytes.len() as u32).to_le_bytes());
        self.length = end;
        Ok(())
    }

    /// Append UTF-8 text under its declared byte bound.
    pub fn text<const MAX: usize>(
        &mut self,
        descriptor_offset: usize,
        text: &str,
    ) -> Result<(), Error> {
        self.bytes::<MAX>(descriptor_offset, text.as_bytes())
    }

    /// Return only bytes written by the completed generated builder.
    /// Caller storage may be reused after the returned loan ends.
    pub fn finish(self) -> &'output [u8] {
        &self.storage[..self.length]
    }
}
