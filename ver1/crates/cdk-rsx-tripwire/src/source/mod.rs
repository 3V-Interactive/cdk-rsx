use crate::Error;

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

    fn copy_range(&self, offset: usize, destination: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(destination.len()).ok_or(Error::Bounds)?;
        let bytes = self.bytes.get(offset..end).ok_or(Error::Bounds)?;
        destination.copy_from_slice(bytes);
        Ok(())
    }
}

/// Lend a bounded source to a synchronous callback whose result cannot borrow it.
/// No bytes are copied by this helper; generated requests read their own header.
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
