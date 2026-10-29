use crate::{
    BytesView, Error, FixedScalar, MAGIC, MAX_HEADER_LEN, PREFIX_LEN, Scalar, Source, TextView,
};

/// One compiled fixed header borrowing its original message source.
///
/// The generated message type chooses `N`; storage is exactly `[u8; N]`, with no
/// heap allocation and no maximum-sized scratch reservation. Variable fields are
/// checked only when their named accessor is called, then copied only on demand.
pub struct Request<'message, const N: usize> {
    source: &'message dyn Source,
    header: [u8; N],
    length: usize,
}

impl<'message, const N: usize> Request<'message, N> {
    /// Read the prefix and fixed header for one compiled schema.
    ///
    /// Admission checks total size before copying. Invalid prefix/schema/header
    /// length reads no variable data and no fixed-header suffix. `N` must be
    /// between [`PREFIX_LEN`] and [`MAX_HEADER_LEN`] at compilation.
    pub fn open(
        source: &'message dyn Source,
        schema: [u8; 16],
        max_bytes: usize,
    ) -> Result<Self, Error> {
        const {
            assert!(N >= PREFIX_LEN && N <= MAX_HEADER_LEN);
        }
        let length = source.len();
        if length > max_bytes || length > u32::MAX as usize {
            return Err(Error::Limit);
        }
        if length < N {
            return Err(Error::Truncated);
        }
        let mut header = [0; N];
        source.copy_range(0, &mut header[..PREFIX_LEN])?;
        // New explicit Tripwire route: fixed TPW1/length/schema bytes, without
        // Serde, field IDs, runtime schema lookup or a fallback Wire decoder.
        // The generated schema freezes field order, widths and bounds. An
        // incompatible declaration requires coordinated producers/consumers.
        if header[..4] != MAGIC {
            return Err(Error::Magic);
        }
        if u32::read_le(&header[4..8])? as usize != N {
            return Err(Error::Header);
        }
        if header[8..PREFIX_LEN] != schema {
            return Err(Error::Schema);
        }
        if N != PREFIX_LEN {
            source.copy_range(PREFIX_LEN, &mut header[PREFIX_LEN..])?;
        }
        Ok(Self {
            source,
            header,
            length,
        })
    }

    /// Complete source length, without reading its payload.
    pub fn message_len(&self) -> usize {
        self.length
    }

    /// Read an all-bit-valid field at a compiled, statically checked location.
    /// The layout assertion executes at compilation; this reads no source bytes.
    #[inline]
    pub fn fixed<T: FixedScalar, const OFFSET: usize>(&self) -> T {
        const {
            assert!(OFFSET >= PREFIX_LEN && OFFSET <= N);
            assert!(T::WIDTH <= N - OFFSET);
        }
        // Only sealed all-bit-valid types can enter this path. The const layout
        // proof makes width errors unreachable and permits ordinary safe slice
        // checks to fold away. Bool continues through scalar's value validation.
        T::read_le(&self.header[OFFSET..OFFSET + T::WIDTH])
            .expect("compiled Tripwire fixed field width")
    }

    /// Read a generated fixed-width field from the already-copied header.
    pub fn scalar<T: Scalar>(&self, offset: usize) -> Result<T, Error> {
        let end = offset.checked_add(T::WIDTH).ok_or(Error::Bounds)?;
        if offset < PREFIX_LEN {
            return Err(Error::Bounds);
        }
        T::read_le(self.header.get(offset..end).ok_or(Error::Bounds)?)
    }

    /// Validate one byte-field descriptor without copying the data it names.
    pub fn bytes<const MAX: usize>(
        &self,
        descriptor_offset: usize,
    ) -> Result<BytesView<'message, MAX>, Error> {
        let start = self.scalar::<u32>(descriptor_offset)?;
        let length_offset = descriptor_offset.checked_add(4).ok_or(Error::Bounds)?;
        let length = self.scalar::<u32>(length_offset)?;
        if length as usize > MAX {
            return Err(Error::Limit);
        }
        let end = start.checked_add(length).ok_or(Error::Bounds)?;
        if (start as usize) < N || end as usize > self.length {
            return Err(Error::Bounds);
        }
        Ok(BytesView::new(self.source, start as usize, length as usize))
    }

    /// Validate one text descriptor; UTF-8 is checked only when text is fetched.
    pub fn text<const MAX: usize>(
        &self,
        descriptor_offset: usize,
    ) -> Result<TextView<'message, MAX>, Error> {
        self.bytes(descriptor_offset).map(TextView::new)
    }
}
