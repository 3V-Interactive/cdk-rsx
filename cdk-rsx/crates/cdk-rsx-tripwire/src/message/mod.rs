use crate::{Error, SourceWindow};

/// A compiled positional message contract and its source-backed/client carriers.
///
/// Generated contracts keep these bounds and encoders consistent. Custom
/// implementations must report truthful finite bounds, keep argument sizing
/// pure and deterministic, and write exactly the successful destination returned
/// by encode_into. No runtime registry exists.
pub trait Message: Sized {
    type View<'message>: 'message;
    type Args<'input>: 'input;
    const MAX_ENCODED_LEN: usize;
    /// Exact canonical encoded width, when every admitted client value has it.
    const FIXED_ENCODED_LEN: Option<usize>;
    #[cfg(not(target_family = "wasm"))]
    const SCHEMA: [u8; 16];
    /// Visit native record descriptors reachable through this compiled contract.
    /// Return false to prune descendants already visited by the client.
    /// Custom contracts can omit descriptors when no native client needs them.
    #[cfg(not(target_family = "wasm"))]
    fn visit_schemas(_visitor: &mut impl FnMut([u8; 16], &'static str) -> bool) {}

    fn open_window<'message>(
        window: SourceWindow<'message>,
        max_bytes: usize,
    ) -> Result<Self::View<'message>, Error>;
    fn encoded_len<'input>(args: &Self::Args<'input>) -> Result<usize, Error>;
    fn encode_into<'input, 'output>(
        args: &Self::Args<'input>,
        output: &'output mut [u8],
    ) -> Result<&'output [u8], Error>;

    /// Encode directly into caller storage without a redundant recursive size pass.
    /// Top-level callers validate bounds and output capacity first.
    #[doc(hidden)]
    fn encode_direct<'input, 'output>(
        args: &Self::Args<'input>,
        output: &'output mut [u8],
    ) -> Result<&'output [u8], Error> {
        let length = Self::encoded_len(args)?;
        let slice = output.get_mut(..length).ok_or(Error::BufferTooSmall)?;
        let encoded = Self::encode_into(args, slice)?;
        if encoded.len() != length {
            return Err(Error::Bounds);
        }
        Ok(encoded)
    }
}

/// Sum finite payload maxima inside the existing u32 message-length domain.
/// Existing declarations whose maxima sum beyond that domain remain supported.
pub const fn max_encoded_len(fixed: usize, payloads: &[usize]) -> usize {
    let maximum = u32::MAX as usize;
    let mut length = if fixed > maximum { maximum } else { fixed };
    let mut index = 0;
    while index < payloads.len() {
        length = length.saturating_add(payloads[index]);
        if length > maximum {
            length = maximum;
        }
        index += 1;
    }
    length
}

/// Derive a fixed canonical width only when every payload has one.
pub const fn fixed_encoded_len(fixed: usize, payloads: &[Option<usize>]) -> Option<usize> {
    if fixed > u32::MAX as usize {
        return None;
    }
    let mut length = fixed;
    let mut index = 0;
    while index < payloads.len() {
        let Some(payload) = payloads[index] else {
            return None;
        };
        let Some(next) = length.checked_add(payload) else {
            return None;
        };
        if next > u32::MAX as usize {
            return None;
        }
        length = next;
        index += 1;
    }
    Some(length)
}
