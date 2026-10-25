//! RRT errors and unchanged logical payload admission bounds.

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Bounds,
    Capacity,
    Corrupt(&'static str),
    AlreadyExists,
    NotFound,
    Busy,
    InvalidInput(&'static str),
    Codec(&'static str),
    BudgetExceeded,
    Overflow,
    Memory(cdk_rsx_store::Error),
}
impl From<cdk_rsx_store::Error> for Error {
    fn from(error: cdk_rsx_store::Error) -> Self { Self::Memory(error) }
}
impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
pub type Result<T> = core::result::Result<T, Error>;

/// Logical payload size for admission, independent of Rust allocation capacity
/// and sharing. Application records supply a truthful size matching their
/// protocol. This trait never serializes or grants access to stored memory.
pub trait PayloadSize {
    const FIXED_BYTES: Option<usize> = None;
    fn payload_bytes(&self) -> usize;
}
macro_rules! fixed {
    ($($ty:ty => $bytes:expr),* $(,)?) => {$(
        impl PayloadSize for $ty {
            const FIXED_BYTES: Option<usize> = Some($bytes);
            fn payload_bytes(&self) -> usize { $bytes }
        }
    )*};
}
fixed!(
    () => 0, bool => 1, u8 => 1, i8 => 1, u16 => 2, i16 => 2,
    u32 => 4, i32 => 4, f32 => 4, u64 => 8, i64 => 8, f64 => 8,
    u128 => 16, i128 => 16,
);
impl PayloadSize for str {
    fn payload_bytes(&self) -> usize {
        4usize.saturating_add(self.len())
    }
}
impl PayloadSize for String {
    fn payload_bytes(&self) -> usize {
        self.as_str().payload_bytes()
    }
}
impl<T: PayloadSize> PayloadSize for [T] {
    fn payload_bytes(&self) -> usize {
        let body = match T::FIXED_BYTES {
            Some(n) => self.len().saturating_mul(n),
            None => self
                .iter()
                .fold(0usize, |n, v| n.saturating_add(v.payload_bytes())),
        };
        4usize.saturating_add(body)
    }
}
impl<T: PayloadSize> PayloadSize for Vec<T> {
    fn payload_bytes(&self) -> usize {
        self.as_slice().payload_bytes()
    }
}
impl<T: PayloadSize + ?Sized> PayloadSize for std::rc::Rc<T> {
    const FIXED_BYTES: Option<usize> = T::FIXED_BYTES;
    fn payload_bytes(&self) -> usize {
        (**self).payload_bytes()
    }
}
impl<T: PayloadSize + ?Sized> PayloadSize for Box<T> {
    const FIXED_BYTES: Option<usize> = T::FIXED_BYTES;
    fn payload_bytes(&self) -> usize {
        (**self).payload_bytes()
    }
}
impl<T: PayloadSize> PayloadSize for Option<T> {
    fn payload_bytes(&self) -> usize {
        1usize.saturating_add(self.as_ref().map_or(0, PayloadSize::payload_bytes))
    }
}

/// Hylix durable carriers used by the separate RRts port.
pub mod hylix;
