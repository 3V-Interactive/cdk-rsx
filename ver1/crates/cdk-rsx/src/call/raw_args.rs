use std::mem::MaybeUninit;

/// Raw argument slices whose concatenation has passed an explicit byte cap.
///
/// Construction completes before the IC call builder opens. An optional owned
/// prefix and immutable slice descriptors are retained; no serializer runs
/// while the call is submitted. Borrowed owners outlive the call's lifetime.
/// Never use a Store scope, guard or loan as an owner across `await`.
#[derive(Clone, Debug)]
pub struct RawArgParts<'a> {
    prefix: Vec<u8>,
    slices: Vec<&'a [u8]>,
    len: usize,
}

/// The concatenated raw arguments exceed their caller-selected byte cap.
#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
#[error("raw argument parts exceed {limit} bytes")]
pub struct RawArgPartsTooLarge {
    pub limit: usize,
}

impl<'a> RawArgParts<'a> {
    /// Validate owned slice descriptors, removing empty pieces without copying
    /// their bytes. A zero cap admits an empty argument. Arithmetic overflow
    /// rejects before any IC call builder can be opened.
    pub fn new(slices: Vec<&'a [u8]>, max_bytes: usize) -> Result<Self, RawArgPartsTooLarge> {
        Self::with_prefix(Vec::new(), slices, max_bytes)
    }

    /// Own a contiguous prefix followed by borrowed slices. The prefix moves
    /// into the call and is released with its descriptors after first-poll
    /// submission, including a failed perform. No self-reference is needed.
    pub fn with_prefix(
        prefix: Vec<u8>,
        mut slices: Vec<&'a [u8]>,
        max_bytes: usize,
    ) -> Result<Self, RawArgPartsTooLarge> {
        let len = checked_total(
            prefix.len(),
            slices.iter().map(|slice| slice.len()),
            max_bytes,
        )?;
        slices.retain(|slice| !slice.is_empty());
        Ok(Self {
            prefix,
            slices,
            len,
        })
    }

    /// Exact concatenated byte length used for call cost accounting.
    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Nonempty slices in their original argument order.
    pub fn parts(&self) -> impl Iterator<Item = &[u8]> {
        (!self.prefix.is_empty())
            .then_some(self.prefix.as_slice())
            .into_iter()
            .chain(self.slices.iter().copied())
    }

    // Keep the scratch frame exclusive to multipart submission, including when
    // LTO inlines the ordinary Call/RawArgs path into its first poll.
    #[inline(never)]
    fn append_to(&self, mut append: impl FnMut(&[u8])) {
        // A contiguous argument needs no scratch or additional append.
        if self.slices.len() + usize::from(!self.prefix.is_empty()) <= 1 {
            if let Some(slice) = self.parts().next() {
                append(slice);
            }
            return;
        }
        // IC copies each append synchronously. Scratch belongs only to this
        // submission frame, and never enters the future or callback state.
        // Coalescing avoids one call_data_append base charge per tiny field.
        const SMALL: usize = 256;
        const CAPACITY: usize = 4096;
        let mut scratch = [MaybeUninit::<u8>::uninit(); CAPACITY];
        let mut used = 0;
        for slice in self.parts() {
            if slice.len() > SMALL {
                flush(&scratch, &mut used, &mut append);
                append(slice);
            } else {
                if slice.len() > CAPACITY - used {
                    flush(&scratch, &mut used, &mut append);
                }
                let end = used + slice.len();
                scratch[used..end].write_copy_of_slice(slice);
                used = end;
            }
        }
        flush(&scratch, &mut used, &mut append);
    }
}

fn checked_total(
    prefix: usize,
    mut lengths: impl Iterator<Item = usize>,
    limit: usize,
) -> Result<usize, RawArgPartsTooLarge> {
    if prefix > limit {
        return Err(RawArgPartsTooLarge { limit });
    }
    lengths.try_fold(prefix, |len, length| {
        len.checked_add(length)
            .filter(|len| *len <= limit)
            .ok_or(RawArgPartsTooLarge { limit })
    })
}

fn flush(scratch: &[MaybeUninit<u8>], used: &mut usize, append: &mut impl FnMut(&[u8])) {
    if *used != 0 {
        // SAFETY: used advances only after writing the complete preceding
        // slice. No uninitialized tail is exposed, and append cannot retain
        // this synchronous loan. The next write starts only after it returns.
        append(unsafe { scratch[..*used].assume_init_ref() });
        *used = 0;
    }
}

#[derive(Clone, Debug)]
pub(super) enum RawArgs<'a> {
    Borrowed(&'a [u8]),
    Owned(Vec<u8>),
    Parts(Box<RawArgParts<'a>>),
}

impl RawArgs<'_> {
    pub fn len(&self) -> usize {
        match self {
            Self::Borrowed(bytes) => bytes.len(),
            Self::Owned(bytes) => bytes.len(),
            Self::Parts(parts) => parts.len(),
        }
    }

    pub fn append_to(&self, mut append: impl FnMut(&[u8])) {
        match self {
            Self::Borrowed(bytes) if !bytes.is_empty() => append(bytes),
            Self::Owned(bytes) if !bytes.is_empty() => append(bytes),
            Self::Borrowed(_) | Self::Owned(_) => (),
            Self::Parts(parts) => parts.append_to(append),
        }
    }

    pub fn submit_with(&self, append: impl FnMut(&[u8]), perform: impl FnOnce() -> u32) -> u32 {
        self.append_to(append);
        perform()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn appended(parts: &RawArgParts<'_>) -> Vec<Vec<u8>> {
        let mut calls = Vec::new();
        parts.append_to(|slice| calls.push(slice.to_vec()));
        calls
    }

    #[test]
    fn empty_parts_and_exact_byte_caps_are_checked_before_submission() {
        let empty = RawArgParts::new(vec![&[], &[]], 0).unwrap();
        assert!(empty.is_empty());
        assert!(empty.parts().next().is_none());
        assert!(appended(&empty).is_empty());
        let bytes = vec![7; 2_000_000];
        let parts = RawArgParts::new(vec![&bytes[..1], &[], &bytes[1..]], bytes.len()).unwrap();
        assert_eq!(parts.len(), bytes.len());
        assert_eq!(appended(&parts).concat(), bytes);
        assert_eq!(parts.parts().count(), 2);
        assert_eq!(
            RawArgParts::new(vec![&bytes], bytes.len() - 1)
                .unwrap_err()
                .limit,
            bytes.len() - 1
        );
        assert!(RawArgParts::new(vec![&[1]], 0).is_err());
        assert!(RawArgParts::with_prefix(vec![1], vec![], 0).is_err());
        assert!(RawArgParts::with_prefix(vec![1], vec![&[2]], 1).is_err());
        assert!(checked_total(0, [usize::MAX, 1].into_iter(), usize::MAX).is_err());
        assert!(checked_total(1, [usize::MAX].into_iter(), usize::MAX).is_err());
        assert_eq!(
            checked_total(0, [usize::MAX].into_iter(), usize::MAX).unwrap(),
            usize::MAX
        );
    }

    #[test]
    fn coalescing_preserves_order_at_small_and_scratch_boundaries() {
        for length in [0, 1, 255, 256, 257, 4095, 4096, 4097] {
            let bytes: Vec<_> = (0..length).map(|index| index as u8).collect();
            let tiny = [17; 256];
            let mut slices = vec![&tiny[..]; 17];
            slices.extend([bytes.as_slice(), &[][..], tiny.as_slice()]);
            let expected = slices.concat();
            let parts = RawArgParts::new(slices, usize::MAX).unwrap();
            let calls = appended(&parts);
            assert_eq!(calls.concat(), expected);
            assert!(calls.iter().all(|slice| !slice.is_empty()));
            assert_eq!(calls.len(), if length > 256 { 4 } else { 2 });
        }
    }

    #[test]
    fn large_slices_and_single_small_arguments_are_appended_directly() {
        let bytes = [9; 4097];
        for length in [1, 256, 257, 4096, 4097] {
            let parts = RawArgParts::new(vec![&[], &bytes[..length], &[]], length).unwrap();
            parts.append_to(|slice| {
                assert_eq!(slice.as_ptr(), bytes.as_ptr());
                assert_eq!(slice.len(), length);
            });
        }
        let parts = RawArgParts::new(vec![&bytes[..257], &bytes[257..]], bytes.len()).unwrap();
        let mut index = 0;
        parts.append_to(|slice| {
            assert_eq!(slice.as_ptr(), bytes[index..].as_ptr());
            index += slice.len();
        });
        assert_eq!(index, bytes.len());
    }

    #[test]
    fn owned_prefix_moves_without_copy_and_coalesces_with_borrowed_tail() {
        let prefix = vec![3; 255];
        let original_pointer = prefix.as_ptr();
        let tail = [7; 257];
        let parts = RawArgParts::with_prefix(prefix, vec![&tail[..1], &tail[1..]], 512).unwrap();
        assert_eq!(parts.parts().next().unwrap().as_ptr(), original_pointer);
        assert_eq!(parts.len(), 512);
        assert_eq!(
            appended(&parts),
            [vec![3; 255].into_iter().chain(tail).collect::<Vec<_>>()]
        );
        let only_prefix = RawArgParts::with_prefix(vec![1, 2], vec![], 2).unwrap();
        assert_eq!(appended(&only_prefix), [vec![1, 2]]);
    }

    #[test]
    fn submission_reuses_the_exact_immutable_bytes_after_perform_failure() {
        let saved = vec![31; 8193];
        let expected: Vec<_> = [42; 7].into_iter().chain(saved.iter().copied()).collect();
        let parts = RawArgParts::with_prefix(
            vec![42; 7],
            vec![&saved[..3], &saved[3..4099], &saved[4099..]],
            expected.len(),
        )
        .unwrap();
        // The same submission function used by Call propagates failed perform
        // codes after appending the full request, without changing retry bytes.
        for perform_code in [1, 2, u32::MAX, 0] {
            let request = std::cell::RefCell::new(Vec::new());
            let result = RawArgs::Parts(Box::new(parts.clone())).submit_with(
                |slice| request.borrow_mut().extend_from_slice(slice),
                || {
                    assert_eq!(*request.borrow(), expected);
                    perform_code
                },
            );
            assert_eq!(result, perform_code);
            assert_eq!(parts.len(), expected.len());
        }
    }
}
