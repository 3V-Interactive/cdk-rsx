//! Exact source windows and direct final-region encoders.
use cdk_rsx_tripwire::{
    Builder, Error, Message, Request, SliceSource, Source, SourceWindow, message,
};
use std::{cell::RefCell, mem::MaybeUninit, ops::Range};

#[message]
struct Inner {
    id: u64,
    data: Bytes<16>,
}
#[message]
struct Outer {
    prefix: Bytes<16>,
    child: Bytes<128>,
    suffix: Bytes<16>,
}

struct Spy<'a> {
    bytes: &'a [u8],
    copies: RefCell<Vec<Range<usize>>>,
}
impl Source for Spy<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }
    fn copy_range(&self, offset: usize, output: &mut [u8]) -> Result<(), Error> {
        SliceSource::new(self.bytes).copy_range(offset, output)?;
        self.copies.borrow_mut().push(offset..offset + output.len());
        Ok(())
    }
    fn borrow_range(&self, offset: usize, length: usize) -> Option<&[u8]> {
        self.bytes.get(offset..offset.checked_add(length)?)
    }
}

#[test]
fn child_window_outlives_local_byte_view_and_copies_only_its_fixed_area() {
    let child = InnerArgs {
        id: u64::MAX,
        data: b"payload",
    }
    .encode()
    .unwrap();
    let bytes = OuterArgs {
        prefix: b"prefix",
        child: &child,
        suffix: b"tail",
    }
    .encode()
    .unwrap();
    let source = Spy {
        bytes: &bytes,
        copies: RefCell::new(Vec::new()),
    };
    Outer::with_source(&source, bytes.len(), |outer| {
        let child = {
            let temporary = outer.child().unwrap();
            <Inner<'static> as Message>::open_window(temporary.window(), 128).unwrap()
        };
        assert_eq!(child.id(), u64::MAX);
        let selected = child.data().unwrap();
        let borrowed = selected.as_slice().unwrap();
        assert_eq!(borrowed, b"payload");
        let payload_at = Outer::FIXED_LEN + 6 + Inner::FIXED_LEN;
        assert_eq!(borrowed.as_ptr(), bytes[payload_at..].as_ptr());
        let mut scratch = [0; 3];
        assert_eq!(
            selected.read_range_into(1..4, &mut scratch),
            Ok(&b"ayl"[..])
        );
        assert_eq!(
            source.copies.borrow().as_slice(),
            &[
                0..Outer::FIXED_LEN,
                Outer::FIXED_LEN + 6..Outer::FIXED_LEN + 6 + Inner::FIXED_LEN,
                payload_at + 1..payload_at + 4,
            ]
        );
    })
    .unwrap();
}

#[test]
fn windows_check_relative_ranges_and_admission_before_source_copy() {
    let input = SliceSource::new(b"prefixabcdefghsuffix");
    let window = SourceWindow::new(&input, 6..14).unwrap();
    assert_eq!(window.len(), 8);
    assert_eq!(
        window.slice(2..5).unwrap().borrow_range(0, 3),
        Some(&b"cde"[..])
    );
    assert_eq!(window.slice(8..8).unwrap().len(), 0);
    for range in [3..2, 0..9, 9..9, usize::MAX..usize::MAX] {
        assert!(matches!(window.slice(range), Err(Error::Bounds)));
    }
    let mut scratch = [0xa5; 3];
    for offset in [6, 8, usize::MAX] {
        assert_eq!(window.copy_range(offset, &mut scratch), Err(Error::Bounds));
        assert_eq!(scratch, [0xa5; 3]);
    }
    let source = Spy {
        bytes: b"prefixabcdefghsuffix",
        copies: RefCell::new(Vec::new()),
    };
    let short = SourceWindow::new(&source, 6..13).unwrap();
    assert!(matches!(
        Request::<8>::open_window(short, 32),
        Err(Error::Truncated)
    ));
    let full = SourceWindow::new(&source, 6..14).unwrap();
    assert!(matches!(
        Request::<8>::open_window(full, 7),
        Err(Error::Limit)
    ));
    assert!(source.copies.borrow().is_empty());
}

#[test]
fn virtual_large_origins_do_not_turn_relative_offsets_into_pointers() {
    struct Virtual;
    impl Source for Virtual {
        fn len(&self) -> usize {
            usize::MAX
        }
        fn copy_range(&self, _: usize, _: &mut [u8]) -> Result<(), Error> {
            panic!("no source copy expected")
        }
    }
    let source = Virtual;
    let tail = SourceWindow::new(&source, usize::MAX - 4..usize::MAX).unwrap();
    tail.copy_range(4, &mut []).unwrap();
    assert_eq!(tail.copy_range(usize::MAX, &mut [0]), Err(Error::Bounds));
    let mut uninit: [MaybeUninit<u8>; 0] = [];
    assert!(tail.copy_range_uninit(4, &mut uninit).unwrap().is_empty());
    let empty = tail.slice(4..4).unwrap();
    assert!(Request::<0>::open_window(empty, 0).is_ok());
    if usize::BITS > 32 {
        assert!(matches!(
            Request::<0>::open(&source, usize::MAX),
            Err(Error::Limit)
        ));
    }
}

#[test]
fn direct_region_writer_publishes_only_the_exact_successful_span() {
    let mut bytes = [0xa5; 16];
    let mut builder = Builder::<4>::new(&mut bytes).unwrap();
    builder
        .encoded::<8>(Some(0), 3, |output| {
            output.copy_from_slice(b"abc");
            Ok(output)
        })
        .unwrap();
    builder
        .encoded::<8>(None, 2, |output| {
            output.copy_from_slice(b"de");
            Ok(output)
        })
        .unwrap();
    assert_eq!(
        builder.finish(),
        &[3, 0, 0, 0, b'a', b'b', b'c', b'd', b'e']
    );
    assert_eq!(bytes[9..], [0xa5; 7]);

    for fault in 0..3 {
        let mut bytes = [0xa5; 12];
        let mut builder = Builder::<4>::new(&mut bytes).unwrap();
        builder
            .encoded::<8>(Some(0), 2, |out| {
                out.copy_from_slice(b"ok");
                Ok(out)
            })
            .unwrap();
        let result = builder.encoded::<4>(Some(0), 3, |out| {
            out[0] = 0x95;
            match fault {
                0 => Ok(&b"bad"[..]),
                1 => Ok(&out[..2]),
                _ => Err(Error::Source),
            }
        });
        assert_eq!(
            result,
            Err(if fault == 2 {
                Error::Source
            } else {
                Error::Bounds
            })
        );
        assert_eq!(builder.finish(), &[2, 0, 0, 0, b'o', b'k']);
    }
    let mut bytes = [0xa5; 4];
    let mut builder = Builder::<4>::new(&mut bytes).unwrap();
    assert_eq!(
        builder.encoded::<2>(Some(0), 3, |_| panic!("over bound")),
        Err(Error::Limit)
    );
    assert_eq!(
        builder.encoded::<2>(Some(3), 1, |_| panic!("bad boundary")),
        Err(Error::Bounds)
    );
    assert_eq!(
        builder.encoded::<2>(Some(0), 1, |_| panic!("short output")),
        Err(Error::BufferTooSmall)
    );
    builder.encoded::<0>(Some(0), 0, |out| Ok(out)).unwrap();
    assert_eq!(builder.finish(), [0; 4]);
}

#[test]
fn compiled_message_bounds_preserve_the_old_representable_domain() {
    #[message]
    struct Huge {
        a: Bytes<4294967295>,
        b: Bytes<4294967295>,
    }
    #[message]
    struct Fixed {
        value: u128,
    }
    #[message]
    struct Empty {}
    #[message]
    struct Zero {
        value: Bytes<0>,
    }
    assert_eq!(
        <Huge<'static> as Message>::MAX_ENCODED_LEN,
        u32::MAX as usize
    );
    assert_eq!(<Huge<'static> as Message>::FIXED_ENCODED_LEN, None);
    assert_eq!(<Fixed<'static> as Message>::FIXED_ENCODED_LEN, Some(16));
    assert_eq!(<Empty<'static> as Message>::FIXED_ENCODED_LEN, Some(0));
    assert_eq!(<Zero<'static> as Message>::FIXED_ENCODED_LEN, Some(0));
    assert_eq!(
        cdk_rsx_tripwire::max_encoded_len(usize::MAX, &[]),
        u32::MAX as usize
    );
    if usize::BITS > 32 {
        assert_eq!(cdk_rsx_tripwire::fixed_encoded_len(usize::MAX, &[]), None);
    }
    let args = FixedArgs { value: u128::MAX };
    let mut out = [0; 16];
    assert_eq!(<Fixed<'static> as Message>::encoded_len(&args), Ok(16));
    assert_eq!(
        <Fixed<'static> as Message>::encode_into(&args, &mut out),
        Ok(&[255; 16][..])
    );
    assert_eq!(<Fixed<'static> as Message>::SCHEMA, Fixed::SCHEMA);
}

#[test]
fn native_const_metadata_uses_flat_schema_refs_and_the_existing_domain() {
    use cdk_rsx_tripwire::metadata::{Part, build, len, schema};
    const PARTS: &[Part] = &[
        Part::Text("{\"max\":"),
        Part::Number(4294967295),
        Part::Text(",\"schema\":\""),
        Part::Schema([0xab; 16]),
        Part::Text("\"}"),
    ];
    const BYTES: [u8; len(PARTS)] = build(PARTS);
    assert_eq!(
        &BYTES,
        b"{\"max\":4294967295,\"schema\":\"abababababababababababababababab\"}"
    );
    assert_eq!(schema(Inner::DESCRIPTOR.as_bytes()), Inner::SCHEMA);
}
