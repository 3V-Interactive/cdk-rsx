use cdk_rsx_tripwire::{Error, Message, SliceSource, Source, SourceWindow, message};
use std::{
    cell::{Cell, RefCell},
    marker::PhantomData,
    ops::Range,
};

mod contacts {
    use cdk_rsx_tripwire::message;

    #[message]
    pub struct Address {
        postal_code: u32,
        city: Text<4>,
        street: Bytes<6>,
    }
}

#[message]
pub struct Order {
    tag: u8,
    address: Nested<contacts::Address>,
    tail: Bytes<3>,
}
#[message]
pub struct RawOrder {
    tag: u8,
    address: Bytes<18>,
    tail: Bytes<3>,
}
#[message]
pub struct Empty {}
#[message]
pub struct ZeroParent {
    before: u8,
    child: Nested<Empty>,
    after: u16,
}
#[message]
pub struct FixedChild {
    ready: bool,
    number: u64,
}
#[message]
pub struct FixedParent {
    child: Nested<FixedChild>,
}
#[message]
pub struct UncheckedChild {
    ready: bool,
    first: Bytes<1>,
    middle: Bytes<1>,
    last: Text<1>,
}
#[message]
pub struct ChildEnvelope {
    child: Nested<UncheckedChild>,
}
#[message]
pub struct Capped {
    child: Nested<contacts::Address, 10>,
}
#[message]
pub struct WideCap {
    child: Nested<contacts::Address, 100>,
}
#[message]
pub struct ZeroCap {
    child: Nested<Empty, 0>,
}
#[message]
pub struct Inventory {
    items: List<contacts::Address, 4>,
}
#[message]
pub struct NoItems {
    items: List<Empty, 0>,
}
#[message]
pub struct FixedInventory {
    items: List<FixedChild, 4>,
}
#[message]
pub struct Dag {
    left: Nested<Inventory>,
    right: Nested<Inventory>,
}

pub struct Changing<'schema>(PhantomData<&'schema ()>);
pub struct ChangingArgs {
    calls: Cell<usize>,
    sizes: &'static [usize],
}
impl Message for Changing<'_> {
    type View<'msg> = SourceWindow<'msg>;
    type Args<'input> = ChangingArgs;
    const MAX_ENCODED_LEN: usize = 4;
    const FIXED_ENCODED_LEN: Option<usize> = None;
    const SCHEMA: [u8; 16] = [0x42; 16];
    fn open_window<'msg>(window: SourceWindow<'msg>, _: usize) -> Result<Self::View<'msg>, Error> {
        Ok(window)
    }
    fn encoded_len<'input>(args: &Self::Args<'input>) -> Result<usize, Error> {
        let call = args.calls.get();
        args.calls.set(call + 1);
        Ok(args.sizes[call.min(args.sizes.len() - 1)])
    }
    fn encode_into<'input, 'out>(
        _: &Self::Args<'input>,
        output: &'out mut [u8],
    ) -> Result<&'out [u8], Error> {
        output.fill(0x66);
        Ok(output)
    }
}
#[message]
pub struct ChangingParent {
    child: Nested<Changing>,
}

struct Spy<'a> {
    bytes: &'a [u8],
    copies: RefCell<Vec<Range<usize>>>,
    deny_after: Option<usize>,
}
impl Source for Spy<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }
    fn copy_range(&self, at: usize, destination: &mut [u8]) -> Result<(), Error> {
        let end = at.checked_add(destination.len()).ok_or(Error::Bounds)?;
        if self.deny_after.is_some_and(|limit| end > limit) {
            return Err(Error::Source);
        }
        destination.copy_from_slice(self.bytes.get(at..end).ok_or(Error::Bounds)?);
        self.copies.borrow_mut().push(at..end);
        Ok(())
    }
    fn borrow_range(&self, at: usize, length: usize) -> Option<&[u8]> {
        self.bytes.get(at..at.checked_add(length)?)
    }
}

fn address() -> contacts::AddressArgs<'static> {
    contacts::AddressArgs {
        postal_code: 0x0403_0201,
        city: "Oslo",
        street: b"road",
    }
}

#[test]
fn cross_module_typed_args_preserve_the_equivalent_byte_field_encoding() {
    let address_bytes = address().encode().unwrap();
    assert_eq!(
        address_bytes,
        [
            1, 2, 3, 4, 4, 0, 0, 0, b'O', b's', b'l', b'o', b'r', b'o', b'a', b'd'
        ]
    );
    let args = OrderArgs {
        tag: 9,
        address: address(),
        tail: b"end",
    };
    let bytes = args.encode().unwrap();
    let raw = RawOrderArgs {
        tag: 9,
        address: &address_bytes,
        tail: b"end",
    }
    .encode()
    .unwrap();
    assert_eq!(bytes, raw);
    assert_eq!(Order::FIXED_LEN, 5);
    assert_eq!(contacts::Address::FIXED_LEN, 8);
    assert_eq!(<Order as Message>::MAX_ENCODED_LEN, 26);
    assert_eq!(<Order as Message>::FIXED_ENCODED_LEN, None);

    let mut output = [0xa5; 32];
    let pointer = output.as_ptr();
    let encoded = args.encode_into(&mut output).unwrap();
    assert_eq!(encoded.as_ptr(), pointer);
    assert_eq!(encoded, bytes);
    assert!(output[bytes.len()..].iter().all(|value| *value == 0xa5));
    let mut short = [0xa5; 8];
    assert_eq!(args.encode_into(&mut short), Err(Error::BufferTooSmall));
    assert_eq!(short, [0xa5; 8]);
    let invalid = OrderArgs {
        tag: 0,
        address: contacts::AddressArgs {
            city: "longer",
            ..address()
        },
        tail: b"",
    };
    assert_eq!(invalid.encode_into(&mut output), Err(Error::Limit));
}

#[test]
fn selected_child_owns_its_header_and_borrows_the_exact_original_frame() {
    let bytes = OrderArgs {
        tag: 9,
        address: address(),
        tail: b"end",
    }
    .encode()
    .unwrap();
    let mut framed = vec![0xde, 0xad];
    framed.extend_from_slice(&bytes);
    framed.extend_from_slice(b"unrelated trailer");
    let spy = Spy {
        bytes: &framed,
        copies: RefCell::new(vec![]),
        deny_after: None,
    };
    let frame = SourceWindow::new(&spy, 2..2 + bytes.len()).unwrap();
    let child = {
        let parent = <Order as Message>::open_window(frame, 128).unwrap();
        assert_eq!(*spy.copies.borrow(), [2..7]);
        assert_eq!(parent.tag(), 9);
        let child = parent.address().unwrap();
        assert_eq!(*spy.copies.borrow(), [2..7, 7..15]);
        assert_eq!(parent.tail().unwrap().as_slice(), Some(b"end".as_slice()));
        child
    };
    assert_eq!(child.postal_code(), 0x0403_0201);
    let mut city = [0; 4];
    assert_eq!(child.city().unwrap().read_into(&mut city).unwrap(), "Oslo");
    let street = child.street().unwrap().as_slice().unwrap();
    assert_eq!(street, b"road");
    assert_eq!(street.as_ptr(), framed[19..23].as_ptr());
    assert_eq!(*spy.copies.borrow(), [2..7, 7..15, 15..19]);
}

#[test]
fn scalar_rejection_leaves_nested_headers_and_payload_unread() {
    let bytes = OrderArgs {
        tag: 0,
        address: address(),
        tail: b"end",
    }
    .encode()
    .unwrap();
    let spy = Spy {
        bytes: &bytes,
        copies: RefCell::new(vec![]),
        deny_after: Some(Order::FIXED_LEN),
    };
    assert_eq!(Order::with_source(&spy, 128, |parent| parent.tag()), Ok(0));
    assert_eq!(*spy.copies.borrow(), [0..5]);
    assert_eq!(
        Order::with_source(&spy, bytes.len() - 1, |_| ()),
        Err(Error::Limit)
    );
    assert_eq!(*spy.copies.borrow(), [0..5]);
}

#[test]
fn child_caps_and_truncation_reject_before_child_fixed_copy() {
    for child_length in [0, 7, 19] {
        let mut bytes = vec![0; Order::FIXED_LEN + child_length];
        bytes[1..5].copy_from_slice(&(child_length as u32).to_le_bytes());
        let spy = Spy {
            bytes: &bytes,
            copies: RefCell::new(vec![]),
            deny_after: Some(Order::FIXED_LEN),
        };
        let selected = Order::with_source(&spy, 128, |parent| parent.address().map(|_| ()));
        let expected = if child_length > 18 {
            Error::Limit
        } else {
            Error::Truncated
        };
        assert_eq!(selected, Ok(Err(expected)));
        assert_eq!(*spy.copies.borrow(), [0..5]);
    }
}

#[test]
fn nested_structural_admission_is_lazy_but_covers_all_child_intervals() {
    let mut bytes = vec![2];
    bytes.extend_from_slice(&2u32.to_le_bytes());
    bytes.extend_from_slice(&1u32.to_le_bytes());
    bytes.extend_from_slice(b"abc");
    let spy = Spy {
        bytes: &bytes,
        copies: RefCell::new(vec![]),
        deny_after: None,
    };
    assert_eq!(ChildEnvelope::with_source(&spy, 64, |_| ()), Ok(()));
    assert!(spy.copies.borrow().is_empty());
    assert_eq!(
        ChildEnvelope::with_source(&spy, 64, |parent| parent.child().map(|_| ())),
        Ok(Err(Error::Bounds))
    );
    assert_eq!(*spy.copies.borrow(), [0..9]);
}

#[test]
fn child_bool_limits_and_text_validation_remain_selected_and_lazy() {
    // Structurally sound: payload intervals [0,2], [2,2], [2,3].
    let bytes = [2, 2, 0, 0, 0, 2, 0, 0, 0, b'a', b'b', 0xff];
    let spy = Spy {
        bytes: &bytes,
        copies: RefCell::new(vec![]),
        deny_after: None,
    };
    ChildEnvelope::with_source(&spy, 64, |parent| {
        let child = parent.child().unwrap();
        assert_eq!(*spy.copies.borrow(), [0..9]);
        assert_eq!(child.ready(), Err(Error::InvalidBool));
        assert!(matches!(child.first(), Err(Error::Limit)));
        assert_eq!(child.middle().unwrap().len(), 0);
        let text = child.last().unwrap();
        assert_eq!(*spy.copies.borrow(), [0..9]);
        assert_eq!(text.read_into(&mut [0; 1]), Err(Error::Utf8));
        assert_eq!(*spy.copies.borrow(), [0..9, 11..12]);
    })
    .unwrap();
}

#[test]
fn zero_width_and_fixed_children_keep_exact_canonical_widths() {
    let bytes = ZeroParentArgs {
        before: 7,
        child: EmptyArgs {},
        after: 0x1234,
    }
    .encode()
    .unwrap();
    assert_eq!(bytes, [7, 0x34, 0x12]);
    assert_eq!(<ZeroParent as Message>::FIXED_ENCODED_LEN, Some(3));
    assert_eq!(<FixedParent as Message>::FIXED_ENCODED_LEN, Some(9));
    let spy = Spy {
        bytes: &bytes,
        copies: RefCell::new(vec![]),
        deny_after: Some(3),
    };
    ZeroParent::with_source(&spy, 3, |parent| {
        parent.child().unwrap();
        assert_eq!(parent.after(), 0x1234);
    })
    .unwrap();
    assert_eq!(*spy.copies.borrow(), [0..3]);
    let bytes = FixedParentArgs {
        child: FixedChildArgs {
            ready: true,
            number: u64::MAX,
        },
    }
    .encode()
    .unwrap();
    let source = SliceSource::new(&bytes);
    let parent =
        <FixedParent as Message>::open_window(SourceWindow::from_source(&source), 9).unwrap();
    let child = parent.child().unwrap();
    assert!(child.ready().unwrap());
    assert_eq!(child.number(), u64::MAX);
}

#[test]
fn explicit_nested_caps_narrow_without_changing_the_child_contract_or_bytes() {
    assert_eq!(<Capped as Message>::MAX_ENCODED_LEN, 10);
    assert_eq!(<WideCap as Message>::MAX_ENCODED_LEN, 18);
    assert_eq!(Capped::FIELDS[0].4, 10);
    let valid = CappedArgs {
        child: contacts::AddressArgs {
            postal_code: 7,
            city: "a",
            street: b"b",
        },
    }
    .encode()
    .unwrap();
    assert_eq!(valid, [7, 0, 0, 0, 1, 0, 0, 0, b'a', b'b']);
    assert_eq!(
        CappedArgs { child: address() }.encoded_len(),
        Err(Error::Limit)
    );
    let mut output = [0xa5; 32];
    assert_eq!(
        CappedArgs { child: address() }.encode_into(&mut output),
        Err(Error::Limit)
    );
    assert_eq!(output, [0xa5; 32]);
    let bytes = address().encode().unwrap();
    let spy = Spy {
        bytes: &bytes,
        copies: RefCell::new(vec![]),
        deny_after: Some(0),
    };
    assert_eq!(
        Capped::with_source(&spy, 64, |parent| parent.child().map(|_| ())),
        Ok(Err(Error::Limit))
    );
    assert!(spy.copies.borrow().is_empty());
    let bytes = ZeroCapArgs {
        child: EmptyArgs {},
    }
    .encode()
    .unwrap();
    assert!(bytes.is_empty());
    ZeroCap::with_slice(&bytes, 0, |parent| {
        parent.child().unwrap();
    })
    .unwrap();
}

#[test]
fn typed_encoders_refuse_changing_lengths_before_publishing_an_implicit_tail() {
    let args = ChangingParentArgs {
        child: ChangingArgs {
            calls: Cell::new(0),
            sizes: &[4, 2],
        },
    };
    assert_eq!(args.encode_into(&mut [0; 4]), Err(Error::Bounds));
    let args = ChangingParentArgs {
        child: ChangingArgs {
            calls: Cell::new(0),
            sizes: &[4, 2, 2],
        },
    };
    assert_eq!(args.encode(), Err(Error::Bounds));
}

#[test]
fn native_typed_metadata_references_flat_child_schemas_only() {
    assert_eq!(
        Order::FIELDS,
        &[
            ("tag", "u8", Some(0), None, 1),
            ("address", "nested", None, Some(1), 18),
            ("tail", "bytes", None, None, 3),
        ]
    );
    let child_schema = contacts::Address::SCHEMA
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let expected = format!(
        "{{\"format\":\"tripwire-compact-1\",\"name\":\"Order\",\"fixed_len\":5,\"fields\":[{{\"name\":\"tag\",\"kind\":\"u8\",\"offset\":0,\"bound\":1}},{{\"name\":\"address\",\"kind\":\"nested\",\"boundary_offset\":1,\"bound\":18,\"schema\":\"{child_schema}\"}},{{\"name\":\"tail\",\"kind\":\"bytes\",\"boundary_offset\":null,\"bound\":3}}]}}"
    );
    assert_eq!(Order::DESCRIPTOR, expected);
    assert_eq!(
        Order::SCHEMA,
        cdk_rsx_tripwire::metadata::schema(expected.as_bytes())
    );
    assert!(!Order::DESCRIPTOR.contains("postal_code"));

    let list_schema = <cdk_rsx_tripwire::List<contacts::Address<'static>, 4> as Message>::SCHEMA
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    let expected = format!(
        "{{\"format\":\"tripwire-compact-1\",\"name\":\"Inventory\",\"fixed_len\":0,\"fields\":[{{\"name\":\"items\",\"kind\":\"list\",\"boundary_offset\":null,\"bound\":88,\"schema\":\"{list_schema}\",\"item_schema\":\"{child_schema}\",\"max_count\":4,\"item_fixed_len\":null}}]}}"
    );
    assert_eq!(Inventory::DESCRIPTOR, expected);
    let mut schemas = std::collections::BTreeMap::new();
    Inventory::visit_schemas(&mut |schema, descriptor| {
        schemas.insert(schema, descriptor).is_none()
    });
    assert_eq!(schemas.len(), 2);
    assert_eq!(schemas[&Inventory::SCHEMA], Inventory::DESCRIPTOR);
    assert_eq!(
        schemas[&contacts::Address::SCHEMA],
        contacts::Address::DESCRIPTOR
    );
    assert!(FixedInventory::DESCRIPTOR.ends_with("\"max_count\":4,\"item_fixed_len\":9}]}"));
    let mut schemas = std::collections::BTreeMap::new();
    let mut visits = 0;
    Dag::visit_schemas(&mut |schema, descriptor| {
        visits += 1;
        schemas.insert(schema, descriptor).is_none()
    });
    assert_eq!(schemas.len(), 3);
    assert_eq!(visits, 4);
    let mut visits = 0;
    Dag::visit_schemas(&mut |_, _| {
        visits += 1;
        false
    });
    assert_eq!(visits, 1);

    assert!(
        NoItems::DESCRIPTOR
            .ends_with("\"item_schema\":null,\"max_count\":0,\"item_fixed_len\":null}]}")
    );
    assert_eq!(<NoItems as Message>::FIXED_ENCODED_LEN, Some(4));
    let mut visits = 0;
    NoItems::visit_schemas(&mut |_, _| {
        visits += 1;
        true
    });
    assert_eq!(visits, 1);
    assert_eq!(NoItemsArgs { items: &[] }.encode().unwrap(), [0, 0, 0, 0]);
}

#[test]
fn nested_encoding_measures_lengths_linearly_without_redundant_passes() {
    pub struct CountingLeaf<'schema>(PhantomData<&'schema ()>);
    pub struct CountingArgs<'a> {
        len_calls: &'a Cell<usize>,
        write_calls: &'a Cell<usize>,
    }

    impl Message for CountingLeaf<'_> {
        type View<'msg> = SourceWindow<'msg>;
        type Args<'input> = CountingArgs<'input>;
        const MAX_ENCODED_LEN: usize = 4;
        const FIXED_ENCODED_LEN: Option<usize> = Some(4);
        #[cfg(not(target_family = "wasm"))]
        const SCHEMA: [u8; 16] = [0x42; 16];

        fn open_window<'msg>(
            window: SourceWindow<'msg>,
            _max_bytes: usize,
        ) -> Result<Self::View<'msg>, Error> {
            Ok(window)
        }

        fn encoded_len<'input>(args: &Self::Args<'input>) -> Result<usize, Error> {
            args.len_calls.set(args.len_calls.get() + 1);
            Ok(4)
        }

        fn encode_into<'input, 'out>(
            args: &Self::Args<'input>,
            output: &'out mut [u8],
        ) -> Result<&'out [u8], Error> {
            args.write_calls.set(args.write_calls.get() + 1);
            let slot = output.get_mut(..4).ok_or(Error::BufferTooSmall)?;
            slot.copy_from_slice(&[1, 2, 3, 4]);
            Ok(slot)
        }
    }

    #[message]
    pub struct Depth1 {
        leaf: Nested<CountingLeaf>,
    }
    #[message]
    pub struct Depth2 {
        inner: Nested<Depth1>,
    }
    #[message]
    pub struct Depth3 {
        inner: Nested<Depth2>,
    }

    let len_calls = Cell::new(0);
    let write_calls = Cell::new(0);
    let args = Depth3Args {
        inner: Depth2Args {
            inner: Depth1Args {
                leaf: CountingArgs {
                    len_calls: &len_calls,
                    write_calls: &write_calls,
                },
            },
        },
    };
    let encoded = args.encode().unwrap();
    assert_eq!(encoded, [1, 2, 3, 4]);
    // 1 top-level encoded_len pass + 1 leaf default encode_direct check (O(1) in depth, not 2^depth).
    assert_eq!(len_calls.get(), 2);
    assert_eq!(write_calls.get(), 1);

    len_calls.set(0);
    write_calls.set(0);
    let mut storage = [0u8; 8];
    let slice = args.encode_into(&mut storage).unwrap();
    assert_eq!(slice, [1, 2, 3, 4]);
    assert_eq!(len_calls.get(), 2);
    assert_eq!(write_calls.get(), 1);
}

#[test]
fn text_view_as_str_and_read_in_validate_utf8() {
    #[message]
    pub struct Note {
        body: Text<16>,
    }

    let encoded = NoteArgs { body: "hello-rsx" }.encode().unwrap();
    Note::with_slice(&encoded, 16, |view| {
        let text = view.body().unwrap();
        assert_eq!(text.as_str(), Ok(Some("hello-rsx")));
        let mut buf = [0u8; 16];
        assert_eq!(text.read_into(&mut buf), Ok("hello-rsx"));
        let mut small = [0u8; 4];
        assert_eq!(text.read_into(&mut small), Err(Error::BufferTooSmall));
        let owned = text.read_in(std::alloc::Global).unwrap();
        assert_eq!(owned.as_slice(), b"hello-rsx");
    })
    .unwrap();

    struct CopyOnlySource<'a>(&'a [u8]);
    impl Source for CopyOnlySource<'_> {
        fn len(&self) -> usize {
            self.0.len()
        }
        fn copy_range(&self, at: usize, destination: &mut [u8]) -> Result<(), Error> {
            let end = at.checked_add(destination.len()).ok_or(Error::Bounds)?;
            let slice = self.0.get(at..end).ok_or(Error::Bounds)?;
            destination.copy_from_slice(slice);
            Ok(())
        }
    }
    Note::with_source(&CopyOnlySource(&encoded), 16, |view| {
        let text = view.body().unwrap();
        assert_eq!(text.as_str(), Ok(None));
    })
    .unwrap();

    let invalid = [0xff, 0xfe];
    Note::with_slice(&invalid, 16, |view| {
        let text = view.body().unwrap();
        assert_eq!(text.as_str(), Err(Error::Utf8));
        assert_eq!(text.read_in(std::alloc::Global), Err(Error::Utf8));
    })
    .unwrap();
}

