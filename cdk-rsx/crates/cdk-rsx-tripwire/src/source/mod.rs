use crate::Error;
use core::mem::MaybeUninit;

/// Read-only access to one immutable message.
///
/// Implementations keep length and contents stable while borrowed, initialize
/// the complete destination on success, and return an error for an unavailable
/// range. A failed copy may modify destination storage. No caller may publish
/// that storage as a successful field read.
pub trait Source {
    /// Complete message length without copying its contents.
    fn len(&self) -> usize;

    /// Whether this source contains no bytes.
    fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Copy exactly the requested message range into initialized caller storage.
    fn copy_range(&self, offset: usize, destination: &mut [u8]) -> Result<(), Error>;

    /// Copy a range into uninitialized storage and return its initialized span.
    ///
    /// The returned slice must cover exactly `destination`, with the same start
    /// pointer and length. Callers publishing owned storage must verify both:
    /// safe implementations can return another valid initialized slice instead.
    /// An error may leave any prefix modified; it publishes no initialized span.
    /// The default initializes storage to zero before using [`Self::copy_range`].
    fn copy_range_uninit<'destination>(
        &self,
        offset: usize,
        destination: &'destination mut [MaybeUninit<u8>],
    ) -> Result<&'destination mut [u8], Error> {
        for byte in destination.iter_mut() {
            byte.write(0);
        }
        // SAFETY: every element was initialized above before making a u8 slice.
        let initialized = unsafe { destination.assume_init_mut() };
        self.copy_range(offset, initialized)?;
        Ok(initialized)
    }

    /// Borrow original bytes for this exact checked range without copying.
    /// The returned span must have `length` bytes and remain stable while this
    /// source is borrowed. Sources without native backing return `None`.
    /// The default neither fetches bytes nor allocates storage.
    fn borrow_range(&self, _offset: usize, _length: usize) -> Option<&[u8]> {
        None
    }
}

/// Native or already-owned message bytes, without another backing allocation.
#[derive(Clone, Copy, Debug)]
pub struct SliceSource<'a> {
    bytes: &'a [u8],
}

impl<'a> SliceSource<'a> {
    /// Borrow immutable message bytes.
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }
}

impl Source for SliceSource<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }

    #[inline]
    fn copy_range(&self, offset: usize, destination: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(destination.len()).ok_or(Error::Bounds)?;
        let bytes = self.bytes.get(offset..end).ok_or(Error::Bounds)?;
        destination.copy_from_slice(bytes);
        Ok(())
    }

    fn copy_range_uninit<'destination>(
        &self,
        offset: usize,
        destination: &'destination mut [MaybeUninit<u8>],
    ) -> Result<&'destination mut [u8], Error> {
        let end = offset.checked_add(destination.len()).ok_or(Error::Bounds)?;
        let bytes = self.bytes.get(offset..end).ok_or(Error::Bounds)?;
        Ok(destination.write_copy_of_slice(bytes))
    }

    fn borrow_range(&self, offset: usize, length: usize) -> Option<&[u8]> {
        let end = offset.checked_add(length)?;
        self.bytes.get(offset..end)
    }
}

/// Lend a bounded source to a synchronous callback whose result cannot borrow it.
/// No bytes are copied by this helper; generated requests read their own fixed area.
pub fn with_source<R>(
    source: &dyn Source,
    max_bytes: usize,
    consume: impl for<'message> FnOnce(&'message dyn Source) -> Result<R, Error>,
) -> Result<R, Error> {
    let length = source.len();
    if length > max_bytes || length > u32::MAX as usize {
        return Err(Error::Limit);
    }
    consume(source)
}

#[cfg(target_family = "wasm")]
struct CurrentSource {
    length: usize,
}

#[cfg(target_family = "wasm")]
impl Source for CurrentSource {
    fn len(&self) -> usize {
        self.length
    }

    fn copy_range(&self, offset: usize, destination: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(destination.len()).ok_or(Error::Bounds)?;
        if end > self.length {
            return Err(Error::Bounds);
        }
        if !destination.is_empty() {
            cdk_rsx_sys::msg_arg_data_copy(destination, offset);
        }
        Ok(())
    }

    fn copy_range_uninit<'destination>(
        &self,
        offset: usize,
        destination: &'destination mut [MaybeUninit<u8>],
    ) -> Result<&'destination mut [u8], Error> {
        let end = offset.checked_add(destination.len()).ok_or(Error::Bounds)?;
        if end > self.length {
            return Err(Error::Bounds);
        }
        if !destination.is_empty() {
            cdk_rsx_sys::msg_arg_data_copy_uninit(destination, offset);
        }
        // SAFETY: the system call fully initializes this exact destination or
        // traps. An empty destination is initialized without making a call.
        Ok(unsafe { destination.assume_init_mut() })
    }
}

/// Lend the current IC argument source within one synchronous call scope.
///
/// The private local source is the call token. Only its borrowed trait object
/// reaches the higher-ranked callback, so neither a request nor a future holding
/// it can escape into another execution. There is no epoch or global registry.
/// The size cap is checked before any message bytes are copied. Native callers
/// receive [`Error::Source`]; use [`with_source`] with [`SliceSource`] for tests.
pub fn with_current<R>(
    max_bytes: usize,
    consume: impl for<'message> FnOnce(&'message dyn Source) -> Result<R, Error>,
) -> Result<R, Error> {
    #[cfg(target_family = "wasm")]
    {
        let token = CurrentSource {
            length: cdk_rsx_sys::msg_arg_data_size(),
        };
        with_source(&token, max_bytes, consume)
    }
    #[cfg(not(target_family = "wasm"))]
    {
        let _ = (max_bytes, consume);
        Err(Error::Source)
    }
}
