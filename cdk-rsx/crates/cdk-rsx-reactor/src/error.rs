//! Errors from orchestration admission, transport and owned storage operations.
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
    fn from(error: cdk_rsx_store::Error) -> Self {
        Self::Memory(error)
    }
}
impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for Error {}
pub type Result<T> = core::result::Result<T, Error>;
