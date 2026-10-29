use crate::{Encoded, Error, MAGIC, MAX_HEADER_LEN, PREFIX_LEN, Scalar};
use alloc::vec::Vec;
use core::sync::atomic::{Ordering, compiler_fence};

// A generated schema is two scalar immediates. Keeping each short store in a
// separate non-inlined helper prevents the pair from becoming one pooled SIMD
// constant load. The array's alignment is one, so ordinary safe stores also
// support an unaligned caller buffer. Actual target output is probe-qualified.
#[inline(never)]
fn write_schema_word<const WORD: u64>(output: &mut [u8; 8]) {
    *output = WORD.to_le_bytes();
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
/// order; descriptors contain byte offsets relative to the start of the message.
pub struct Builder<'output, const N: usize> {
    storage: &'output mut [u8],
    length: usize,
}

impl<'output, const N: usize> Builder<'output, N> {
    #[inline]
    fn initialize_header(storage: &mut [u8]) -> Result<&mut [u8], Error> {
        const {
            assert!(N >= PREFIX_LEN && N <= MAX_HEADER_LEN);
        }
        let header = storage.get_mut(..N).ok_or(Error::BufferTooSmall)?;
        header.fill(0);
        header[..4].copy_from_slice(&MAGIC);
        header[4..8].copy_from_slice(&(N as u32).to_le_bytes());
        Ok(header)
    }

    /// Initialize exactly the header with a runtime-supplied schema identity.
    /// Custom clients may choose their schema at runtime; spare storage is untouched.
    pub fn new(storage: &'output mut [u8], schema: [u8; 16]) -> Result<Self, Error> {
        let header = Self::initialize_header(storage)?;
        header[8..PREFIX_LEN].copy_from_slice(&schema);
        Ok(Self { storage, length: N })
    }

    /// Initialize a generated header using its two little-endian schema words.
    /// The format and checks are identical to [`Self::new`]. Generated literals
    /// avoid requiring a read from an initialized read-only schema allocation.
    #[inline]
    pub fn new_static<const LO: u64, const HI: u64>(
        storage: &'output mut [u8],
    ) -> Result<Self, Error> {
        let header = Self::initialize_header(storage)?;
        write_schema_word::<LO>((&mut header[8..16]).try_into().expect("compiled schema word"));
        // Compiler ordering only: this is not thread synchronization. It keeps
        // these scalar stores separate without requiring a Wasm fence opcode.
        compiler_fence(Ordering::SeqCst);
        write_schema_word::<HI>(
            (&mut header[16..PREFIX_LEN])
                .try_into()
                .expect("compiled schema word"),
        );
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

#[cfg(test)]
mod tests {
    use super::*;
    const LO: u64 = 0x0706_0504_0302_0100;
    const HI: u64 = 0x0f0e_0d0c_0b0a_0908;
    const SCHEMA: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

    #[test]
    fn static_words_preserve_dynamic_bytes_in_unaligned_storage() {
        let mut dynamic = [0xa5; 48];
        let mut generated = [0xa5; 48];
        let payload = [0, 255, 17, 33];
        let mut builder = Builder::<41>::new(&mut dynamic[1..], SCHEMA).unwrap();
        builder.scalar(24, true).unwrap();
        builder.scalar(25, u64::MAX).unwrap();
        builder.bytes::<4>(33, &payload).unwrap();
        assert_eq!(builder.finish().len(), 45);
        let mut builder = Builder::<41>::new_static::<LO, HI>(&mut generated[1..]).unwrap();
        builder.scalar(24, true).unwrap();
        builder.scalar(25, u64::MAX).unwrap();
        builder.bytes::<4>(33, &payload).unwrap();
        assert_eq!(builder.finish().len(), 45);
        assert_eq!(generated, dynamic);
        assert_eq!(generated[0], 0xa5);
        assert_eq!(generated[46..], [0xa5; 2]);
    }

    #[test]
    fn static_short_header_refuses_before_writes() {
        let mut storage = [0xa5; 23];
        assert!(matches!(
            Builder::<24>::new_static::<LO, HI>(&mut storage),
            Err(Error::BufferTooSmall)
        ));
        assert_eq!(storage, [0xa5; 23]);
    }

    #[test]
    fn static_maximum_header_keeps_unused_fields_zero_and_spare_untouched() {
        let mut dynamic = [0xa5; 2049];
        let mut generated = [0xa5; 2049];
        Builder::<2048>::new(&mut dynamic, SCHEMA).unwrap().finish();
        Builder::<2048>::new_static::<LO, HI>(&mut generated)
            .unwrap()
            .finish();
        assert_eq!(generated, dynamic);
        assert!(generated[PREFIX_LEN..2048].iter().all(|byte| *byte == 0));
        assert_eq!(generated[2048], 0xa5);
    }
}
