//! Adversarial selected-field admission and exact source-copy boundaries.
#![feature(allocator_ext)]

use cdk_rsx_tripwire::{Builder, Error, PREFIX_LEN, Request, Source, allocate, with_source};
use std::{
    alloc::Global,
    cell::{Cell, RefCell},
    ops::Range,
};

const HEADER: usize = 56;
const SCHEMA: [u8; 16] = [0x93; 16];
const ID: u64 = 0x0123_4567_89ab_cdef;
const BODY: usize = 32;
const TITLE: usize = 40;
const UNUSED: usize = 48;

struct CountingSource<'a> {
    bytes: &'a [u8],
    length: usize,
    reads: RefCell<Vec<Range<usize>>>,
    fail_at: Cell<Option<usize>>,
}

impl<'a> CountingSource<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
            length: bytes.len(),
            reads: RefCell::new(Vec::new()),
            fail_at: Cell::new(None),
        }
    }

    fn fail_next_copy(&self) {
        self.fail_at.set(Some(self.reads.borrow().len()));
    }

    fn assert_header_only(&self) {
        assert_eq!(
            self.reads.borrow().as_slice(),
            &[0..PREFIX_LEN, PREFIX_LEN..HEADER]
        );
    }
}

impl Source for CountingSource<'_> {
    fn len(&self) -> usize {
        self.length
    }

    fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
        let end = offset.checked_add(output.len()).ok_or(Error::Bounds)?;
        let attempt = self.reads.borrow().len();
        self.reads.borrow_mut().push(offset..end);
        if self.fail_at.get() == Some(attempt) {
            // A Source may modify caller storage before refusing. A successful
            // request/field must never be manufactured from this partial copy.
            if let Some(first) = output.first_mut() {
                *first = 0xff;
            }
            return Err(Error::Source);
        }
        let bytes = self.bytes.get(offset..end).ok_or(Error::Bounds)?;
        output.copy_from_slice(bytes);
        Ok(())
    }
}

fn frame(body: &[u8], title: &str, unused: &[u8]) -> Vec<u8> {
    let mut output = vec![0xa5; HEADER + body.len() + title.len() + unused.len()];
    let written = {
        let mut builder = Builder::<HEADER>::new(&mut output, SCHEMA).unwrap();
        builder.scalar(24, ID).unwrap();
        builder.bytes::<64>(BODY, body).unwrap();
        builder.text::<32>(TITLE, title).unwrap();
        builder.bytes::<64>(UNUSED, unused).unwrap();
        builder.finish().len()
    };
    assert_eq!(written, output.len());
    output
}

fn descriptor(bytes: &mut [u8], field: usize, start: u32, length: u32) {
    bytes[field..field + 4].copy_from_slice(&start.to_le_bytes());
    bytes[field + 4..field + 8].copy_from_slice(&length.to_le_bytes());
}

#[test]
fn every_truncated_fixed_header_refuses_without_a_source_copy() {
    let bytes = frame(b"", "", b"");
    assert_eq!(bytes.len(), HEADER);
    for length in 0..HEADER {
        let source = CountingSource::new(&bytes[..length]);
        let result = Request::<HEADER>::open(&source, SCHEMA, usize::MAX);
        assert_eq!(result.err(), Some(Error::Truncated), "length {length}");
        assert!(source.reads.borrow().is_empty());
    }
    let source = CountingSource::new(&bytes);
    let request = Request::<HEADER>::open(&source, SCHEMA, HEADER).unwrap();
    assert_eq!(request.message_len(), HEADER);
    assert_eq!(request.fixed::<u64, 24>(), ID);
    source.assert_header_only();
}

#[test]
fn total_byte_admission_precedes_header_reads_and_callback_entry() {
    let bytes = frame(b"abc", "title", b"unread");
    let source = CountingSource::new(&bytes);
    let entered = Cell::new(false);
    assert_eq!(
        with_source(&source, bytes.len() - 1, |_| {
            entered.set(true);
            Ok(())
        }),
        Err(Error::Limit)
    );
    assert!(!entered.get());
    assert_eq!(
        Request::<HEADER>::open(&source, SCHEMA, bytes.len() - 1).err(),
        Some(Error::Limit)
    );
    assert!(source.reads.borrow().is_empty());
    if let Ok(length) = usize::try_from(u64::from(u32::MAX) + 1) {
        let source = CountingSource {
            length,
            ..CountingSource::new(&bytes)
        };
        assert_eq!(
            Request::<HEADER>::open(&source, SCHEMA, usize::MAX).err(),
            Some(Error::Limit)
        );
        assert_eq!(
            with_source(&source, usize::MAX, |_| Ok(())),
            Err(Error::Limit)
        );
        assert!(source.reads.borrow().is_empty());
        // This refusal tests integer admission, without requesting 4 GiB.
        assert_eq!(allocate(length), Err(Error::Limit));
    }
}

#[test]
fn wrong_magic_header_length_and_schema_stop_at_the_prefix() {
    let original = frame(b"payload", "text", b"unread");
    let mut cases = Vec::new();
    for index in 0..4 {
        let mut bytes = original.clone();
        bytes[index] ^= 0x80;
        cases.push((bytes, Error::Magic));
    }
    for length in [0, 23, HEADER as u32 - 1, HEADER as u32 + 1, 2049, u32::MAX] {
        let mut bytes = original.clone();
        bytes[4..8].copy_from_slice(&length.to_le_bytes());
        cases.push((bytes, Error::Header));
    }
    for index in 8..PREFIX_LEN {
        let mut bytes = original.clone();
        bytes[index] ^= 1;
        cases.push((bytes, Error::Schema));
    }
    for (bytes, expected) in cases {
        let source = CountingSource::new(&bytes);
        assert_eq!(
            Request::<HEADER>::open(&source, SCHEMA, bytes.len()).err(),
            Some(expected)
        );
        assert_eq!(source.reads.borrow().as_slice(), &[0..PREFIX_LEN]);
    }
}

#[test]
fn source_errors_in_either_header_copy_never_admit_a_request() {
    let bytes = frame(b"abc", "title", b"unused");
    for failed_attempt in 0..2 {
        let source = CountingSource::new(&bytes);
        source.fail_at.set(Some(failed_attempt));
        assert_eq!(
            Request::<HEADER>::open(&source, SCHEMA, bytes.len()).err(),
            Some(Error::Source)
        );
        let expected = [0..PREFIX_LEN, PREFIX_LEN..HEADER];
        assert_eq!(
            source.reads.borrow().as_slice(),
            &expected[..=failed_attempt]
        );
    }
}

#[test]
fn selected_descriptor_boundaries_are_checked_without_fetching_payload() {
    const MAX: usize = 16;
    let original = frame(b"abcd", "ok", b"z");
    let length = original.len() as u32;
    let starts = [
        0,
        1,
        HEADER as u32 - 1,
        HEADER as u32,
        HEADER as u32 + 1,
        length - 1,
        length,
        length + 1,
        u32::MAX - 1,
        u32::MAX,
    ];
    for start in starts {
        for count in (0..=MAX as u32 + 1).chain([u32::MAX]) {
            let mut bytes = original.clone();
            descriptor(&mut bytes, BODY, start, count);
            let source = CountingSource::new(&bytes);
            let request = Request::<HEADER>::open(&source, SCHEMA, bytes.len()).unwrap();
            assert_eq!(request.fixed::<u64, 24>(), ID);
            let selected = request.bytes::<MAX>(BODY);
            // Independent wide arithmetic: u32 overflow, header overlap and
            // actual-message overflow all lie outside this admitted interval.
            let end = u64::from(start) + u64::from(count);
            let expected = if count as usize > MAX {
                Some(Error::Limit)
            } else if start < HEADER as u32 || end > bytes.len() as u64 {
                Some(Error::Bounds)
            } else {
                None
            };
            assert_eq!(
                selected.as_ref().err().copied(),
                expected,
                "{start}/{count}"
            );
            if let Ok(field) = selected {
                assert_eq!(field.len(), count as usize);
            }
            source.assert_header_only();
        }
    }
}

#[test]
fn empty_fields_and_exact_end_ranges_do_not_copy_or_modify_storage() {
    for physical_end in [false, true] {
        let mut bytes = frame(b"body", "text", b"unread");
        let start = if physical_end { bytes.len() } else { HEADER };
        descriptor(&mut bytes, BODY, start as u32, 0);
        descriptor(&mut bytes, TITLE, start as u32, 0);
        let source = CountingSource::new(&bytes);
        let request = Request::<HEADER>::open(&source, SCHEMA, bytes.len()).unwrap();
        let field = request.bytes::<0>(BODY).unwrap();
        let mut storage = [0xa5; 4];
        assert!(field.is_empty());
        assert_eq!(field.read_into(&mut storage), Ok(&b""[..]));
        assert_eq!(field.read_range_into(0..0, &mut storage), Ok(&b""[..]));
        assert_eq!(field.read_chunk_into(0, &mut storage), Ok(&b""[..]));
        assert_eq!(field.read_chunk_into(1, &mut storage), Err(Error::Bounds));
        assert_eq!(
            field.read_range_into(1..1, &mut storage),
            Err(Error::Bounds)
        );
        assert_eq!(
            request.text::<0>(TITLE).unwrap().read_into(&mut storage),
            Ok("")
        );
        assert_eq!(storage, [0xa5; 4]);
        source.assert_header_only();
    }
}

#[test]
fn every_short_range_and_scratch_capacity_has_exact_copy_behavior() {
    let body = b"abcdef";
    let bytes = frame(body, "x", b"z");
    let source = CountingSource::new(&bytes);
    let request = Request::<HEADER>::open(&source, SCHEMA, bytes.len()).unwrap();
    let field = request.bytes::<64>(BODY).unwrap();
    for start in 0..=body.len() + 1 {
        for end in 0..=body.len() + 1 {
            for capacity in 0..=body.len() + 1 {
                source.reads.borrow_mut().clear();
                let mut storage = [0xa5; 8];
                let result = field.read_range_into(start..end, &mut storage[..capacity]);
                if start > end || end > body.len() {
                    assert_eq!(result, Err(Error::Bounds));
                    assert!(source.reads.borrow().is_empty());
                    assert_eq!(storage, [0xa5; 8]);
                } else if capacity < end - start {
                    assert_eq!(result, Err(Error::BufferTooSmall));
                    assert!(source.reads.borrow().is_empty());
                    assert_eq!(storage, [0xa5; 8]);
                } else {
                    assert_eq!(result, Ok(&body[start..end]));
                    assert_eq!(&storage[end - start..], &[0xa5; 8][end - start..]);
                    if start == end {
                        assert!(source.reads.borrow().is_empty());
                    } else {
                        assert_eq!(
                            source.reads.borrow().as_slice(),
                            &[HEADER + start..HEADER + end]
                        );
                    }
                }
            }
        }
    }
    for range in [
        Range {
            start: usize::MAX,
            end: 0,
        },
        0..usize::MAX,
        usize::MAX..usize::MAX,
    ] {
        source.reads.borrow_mut().clear();
        assert_eq!(field.read_range_into(range, &mut []), Err(Error::Bounds));
        assert!(source.reads.borrow().is_empty());
    }
    assert_eq!(
        field.read_chunk_into(usize::MAX, &mut []),
        Err(Error::Bounds)
    );
}

#[test]
fn one_mib_chunk_loop_reuses_storage_and_fetches_each_byte_exactly_once() {
    const LENGTH: usize = 1024 * 1024;
    let mut bytes = vec![0; HEADER + LENGTH];
    {
        let mut builder = Builder::<HEADER>::new(&mut bytes, SCHEMA).unwrap();
        builder.scalar(24, ID).unwrap();
        builder.bytes::<LENGTH>(BODY, b"").unwrap();
        builder.text::<0>(TITLE, "").unwrap();
        builder.bytes::<0>(UNUSED, b"").unwrap();
    }
    descriptor(&mut bytes, BODY, HEADER as u32, LENGTH as u32);
    for (index, byte) in bytes[HEADER..].iter_mut().enumerate() {
        *byte = (index.wrapping_mul(17).wrapping_add(3) % 251) as u8;
    }
    let source = CountingSource::new(&bytes);
    let request = Request::<HEADER>::open(&source, SCHEMA, bytes.len()).unwrap();
    let field = request.bytes::<LENGTH>(BODY).unwrap();
    source.assert_header_only();
    let mut scratch = [0; 257];
    let pointer = scratch.as_ptr();
    let mut offset = 0;
    while offset < LENGTH {
        let chunk = field.read_chunk_into(offset, &mut scratch).unwrap();
        assert_eq!(chunk.as_ptr(), pointer);
        assert_eq!(chunk.len(), (LENGTH - offset).min(257));
        for (index, &byte) in chunk.iter().enumerate() {
            let position = offset + index;
            assert_eq!(
                byte,
                (position.wrapping_mul(17).wrapping_add(3) % 251) as u8
            );
        }
        offset += chunk.len();
    }
    let mut cursor = HEADER;
    let reads = source.reads.borrow();
    for range in &reads[2..] {
        assert_eq!(range.start, cursor);
        assert!(range.len() <= scratch.len());
        cursor = range.end;
    }
    assert_eq!(cursor, bytes.len());
    let copies = reads.len();
    drop(reads);
    let unchanged = scratch;
    assert_eq!(field.read_chunk_into(LENGTH, &mut scratch), Ok(&b""[..]));
    assert_eq!(source.reads.borrow().len(), copies);
    assert_eq!(scratch, unchanged);
}

#[test]
fn failed_payload_copies_never_return_successful_bytes_or_text() {
    let bytes = frame(b"abcdefgh", "valid", b"unread");
    let source = CountingSource::new(&bytes);
    let request = Request::<HEADER>::open(&source, SCHEMA, bytes.len()).unwrap();
    let body = request.bytes::<64>(BODY).unwrap();
    let title = request.text::<32>(TITLE).unwrap();
    source.assert_header_only();
    for shape in 0..5 {
        let mut storage = [0xa5; 16];
        source.fail_next_copy();
        let result = match shape {
            0 => body.read_into(&mut storage).map(|_| ()),
            1 => body.read_range_into(2..5, &mut storage).map(|_| ()),
            2 => body.read_chunk_into(3, &mut storage).map(|_| ()),
            3 => title.read_into(&mut storage).map(|_| ()),
            _ => title.read_range_into(1..3, &mut storage).map(|_| ()),
        };
        assert_eq!(result, Err(Error::Source));
        assert_eq!(storage[0], 0xff);
        assert_eq!(&storage[1..], &[0xa5; 15]);
    }
    assert_eq!(source.reads.borrow().len(), 7);
}

#[test]
fn unused_malformed_fields_do_not_prevent_selected_scalar_and_byte_reads() {
    let mut bytes = frame(b"good", "ok", b"UNREAD PAYLOAD");
    bytes[HEADER + 4..HEADER + 6].fill(0xff);
    descriptor(&mut bytes, UNUSED, u32::MAX, u32::MAX);
    let source = CountingSource::new(&bytes);
    let request = Request::<HEADER>::open(&source, SCHEMA, bytes.len()).unwrap();
    assert_eq!(request.fixed::<u64, 24>(), ID);
    assert_eq!(request.text::<32>(TITLE).unwrap().len(), 2);
    let mut scratch = [0; 4];
    assert_eq!(
        request.bytes::<4>(BODY).unwrap().read_into(&mut scratch),
        Ok(&b"good"[..])
    );
    assert_eq!(
        source.reads.borrow().as_slice(),
        &[0..PREFIX_LEN, PREFIX_LEN..HEADER, HEADER..HEADER + 4]
    );
}

#[test]
fn text_ranges_validate_only_fetched_utf8_and_reject_split_code_points() {
    let mut bytes = frame(b"", "é🦀Z", b"unread");
    bytes[HEADER + 6] = 0xff;
    let source = CountingSource::new(&bytes);
    let request = Request::<HEADER>::open(&source, SCHEMA, bytes.len()).unwrap();
    let title = request.text::<32>(TITLE).unwrap();
    source.assert_header_only();
    let mut storage = [0xa5; 16];
    assert_eq!(title.read_range_into(0..2, &mut storage), Ok("é"));
    assert_eq!(title.read_range_into(2..6, &mut storage), Ok("🦀"));
    for range in [0..1, 1..2, 2..3, 3..6, 6..7] {
        let copies = source.reads.borrow().len();
        assert_eq!(
            title.read_range_into(range.clone(), &mut storage),
            Err(Error::Utf8)
        );
        assert_eq!(
            source.reads.borrow()[copies],
            HEADER + range.start..HEADER + range.end
        );
    }
    assert_eq!(title.read_into(&mut storage), Err(Error::Utf8));
    let copies = source.reads.borrow().len();
    assert_eq!(
        title.read_into(&mut storage[..6]),
        Err(Error::BufferTooSmall)
    );
    assert_eq!(source.reads.borrow().len(), copies);
}

fn low_level_encode(output: &mut [u8]) -> Result<&[u8], Error> {
    let mut builder = Builder::<HEADER>::new(output, SCHEMA)?;
    builder.scalar(24, ID)?;
    builder.bytes::<4>(BODY, b"body")?;
    builder.text::<6>(TITLE, "title!")?;
    builder.bytes::<3>(UNUSED, b"end")?;
    Ok(builder.finish())
}

#[test]
fn builder_capacity_boundaries_publish_only_successful_complete_results() {
    const LENGTH: usize = HEADER + 4 + 6 + 3;
    let expected = frame(b"body", "title!", b"end");
    for capacity in 0..=LENGTH + 2 {
        let mut storage = [0xa5; LENGTH + 2];
        let mut published = None;
        let result = low_level_encode(&mut storage[..capacity]).map(|bytes| {
            published = Some(bytes.to_vec());
            bytes.len()
        });
        if capacity < LENGTH {
            assert_eq!(result, Err(Error::BufferTooSmall));
            assert!(published.is_none());
            if capacity < HEADER {
                assert_eq!(storage, [0xa5; LENGTH + 2]);
            } else {
                // Low-level construction is intentionally not transactional:
                // earlier header/fields remain written and must be discarded.
                assert_eq!(&storage[..4], b"TPW1");
                assert_eq!(&storage[24..32], &ID.to_le_bytes());
            }
        } else {
            assert_eq!(result, Ok(LENGTH));
            assert_eq!(published.as_deref(), Some(expected.as_slice()));
            assert_eq!(&storage[LENGTH..], &[0xa5; 2]);
        }
    }
}

#[test]
fn one_low_level_field_refusal_preserves_all_prior_writes() {
    const CAPACITY: usize = HEADER + 8;
    let mut baseline = [0xa5; CAPACITY];
    {
        let mut builder = Builder::<HEADER>::new(&mut baseline, SCHEMA).unwrap();
        builder.scalar(24, ID).unwrap();
        builder.bytes::<2>(BODY, b"ok").unwrap();
    }
    for shape in 0..7 {
        let mut storage = [0xa5; CAPACITY];
        let result = {
            let mut builder = Builder::<HEADER>::new(&mut storage, SCHEMA).unwrap();
            builder.scalar(24, ID).unwrap();
            builder.bytes::<2>(BODY, b"ok").unwrap();
            match shape {
                0 => builder.bytes::<2>(UNUSED, b"big"),
                1 => builder.bytes::<8>(UNUSED, b"seven!!"),
                2 => builder.bytes::<2>(HEADER - 7, b"x"),
                3 => builder.bytes::<2>(usize::MAX, b"x"),
                4 => builder.scalar(0, 7_u64),
                5 => builder.scalar(HEADER - 1, 7_u64),
                _ => builder.scalar(usize::MAX, 7_u64),
            }
        };
        let expected = match shape {
            0 => Error::Limit,
            1 => Error::BufferTooSmall,
            _ => Error::Bounds,
        };
        assert_eq!(result, Err(expected));
        assert_eq!(storage, baseline);
    }
}

#[test]
fn child_views_preserve_nested_full_and_empty_ranges_without_fetching() {
    let bytes = frame(b"abcdefghij", "title", b"unselected");
    let source = CountingSource::new(&bytes);
    let request = Request::<HEADER>::open(&source, SCHEMA, bytes.len()).unwrap();
    let body = request.bytes::<64>(BODY).unwrap();
    let full = body.slice(0..body.len()).unwrap();
    let middle = full.slice(2..8).unwrap();
    let child = middle.slice(1..4).unwrap();
    let empty_start = child.slice(0..0).unwrap();
    let empty_end = child.slice(child.len()..child.len()).unwrap();
    assert_eq!(full.len(), 10);
    assert_eq!(middle.len(), 6);
    assert_eq!(child.len(), 3);
    assert!(empty_start.is_empty() && empty_end.is_empty());
    source.assert_header_only();

    let mut scratch = [0xa5; 8];
    assert_eq!(
        empty_end.slice(0..0).unwrap().read_into(&mut scratch),
        Ok(&b""[..])
    );
    assert_eq!(scratch, [0xa5; 8]);
    source.assert_header_only();
    assert_eq!(child.read_into(&mut scratch), Ok(&b"def"[..]));
    assert_eq!(
        source.reads.borrow().last(),
        Some(&(HEADER + 3..HEADER + 6))
    );
    assert_eq!(&scratch[3..], &[0xa5; 5]);

    let bytes = frame(b"", "", b"");
    let source = CountingSource::new(&bytes);
    let request = Request::<HEADER>::open(&source, SCHEMA, bytes.len()).unwrap();
    let empty = request.bytes::<64>(BODY).unwrap().slice(0..0).unwrap();
    assert!(empty.is_empty());
    source.assert_header_only();
}

#[test]
fn invalid_child_ranges_refuse_before_any_payload_copy() {
    let bytes = frame(b"abcdef", "title", b"unselected");
    let source = CountingSource::new(&bytes);
    let request = Request::<HEADER>::open(&source, SCHEMA, bytes.len()).unwrap();
    let body = request.bytes::<64>(BODY).unwrap();
    for range in [
        4..3,
        0..7,
        7..7,
        usize::MAX..usize::MAX,
        0..usize::MAX,
        usize::MAX..0,
    ] {
        assert!(matches!(body.slice(range), Err(Error::Bounds)));
        source.assert_header_only();
    }
    let child = body.slice(2..4).unwrap();
    assert!(matches!(child.slice(0..3), Err(Error::Bounds)));
    assert!(matches!(child.slice(3..3), Err(Error::Bounds)));
    assert!(matches!(child.slice(2..1), Err(Error::Bounds)));
    source.assert_header_only();
}

#[test]
fn owned_child_reads_copy_only_selected_bytes_and_outlive_the_input_scope() {
    let owned = {
        let bytes = frame(b"0123456789", "title", b"unselected");
        let source = CountingSource::new(&bytes);
        let owned = with_source(&source, bytes.len(), |source| {
            let request = Request::<HEADER>::open(source, SCHEMA, bytes.len())?;
            let child = request.bytes::<64>(BODY)?.slice(2..9)?.slice(1..5)?;
            child.read_in(Global)
        })
        .unwrap();
        assert_eq!(owned, b"3456");
        assert_eq!(
            source.reads.borrow().as_slice(),
            &[0..PREFIX_LEN, PREFIX_LEN..HEADER, HEADER + 3..HEADER + 7]
        );
        owned
    };
    assert_eq!(owned, b"3456");
}
