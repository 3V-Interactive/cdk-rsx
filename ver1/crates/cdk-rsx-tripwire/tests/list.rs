use cdk_rsx_tripwire::{
    Error, List, ListView, Message, SliceSource, Source, SourceWindow, message,
};
use std::{
    cell::{Cell, RefCell},
    ops::Range,
};

#[message]
pub struct Fixed {
    id: u64,
    ready: bool,
}
#[message]
pub struct Variable {
    id: u16,
    body: Bytes<8>,
}
#[message]
pub struct BytesOnly {
    body: Bytes<8>,
}
#[message]
pub struct Empty {}
#[message]
pub struct Structured {
    left: Bytes<2>,
    right: Bytes<3>,
}
#[message]
pub struct Parent {
    before: u8,
    items: List<Variable, 4>,
    after: u16,
}

fn encoded<'a, M: Message, const MAX: usize>(items: &[M::Args<'a>]) -> Vec<u8> {
    let mut output = vec![0; List::<M, MAX>::encoded_len(items).unwrap()];
    let pointer = output.as_ptr();
    let result = List::<M, MAX>::encode_into(items, &mut output).unwrap();
    assert_eq!(result.as_ptr(), pointer);
    output
}
struct Spy<'a> {
    bytes: &'a [u8],
    copies: RefCell<Vec<Range<usize>>>,
    deny_from: Option<usize>,
}
impl Source for Spy<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }
    fn copy_range(&self, at: usize, output: &mut [u8]) -> Result<(), Error> {
        let end = at.checked_add(output.len()).ok_or(Error::Bounds)?;
        if self.deny_from.is_some_and(|first| end > first) {
            return Err(Error::Source);
        }
        output.copy_from_slice(self.bytes.get(at..end).ok_or(Error::Bounds)?);
        self.copies.borrow_mut().push(at..end);
        Ok(())
    }
    fn borrow_range(&self, at: usize, length: usize) -> Option<&[u8]> {
        self.bytes.get(at..at.checked_add(length)?)
    }
}

#[test]
fn fixed_children_have_no_offset_table_and_use_direct_indices() {
    let values = [
        FixedArgs {
            id: u64::MAX,
            ready: false,
        },
        FixedArgs {
            id: 0x0807_0605_0403_0201,
            ready: true,
        },
    ];
    let bytes = encoded::<Fixed<'static>, 128>(&values);
    assert_eq!(
        bytes,
        [
            2, 0, 0, 0, 255, 255, 255, 255, 255, 255, 255, 255, 0, 1, 2, 3, 4, 5, 6, 7, 8, 1
        ]
    );
    let spy = Spy {
        bytes: &bytes,
        copies: RefCell::new(vec![]),
        deny_from: None,
    };
    let list =
        ListView::<Fixed<'static>, 128>::open(SourceWindow::from_source(&spy), 4096).unwrap();
    assert_eq!(*spy.copies.borrow(), [0..4]);
    assert_eq!(list.len(), 2);
    assert!(!list.is_empty());
    assert!(list.get(2).unwrap().is_none());
    let child = list.get(1).unwrap().unwrap();
    assert_eq!(child.id(), 0x0807_0605_0403_0201);
    assert!(child.ready().unwrap());
    assert_eq!(*spy.copies.borrow(), [0..4, 13..22]);
    let mut iterator = list.iter();
    assert_eq!(iterator.len(), 2);
    assert_eq!(iterator.next().unwrap().unwrap().id(), u64::MAX);
    assert_eq!(iterator.len(), 1);
    assert!(iterator.next().is_some());
    assert!(iterator.next().is_none());
    assert!(iterator.next().is_none());
}

#[test]
fn variable_children_use_cumulative_ends_and_exact_original_windows() {
    let values = [
        VariableArgs {
            id: 0x1122,
            body: b"a",
        },
        VariableArgs {
            id: 0x3344,
            body: b"",
        },
        VariableArgs {
            id: 0x5566,
            body: b"xyz",
        },
    ];
    let bytes = encoded::<Variable<'static>, 128>(&values);
    assert_eq!(
        bytes,
        [
            3, 0, 0, 0, 3, 0, 0, 0, 5, 0, 0, 0, 0x22, 0x11, b'a', 0x44, 0x33, 0x66, 0x55, b'x',
            b'y', b'z'
        ]
    );
    let mut original = vec![99];
    original.extend_from_slice(&bytes);
    original.extend_from_slice(b"suffix");
    let spy = Spy {
        bytes: &original,
        copies: RefCell::new(vec![]),
        deny_from: None,
    };
    let span = SourceWindow::from_source(&spy)
        .slice(1..1 + bytes.len())
        .unwrap();
    let child = {
        let list = ListView::<Variable<'static>, 128>::open(span, 4096).unwrap();
        assert_eq!(*spy.copies.borrow(), [1..5, 5..13]);
        list.get(2).unwrap().unwrap()
    };
    assert_eq!(child.id(), 0x5566);
    let body = child.body().unwrap();
    assert_eq!(body.as_slice(), Some(b"xyz".as_slice()));
    assert_eq!(body.as_slice().unwrap().as_ptr(), original[20..23].as_ptr());
    assert_eq!(*spy.copies.borrow(), [1..5, 5..13, 9..13, 18..20]);
}

#[test]
fn parent_builder_uses_borrowed_typed_args_and_scoped_iteration() {
    let values = [
        VariableArgs {
            id: 7,
            body: b"first",
        },
        VariableArgs {
            id: 8,
            body: b"second",
        },
    ];
    let bytes = ParentArgs {
        before: 9,
        items: &values,
        after: 0x1234,
    }
    .encode()
    .unwrap();
    let mut expected = vec![9, 0x34, 0x12];
    expected.extend_from_slice(&encoded::<Variable<'static>, 4>(&values));
    assert_eq!(bytes, expected);
    Parent::with_slice(&bytes, 4096, |request| {
        assert_eq!(request.before(), 9);
        assert_eq!(request.after(), 0x1234);
        let list = request.items().unwrap();
        let ids = list
            .iter()
            .map(|child| child.unwrap().id())
            .collect::<Vec<_>>();
        assert_eq!(ids, [7, 8]);
        let child = {
            let local = request.items().unwrap();
            local.get(0).unwrap().unwrap()
        };
        assert_eq!(child.body().unwrap().as_slice(), Some(b"first".as_slice()));
    })
    .unwrap();
}

#[test]
fn count_zero_and_zero_width_children_are_unambiguous() {
    let none: [EmptyArgs; 0] = [];
    assert_eq!(encoded::<Empty<'static>, 0>(&none), [0, 0, 0, 0]);
    assert_eq!(<List<Empty<'static>, 0> as Message>::MAX_ENCODED_LEN, 4);
    assert_eq!(
        <List<Variable<'static>, 0> as Message>::FIXED_ENCODED_LEN,
        Some(4)
    );
    assert_eq!(
        <List<Empty<'static>, 128> as Message>::FIXED_ENCODED_LEN,
        Some(4)
    );
    let values = [EmptyArgs {}, EmptyArgs {}, EmptyArgs {}];
    let bytes = encoded::<Empty<'static>, 128>(&values);
    assert_eq!(bytes, [3, 0, 0, 0]);
    let source = SliceSource::new(&bytes);
    let list =
        ListView::<Empty<'static>, 128>::open(SourceWindow::from_source(&source), 4).unwrap();
    assert_eq!(list.iter().count(), 3);
    let children = [
        BytesOnlyArgs { body: b"" },
        BytesOnlyArgs { body: b"a" },
        BytesOnlyArgs { body: b"" },
    ];
    let bytes = encoded::<BytesOnly<'static>, 128>(&children);
    assert_eq!(bytes, [3, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, b'a']);
    let source = SliceSource::new(&bytes);
    let list =
        ListView::<BytesOnly<'static>, 128>::open(SourceWindow::from_source(&source), 128).unwrap();
    assert_eq!(list.get(0).unwrap().unwrap().body().unwrap().len(), 0);
    assert_eq!(list.get(2).unwrap().unwrap().body().unwrap().len(), 0);
}

#[test]
fn fixed_width_children_still_validate_their_fallible_args() {
    type Inner = List<Empty<'static>, 2>;
    let valid = [EmptyArgs {}, EmptyArgs {}];
    let empty: [EmptyArgs; 0] = [];
    let items = [valid.as_slice(), empty.as_slice()];
    assert_eq!(
        encoded::<Inner, 2>(&items),
        [2, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0]
    );
    let invalid = [EmptyArgs {}, EmptyArgs {}, EmptyArgs {}];
    assert_eq!(
        List::<Inner, 2>::encoded_len(&[invalid.as_slice()]),
        Err(Error::Limit)
    );
    let mut output = [0xaa; 16];
    assert!(List::<Inner, 2>::encode_into(&[invalid.as_slice()], &mut output).is_err());
    assert_eq!(output, [0xaa; 16]);
}

#[test]
fn malformed_container_metadata_rejects_without_child_reads() {
    fn reject(bytes: &[u8]) {
        let source = SliceSource::new(bytes);
        assert!(
            ListView::<Variable<'static>, 3>::open(SourceWindow::from_source(&source), 4096)
                .is_err()
        );
    }
    for n in 0..4 {
        reject(&[0, 0, 0][..n]);
    }
    reject(&[0, 0, 0, 0, 1]);
    reject(&u32::MAX.to_le_bytes());
    reject(&[3, 0, 0, 0]);
    let bytes = encoded::<Variable<'static>, 3>(&[
        VariableArgs { id: 1, body: b"a" },
        VariableArgs { id: 2, body: b"b" },
        VariableArgs { id: 3, body: b"c" },
    ]);
    for (at, end) in [(4, 7u32), (8, 2), (8, u32::MAX)] {
        let mut bad = bytes.clone();
        bad[at..at + 4].copy_from_slice(&end.to_le_bytes());
        reject(&bad);
    }
    // One oversized child cannot hide inside the aggregate maximum for three.
    let mut bad = vec![1, 0, 0, 0];
    bad.extend_from_slice(&[1; 11]);
    reject(&bad);
    let source = Spy {
        bytes: &u32::MAX.to_le_bytes(),
        copies: RefCell::new(vec![]),
        deny_from: Some(4),
    };
    assert!(
        ListView::<Variable<'static>, 3>::open(SourceWindow::from_source(&source), 4096).is_err()
    );
    assert_eq!(*source.copies.borrow(), [0..4]);
    let source = SliceSource::new(&[0, 0, 0, 0]);
    assert!(ListView::<Variable<'static>, 3>::open(SourceWindow::from_source(&source), 3).is_err());
    let values = [FixedArgs { id: 1, ready: true }];
    let bytes = encoded::<Fixed<'static>, 3>(&values);
    for bad in [
        bytes[..bytes.len() - 1].to_vec(),
        [bytes.as_slice(), &[0]].concat(),
    ] {
        let source = SliceSource::new(&bad);
        assert!(
            ListView::<Fixed<'static>, 3>::open(SourceWindow::from_source(&source), 4096).is_err()
        );
    }
    assert!(List::<Fixed<'static>, 0>::encoded_len(&values).is_err());
    let mut short = [0; 3];
    assert!(List::<Fixed<'static>, 3>::encode_into(&values, &mut short).is_err());
}

#[test]
fn directory_validation_is_bounded_and_child_structure_opens_lazily() {
    let items = (0..128)
        .map(|id| VariableArgs { id, body: b"x" })
        .collect::<Vec<_>>();
    let bytes = encoded::<Variable<'static>, 128>(&items);
    let payload = 4 + 127 * 4;
    let source = Spy {
        bytes: &bytes,
        copies: RefCell::new(vec![]),
        deny_from: Some(payload),
    };
    let list =
        ListView::<Variable<'static>, 128>::open(SourceWindow::from_source(&source), 4096).unwrap();
    assert!(
        source
            .copies
            .borrow()
            .iter()
            .all(|range| range.len() <= 128 && range.end <= payload)
    );
    assert_eq!(
        source
            .copies
            .borrow()
            .iter()
            .map(|range| range.len())
            .sum::<usize>(),
        payload
    );
    assert!(list.get(0).is_err());
    let mut bytes = encoded::<Structured<'static>, 2>(&[
        StructuredArgs {
            left: b"a",
            right: b"b",
        },
        StructuredArgs {
            left: b"c",
            right: b"d",
        },
    ]);
    bytes[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
    let source = SliceSource::new(&bytes);
    let list =
        ListView::<Structured<'static>, 2>::open(SourceWindow::from_source(&source), 4096).unwrap();
    assert!(list.get(0).is_err());
    let mut iter = list.iter();
    assert!(iter.next().unwrap().is_err());
    assert_eq!(
        iter.next().unwrap().unwrap().left().unwrap().as_slice(),
        Some(b"c".as_slice())
    );
    assert!(iter.next().is_none());
}

struct Direct;
struct DirectArgs<'a> {
    bytes: &'a [u8],
    destination: usize,
    writes: &'a Cell<usize>,
}
impl Message for Direct {
    type View<'msg> = SourceWindow<'msg>;
    type Args<'input> = DirectArgs<'input>;
    const MAX_ENCODED_LEN: usize = 16;
    const FIXED_ENCODED_LEN: Option<usize> = None;
    #[cfg(not(target_family = "wasm"))]
    const SCHEMA: [u8; 16] = [0; 16];
    fn open_window<'msg>(window: SourceWindow<'msg>, _: usize) -> Result<Self::View<'msg>, Error> {
        Ok(window)
    }
    fn encoded_len<'input>(args: &Self::Args<'input>) -> Result<usize, Error> {
        Ok(args.bytes.len())
    }
    fn encode_into<'input, 'out>(
        args: &Self::Args<'input>,
        output: &'out mut [u8],
    ) -> Result<&'out [u8], Error> {
        assert_eq!(output.as_ptr() as usize, args.destination);
        assert_eq!(output.len(), args.bytes.len());
        output.copy_from_slice(args.bytes);
        args.writes.set(args.writes.get() + 1);
        Ok(output)
    }
}
struct Redirect<const WIDTH: usize = 1, const MAXIMUM: usize = 1>;
enum BadChild {
    Foreign,
    Short,
    WrongWidth,
}
impl<const WIDTH: usize, const MAXIMUM: usize> Message for Redirect<WIDTH, MAXIMUM> {
    type View<'msg> = SourceWindow<'msg>;
    type Args<'input> = BadChild;
    const MAX_ENCODED_LEN: usize = MAXIMUM;
    const FIXED_ENCODED_LEN: Option<usize> = Some(WIDTH);
    #[cfg(not(target_family = "wasm"))]
    const SCHEMA: [u8; 16] = [0; 16];
    fn open_window<'msg>(window: SourceWindow<'msg>, _: usize) -> Result<Self::View<'msg>, Error> {
        Ok(window)
    }
    fn encoded_len<'input>(args: &Self::Args<'input>) -> Result<usize, Error> {
        Ok(if matches!(args, BadChild::WrongWidth) {
            WIDTH.saturating_sub(1)
        } else {
            WIDTH
        })
    }
    fn encode_into<'input, 'out>(
        args: &Self::Args<'input>,
        output: &'out mut [u8],
    ) -> Result<&'out [u8], Error> {
        Ok(match args {
            BadChild::Foreign => b"x",
            BadChild::Short => &output[..0],
            BadChild::WrongWidth => unreachable!(),
        })
    }
}

#[test]
fn children_encode_once_into_exact_final_destination_spans() {
    let mut final_buffer = [0xaa; 32];
    let start = final_buffer.as_ptr() as usize;
    let writes = Cell::new(0);
    let items = [
        DirectArgs {
            bytes: b"one",
            destination: start + 8,
            writes: &writes,
        },
        DirectArgs {
            bytes: b"two!",
            destination: start + 11,
            writes: &writes,
        },
    ];
    let output = List::<Direct, 2>::encode_into(&items, &mut final_buffer).unwrap();
    assert_eq!(
        output,
        [
            2, 0, 0, 0, 3, 0, 0, 0, b'o', b'n', b'e', b't', b'w', b'o', b'!'
        ]
    );
    assert_eq!(writes.get(), 2);
    assert_eq!(final_buffer[15..], [0xaa; 17]);
    // A safe custom Message cannot publish an unrelated returned slice as this
    // child's successfully initialized final destination.
    for invalid in [BadChild::Foreign, BadChild::Short, BadChild::WrongWidth] {
        assert!(List::<Redirect, 1>::encode_into(&[invalid], &mut final_buffer).is_err());
    }
    assert_eq!(
        List::<Redirect<2, 1>, 2>::encoded_len(&[BadChild::Foreign]),
        Err(Error::Limit)
    );
    let source = SliceSource::new(&[1, 0, 0, 0, 0, 0]);
    assert!(ListView::<Redirect<2, 1>, 2>::open(SourceWindow::from_source(&source), 4096).is_err());
}
