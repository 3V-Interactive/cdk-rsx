use crate::{BytesView, Error, FixedScalar, MAX_FIXED_LEN, Scalar, Source, TextView};

/// One compiled fixed area borrowing its exact original message source.
///
/// The generated message type chooses `N`; storage is exactly `[u8; N]`, with no
/// heap allocation and no maximum-sized scratch reservation. Variable fields are
/// checked only when their named accessor is called, then copied only on demand.
/// Producer and consumer must agree on the compiled positional contract.
pub struct Request<'message, const N: usize> {
    source: &'message dyn Source,
    fixed: [u8; N],
    length: usize,
}

impl<'message, const N: usize> Request<'message, N> {
    /// Read the compiled fixed area, without reading any variable payload.
    ///
    /// Total-size and truncation admission precede the copy. `N` must not exceed
    /// [`MAX_FIXED_LEN`] at compilation. A zero-byte fixed area needs no copy.
    /// The source describes exactly this frame: its length supplies the final
    /// payload boundary. No magic, encoded length or schema word is present.
    pub fn open(source: &'message dyn Source, max_bytes: usize) -> Result<Self, Error> {
        const {
            assert!(N <= MAX_FIXED_LEN);
        }
        let length = source.len();
        if length > max_bytes || length > u32::MAX as usize {
            return Err(Error::Limit);
        }
        if length < N {
            return Err(Error::Truncated);
        }
        let mut fixed = [0; N];
        if N != 0 {
            source.copy_range(0, &mut fixed)?;
        }
        Ok(Self {
            source,
            fixed,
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
            assert!(OFFSET <= N);
            assert!(T::WIDTH <= N - OFFSET);
        }
        // Only sealed all-bit-valid types can enter this path. The const layout
        // proof makes width errors unreachable and permits ordinary safe slice
        // checks to fold away. Bool continues through scalar's value validation.
        T::read_le(&self.fixed[OFFSET..OFFSET + T::WIDTH])
            .expect("compiled Tripwire fixed field width")
    }

    /// Read a fixed-width field from the already-copied fixed area.
    pub fn scalar<T: Scalar>(&self, offset: usize) -> Result<T, Error> {
        let end = offset.checked_add(T::WIDTH).ok_or(Error::Bounds)?;
        T::read_le(self.fixed.get(offset..end).ok_or(Error::Bounds)?)
    }

    /// Validate one packed byte field without copying the data it names.
    ///
    /// Boundaries contain cumulative payload-relative ends. The first field has
    /// no preceding boundary; the final field has no stored end boundary. Only
    /// the selected interval is validated, in constant time.
    pub fn bytes<const MAX: usize>(
        &self,
        previous_boundary: Option<usize>,
        boundary: Option<usize>,
    ) -> Result<BytesView<'message, MAX>, Error> {
        let payload_length = self.length - N;
        let start = match previous_boundary {
            Some(offset) => self.scalar::<u32>(offset)? as usize,
            None => 0,
        };
        let end = match boundary {
            Some(offset) => self.scalar::<u32>(offset)? as usize,
            None => payload_length,
        };
        if start > end || end > payload_length {
            return Err(Error::Bounds);
        }
        let length = end - start;
        if length > MAX {
            return Err(Error::Limit);
        }
        // Admission proves N + end <= source length, so this addition cannot
        // overflow even on wasm32. Source offsets remain integers, not pointers.
        Ok(BytesView::new(self.source, N + start, length))
    }

    /// Validate one text interval; UTF-8 is checked only when text is fetched.
    pub fn text<const MAX: usize>(
        &self,
        previous_boundary: Option<usize>,
        boundary: Option<usize>,
    ) -> Result<TextView<'message, MAX>, Error> {
        self.bytes(previous_boundary, boundary).map(TextView::new)
    }
}
