//! Failures of byte bounds, capacity and page-provider admission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MemoryError {
    Bounds,
    Capacity,
    Corrupt(&'static str),
    UnsupportedFormat,
    AlreadyExists,
    InvalidInput(&'static str),
    Overflow,
}
impl core::fmt::Display for MemoryError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for MemoryError {}
pub type MemoryResult<T> = core::result::Result<T, MemoryError>;
