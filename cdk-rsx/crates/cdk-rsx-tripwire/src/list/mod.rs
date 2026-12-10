//! Bounded packed child frames borrowing their original message source.
use crate::{Error, Message, SourceWindow};
use core::marker::PhantomData;

/// Declaration marker and direct encoder for at most `MAX` typed child frames.
/// A little-endian `u32` count precedes contiguous fixed-size child records.
/// Variable-size children add `count - 1` little-endian `u32` cumulative ends,
/// relative to the child payload start. The final end is the exact list span.
/// An empty list consists only of its zero count, with no directory or payload.
///
/// Admission checks the bounded directory, without opening child records or
/// fetching their payloads. Selecting an item opens its exact original-source
/// window; iteration never constructs an owned decoded array or index cache.
/// Source-known count and child-size contracts are checked at compile time.
/// The child contract marker is static; element views still borrow the original
/// message window's lifetime. Generated fields select `Item<'static>` as their
/// contract marker and return `Item<'msg>` from the source-backed view.
///
/// A custom message cannot declare a fixed size above its maximum:
///
/// ```compile_fail,E0080
/// use cdk_rsx_tripwire::{Error, List, Message, SourceWindow};
/// struct Invalid;
/// impl Message for Invalid {
///     type View<'msg> = SourceWindow<'msg>;
///     type Args<'input> = ();
///     const MAX_ENCODED_LEN: usize = 1;
///     const FIXED_ENCODED_LEN: Option<usize> = Some(2);
///     const SCHEMA: [u8; 16] = [0; 16];
///     fn open_window<'msg>(s: SourceWindow<'msg>, _: usize)
///         -> Result<Self::View<'msg>, Error> { Ok(s) }
///     fn encoded_len<'input>(_: &Self::Args<'input>) -> Result<usize, Error> { Ok(2) }
///     fn encode_into<'input, 'out>(_: &Self::Args<'input>, output: &'out mut [u8])
///         -> Result<&'out [u8], Error> { Ok(output) }
/// }
/// let _ = List::<Invalid, 1>::encoded_len(&[()]);
/// ```
pub struct List<M: Message, const MAX: usize>(PhantomData<fn(M)>);

const fn maximum<M: Message, const MAX: usize>() -> usize {
    assert!(MAX <= u32::MAX as usize, "Tripwire list count exceeds u32");
    if MAX == 0 {
        return 4;
    }
    let directory = match M::FIXED_ENCODED_LEN {
        Some(width) => {
            assert!(
                width <= M::MAX_ENCODED_LEN,
                "fixed child exceeds its maximum"
            );
            0
        }
        None => MAX.saturating_sub(1).saturating_mul(4),
    };
    let length = 4usize
        .saturating_add(directory)
        .saturating_add(M::MAX_ENCODED_LEN.saturating_mul(MAX));
    if length > u32::MAX as usize {
        u32::MAX as usize
    } else {
        length
    }
}
#[cfg(not(target_family = "wasm"))]
const fn schema<M: Message, const MAX: usize>() -> [u8; 16] {
    assert!(MAX <= u32::MAX as usize, "Tripwire list count exceeds u32");
    let mut bytes = [0; 36];
    let domain = b"tripwire-list-1\0";
    let mut at = 0;
    while at < 16 {
        bytes[at] = domain[at];
        at += 1;
    }
    let count = (MAX as u32).to_le_bytes();
    at = 0;
    while at < 4 {
        bytes[16 + at] = count[at];
        at += 1;
    }
    if MAX != 0 {
        let child = M::SCHEMA;
        at = 0;
        while at < 16 {
            bytes[20 + at] = child[at];
            at += 1;
        }
    }
    crate::metadata::schema(&bytes)
}

impl<M: Message, const MAX: usize> List<M, MAX> {
    pub fn encoded_len<'input>(items: &[M::Args<'input>]) -> Result<usize, Error> {
        const {
            let _ = maximum::<M, MAX>();
        }
        let count = items.len();
        if count > MAX || count > u32::MAX as usize {
            return Err(Error::Limit);
        }
        if count == 0 {
            return Ok(4);
        }
        let length = if let Some(width) = M::FIXED_ENCODED_LEN {
            for item in items {
                if M::encoded_len(item)? != width {
                    return Err(Error::Bounds);
                }
            }
            count
                .checked_mul(width)
                .and_then(|n| n.checked_add(4))
                .ok_or(Error::Limit)?
        } else {
            let mut length = count
                .checked_sub(1)
                .and_then(|n| n.checked_mul(4))
                .and_then(|n| n.checked_add(4))
                .ok_or(Error::Limit)?;
            for item in items {
                let size = M::encoded_len(item)?;
                if size > M::MAX_ENCODED_LEN {
                    return Err(Error::Limit);
                }
                length = length.checked_add(size).ok_or(Error::Limit)?;
            }
            length
        };
        if length > u32::MAX as usize {
            return Err(Error::Limit);
        }
        Ok(length)
    }

    /// Encode each child directly into the final caller-owned destination.
    pub fn encode_into<'input, 'out>(
        items: &[M::Args<'input>],
        output: &'out mut [u8],
    ) -> Result<&'out [u8], Error> {
        let length = Self::encoded_len(items)?;
        let output = output.get_mut(..length).ok_or(Error::BufferTooSmall)?;
        let encoded = Self::encode_direct_into(items, output)?;
        if encoded.len() != length {
            return Err(Error::Bounds);
        }
        Ok(encoded)
    }

    fn encode_direct_into<'input, 'out>(
        items: &[M::Args<'input>],
        output: &'out mut [u8],
    ) -> Result<&'out [u8], Error> {
        if items.len() > MAX || items.len() > u32::MAX as usize {
            return Err(Error::Limit);
        }
        if output.len() < 4 {
            return Err(Error::BufferTooSmall);
        }
        output[..4].copy_from_slice(&(items.len() as u32).to_le_bytes());
        if items.is_empty() {
            return Ok(&output[..4]);
        }
        let fixed = M::FIXED_ENCODED_LEN;
        let directory = if fixed.is_some() {
            0
        } else {
            (items.len() - 1).checked_mul(4).ok_or(Error::Limit)?
        };
        let payload = 4usize.checked_add(directory).ok_or(Error::Limit)?;
        if output.len() < payload {
            return Err(Error::BufferTooSmall);
        }
        let mut end = 0usize;
        for (index, item) in items.iter().enumerate() {
            let start = payload.checked_add(end).ok_or(Error::Limit)?;
            let destination = match fixed {
                Some(width) => {
                    let stop = start.checked_add(width).ok_or(Error::Limit)?;
                    output.get_mut(start..stop).ok_or(Error::BufferTooSmall)?
                }
                None => output.get_mut(start..).ok_or(Error::BufferTooSmall)?,
            };
            let pointer = destination.as_ptr();
            let available = destination.len();
            let encoded = M::encode_direct(item, destination)?;
            let size = encoded.len();
            if encoded.as_ptr() != pointer || size > available {
                return Err(Error::Bounds);
            }
            if let Some(width) = fixed {
                if size != width {
                    return Err(Error::Bounds);
                }
            }
            if size > M::MAX_ENCODED_LEN {
                return Err(Error::Limit);
            }
            let next = end.checked_add(size).ok_or(Error::Limit)?;
            if fixed.is_none() && index + 1 < items.len() {
                let offset = 4 + index * 4;
                output[offset..offset + 4].copy_from_slice(&(next as u32).to_le_bytes());
            }
            end = next;
        }
        let total = payload.checked_add(end).ok_or(Error::Limit)?;
        if total > u32::MAX as usize {
            return Err(Error::Limit);
        }
        Ok(&output[..total])
    }
}

impl<M: Message + 'static, const MAX: usize> Message for List<M, MAX> {
    type View<'msg> = ListView<'msg, M, MAX>;
    type Args<'input> = &'input [M::Args<'input>];
    const MAX_ENCODED_LEN: usize = maximum::<M, MAX>();
    const FIXED_ENCODED_LEN: Option<usize> = if MAX == 0 {
        Some(4)
    } else {
        match M::FIXED_ENCODED_LEN {
            Some(0) => Some(4),
            _ => None,
        }
    };
    #[cfg(not(target_family = "wasm"))]
    const SCHEMA: [u8; 16] = schema::<M, MAX>();
    #[cfg(not(target_family = "wasm"))]
    fn visit_schemas(visitor: &mut impl FnMut([u8; 16], &'static str) -> bool) {
        if MAX != 0 {
            M::visit_schemas(visitor);
        }
    }
    fn open_window<'msg>(
        window: SourceWindow<'msg>,
        max_bytes: usize,
    ) -> Result<Self::View<'msg>, Error> {
        ListView::open(window, max_bytes)
    }
    fn encoded_len<'input>(items: &Self::Args<'input>) -> Result<usize, Error> {
        Self::encoded_len(*items)
    }
    fn encode_into<'input, 'out>(
        items: &Self::Args<'input>,
        output: &'out mut [u8],
    ) -> Result<&'out [u8], Error> {
        Self::encode_into(*items, output)
    }
    fn encode_direct<'input, 'out>(
        items: &Self::Args<'input>,
        output: &'out mut [u8],
    ) -> Result<&'out [u8], Error> {
        Self::encode_direct_into(*items, output)
    }
}

/// Validated container geometry; no element index or decoded array is allocated.
/// A selected child opens its own record structure lazily on the original Source.
pub struct ListView<'msg, M: Message, const MAX: usize> {
    window: SourceWindow<'msg>,
    count: usize,
    payload: usize,
    fixed: Option<usize>,
    marker: PhantomData<fn(M)>,
}
impl<M: Message, const MAX: usize> Copy for ListView<'_, M, MAX> {}
impl<M: Message, const MAX: usize> Clone for ListView<'_, M, MAX> {
    fn clone(&self) -> Self {
        *self
    }
}

fn word(window: SourceWindow<'_>, at: usize) -> Result<usize, Error> {
    let mut bytes = [0; 4];
    window.copy_range(at, &mut bytes)?;
    Ok(u32::from_le_bytes(bytes) as usize)
}
impl<'msg, M: Message, const MAX: usize> ListView<'msg, M, MAX> {
    pub fn open(window: SourceWindow<'msg>, max_bytes: usize) -> Result<Self, Error> {
        const {
            let _ = maximum::<M, MAX>();
        }
        if window.len() > max_bytes || window.len() > maximum::<M, MAX>() {
            return Err(Error::Limit);
        }
        if window.len() < 4 {
            return Err(Error::Truncated);
        }
        let count = word(window, 0)?;
        if count > MAX {
            return Err(Error::Limit);
        }
        if count == 0 {
            if window.len() != 4 {
                return Err(Error::Bounds);
            }
            return Ok(Self {
                window,
                count,
                payload: 4,
                fixed: None,
                marker: PhantomData,
            });
        }
        let fixed = M::FIXED_ENCODED_LEN;
        let payload = if let Some(width) = fixed {
            let length = count
                .checked_mul(width)
                .and_then(|n| n.checked_add(4))
                .ok_or(Error::Limit)?;
            if window.len() != length {
                return Err(Error::Bounds);
            }
            4
        } else {
            let payload = count
                .checked_sub(1)
                .and_then(|n| n.checked_mul(4))
                .and_then(|n| n.checked_add(4))
                .ok_or(Error::Limit)?;
            if payload > window.len() {
                return Err(Error::Truncated);
            }
            let size = window.len() - payload;
            let mut previous = 0usize;
            // At most 32 ends per bounded IC copy; retain no automatic cache.
            let mut scratch = [0; 128];
            let mut offset = 4;
            while offset < payload {
                let length = (payload - offset).min(scratch.len());
                window.copy_range(offset, &mut scratch[..length])?;
                for bytes in scratch[..length].chunks_exact(4) {
                    let end = u32::from_le_bytes(bytes.try_into().expect("u32 boundary")) as usize;
                    if end < previous || end > size {
                        return Err(Error::Bounds);
                    }
                    if end - previous > M::MAX_ENCODED_LEN {
                        return Err(Error::Limit);
                    }
                    previous = end;
                }
                offset += length;
            }
            if size - previous > M::MAX_ENCODED_LEN {
                return Err(Error::Limit);
            }
            payload
        };
        Ok(Self {
            window,
            count,
            payload,
            fixed,
            marker: PhantomData,
        })
    }
    pub fn len(&self) -> usize {
        self.count
    }
    pub fn is_empty(&self) -> bool {
        self.count == 0
    }
    pub fn get(&self, index: usize) -> Result<Option<M::View<'msg>>, Error> {
        if index >= self.count {
            return Ok(None);
        }
        let size = self.window.len() - self.payload;
        let (start, end) = if let Some(width) = self.fixed {
            let start = index.checked_mul(width).ok_or(Error::Bounds)?;
            (start, start.checked_add(width).ok_or(Error::Bounds)?)
        } else {
            let start = if index == 0 {
                0
            } else {
                word(self.window, 4 + (index - 1) * 4)?
            };
            let end = if index + 1 == self.count {
                size
            } else {
                word(self.window, 4 + index * 4)?
            };
            (start, end)
        };
        if start > end || end > size || end - start > M::MAX_ENCODED_LEN {
            return Err(Error::Bounds);
        }
        let start = self.payload.checked_add(start).ok_or(Error::Bounds)?;
        let end = self.payload.checked_add(end).ok_or(Error::Bounds)?;
        let child = self.window.slice(start..end)?;
        M::open_window(child, M::MAX_ENCODED_LEN).map(Some)
    }
    pub fn iter(&self) -> ListIter<'msg, M, MAX> {
        ListIter {
            view: *self,
            next: 0,
        }
    }
}

pub struct ListIter<'msg, M: Message, const MAX: usize> {
    view: ListView<'msg, M, MAX>,
    next: usize,
}
impl<'msg, M: Message, const MAX: usize> Iterator for ListIter<'msg, M, MAX> {
    type Item = Result<M::View<'msg>, Error>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.next >= self.view.len() {
            return None;
        }
        let index = self.next;
        self.next += 1;
        Some(
            self.view
                .get(index)
                .and_then(|value| value.ok_or(Error::Bounds)),
        )
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.view.len() - self.next;
        (remaining, Some(remaining))
    }
}
impl<M: Message, const MAX: usize> ExactSizeIterator for ListIter<'_, M, MAX> {}
impl<M: Message, const MAX: usize> core::iter::FusedIterator for ListIter<'_, M, MAX> {}
