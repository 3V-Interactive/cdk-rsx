#![feature(allocator_ext)]

use cdk_rsx_tripwire::{Error, Source, message};
use std::{alloc::Global, cell::RefCell, mem::MaybeUninit, ops::Range};

#[message]
struct Inner {
    id: u64,
    data: Bytes<64>,
}

#[message]
struct Outer {
    unused: Bytes<32>,
    frame: Nested<Inner, 512>,
}

struct Observed<'a> {
    bytes: &'a [u8],
    reads: RefCell<Vec<Range<usize>>>,
}

impl Source for Observed<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }

    fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(output.len()).ok_or(Error::Bounds)?;
        let input = self.bytes.get(offset..end).ok_or(Error::Bounds)?;
        self.reads.borrow_mut().push(offset..end);
        output.copy_from_slice(input);
        Ok(())
    }

    fn copy_range_uninit<'out>(
        &self,
        offset: usize,
        output: &'out mut [MaybeUninit<u8>],
    ) -> Result<&'out mut [u8], Error> {
        let end = offset.checked_add(output.len()).ok_or(Error::Bounds)?;
        let input = self.bytes.get(offset..end).ok_or(Error::Bounds)?;
        self.reads.borrow_mut().push(offset..end);
        Ok(output.write_copy_of_slice(input))
    }
}

fn encoded() -> Vec<u8> {
    OuterArgs {
        unused: b"not fetched",
        frame: InnerArgs {
            id: 9,
            data: b"payload",
        },
    }
    .encode()
    .unwrap()
}

#[test]
fn nested_request_reads_only_its_fixed_area_and_selected_payload() {
    let bytes = encoded();
    let source = Observed {
        bytes: &bytes,
        reads: RefCell::new(Vec::new()),
    };
    let frame_start = Outer::FIXED_LEN + b"not fetched".len();
    let result = Outer::with_source(&source, bytes.len(), |outer| {
        let inner = outer.frame().unwrap();
        assert_eq!(inner.id(), 9);
        inner.data().unwrap().read_in(Global).unwrap()
    })
    .unwrap();
    assert_eq!(result, b"payload");
    assert_eq!(
        source.reads.borrow().as_slice(),
        &[
            0..Outer::FIXED_LEN,
            frame_start..frame_start + Inner::FIXED_LEN,
            frame_start + Inner::FIXED_LEN..bytes.len(),
        ]
    );
    drop(source);
    drop(bytes);
    assert_eq!(
        result, b"payload",
        "owned bytes outlive both scoped requests"
    );
}

#[test]
fn child_source_bounds_and_empty_reads_do_not_touch_its_parent() {
    // This fixture deliberately exercises an opaque BytesView as a raw Source.
    #[message]
    struct RawEnvelope {
        unused: Bytes<32>,
        frame: Bytes<512>,
    }
    let bytes = RawEnvelopeArgs {
        unused: b"not fetched",
        frame: b"opaque source frame",
    }
    .encode()
    .unwrap();
    let source = Observed {
        bytes: &bytes,
        reads: RefCell::new(Vec::new()),
    };
    RawEnvelope::with_source(&source, bytes.len(), |outer| {
        let frame = outer.frame().unwrap();
        let child = frame.slice(2..5).unwrap();
        source.reads.borrow_mut().clear();
        let mut initialized = [0; 4];
        let mut spare = [MaybeUninit::uninit(); 4];
        for offset in [0, 3, usize::MAX] {
            assert_eq!(
                Source::copy_range(&child, offset, &mut initialized),
                Err(Error::Bounds)
            );
            assert_eq!(
                Source::copy_range_uninit(&child, offset, &mut spare).unwrap_err(),
                Error::Bounds
            );
        }
        Source::copy_range(&child, 3, &mut []).unwrap();
        assert!(
            Source::copy_range_uninit(&child, 3, &mut [])
                .unwrap()
                .is_empty()
        );
        assert!(source.reads.borrow().is_empty());
        Source::copy_range(&child, 0, &mut initialized[..3]).unwrap();
        let start = RawEnvelope::FIXED_LEN + b"not fetched".len() + 2;
        assert_eq!(&initialized[..3], &bytes[start..start + 3]);
        assert_eq!(source.reads.borrow().as_slice(), &[start..start + 3]);
    })
    .unwrap();
}
