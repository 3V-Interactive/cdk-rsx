//! Explicit failures; persistent mutation errors abort the host execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Bounds,
    Capacity,
    Corrupt(&'static str),
    UnsupportedFormat,
    SchemaMismatch,
    WrongOwner,
    WrongStore,
    EntropyUnavailable,
    WrongKind,
    StaleHandle,
    StaleCursor,
    AlreadyExists,
    NotFound,
    Retired,
    Busy,
    InvalidInput(&'static str),
    Codec(&'static str),
    BudgetExceeded,
    Overflow,
}
impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
pub type Result<T> = core::result::Result<T, Error>;
