use core::fmt;

/// Request, field or output failure without an implicit full-message copy.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Error {
    /// The message or selected field exceeds its declared byte limit.
    Limit,
    /// The source is shorter than the compiled fixed header.
    Truncated,
    /// The message discriminator differs from Tripwire's discriminator.
    Magic,
    /// The compiled schema identity differs from the request identity.
    Schema,
    /// The encoded fixed-header length differs from the compiled layout.
    Header,
    /// A header location or selected data range is outside its owner.
    Bounds,
    /// Caller storage cannot hold the selected output.
    BufferTooSmall,
    /// A boolean field contains a byte other than zero or one.
    InvalidBool,
    /// Fetched text is not valid UTF-8.
    Utf8,
    /// Fallible allocation of an encoded message or owned field buffer failed.
    Allocation,
    /// The source could not supply bytes, or no IC message is available.
    Source,
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "Tripwire {self:?}")
    }
}

impl core::error::Error for Error {}
