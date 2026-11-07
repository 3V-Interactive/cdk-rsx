//! Lazy requests, nested lists and exact source windows against a plain parser.
//!
//! Every input generates a bounded valid envelope, then also tests raw input and
//! mutations of that valid frame. Header selects sequence:u16, child fields,
//! list length:u8%5, list children and tail length:u8%65. A child consumes
//! number:u16, bool:u8, title tokens:u8%9, tokens:u8, body length:u8%65, bytes.
//! Missing operand bytes are zero. The independent parser eagerly validates all
//! selected fields; production opening remains lazy and is fully visited here.
use crate::input::Input;
use cdk_rsx_tripwire::{Error, Message, SliceSource, Source, SourceWindow, message};
use std::{alloc::Global, cell::RefCell, ops::Range};

#[message]
pub struct Entry {
    number: u32,
    ready: bool,
    title: Text<32>,
    body: Bytes<64>,
}
#[message]
pub struct Envelope {
    sequence: u64,
    child: Nested<Entry>,
    items: List<Entry, 4>,
    tail: Bytes<64>,
}

#[derive(Debug, PartialEq)]
struct Item {
    number: u32,
    ready: bool,
    title: String,
    body: Vec<u8>,
}
#[derive(Debug, PartialEq)]
struct Model {
    sequence: u64,
    child: Item,
    items: Vec<Item>,
    tail: Vec<u8>,
}

fn u32_at(bytes: &[u8], at: usize) -> Option<usize> {
    Some(u32::from_le_bytes(bytes.get(at..at + 4)?.try_into().ok()?) as usize)
}
fn parse_item(bytes: &[u8]) -> Option<Item> {
    let number = u32_at(bytes, 0)? as u32;
    let ready = match bytes.get(4)? {
        0 => false,
        1 => true,
        _ => return None,
    };
    let title_len = u32_at(bytes, 5)?;
    let payload = bytes.get(9..)?;
    if title_len > 32 || title_len > payload.len() || payload.len() - title_len > 64 {
        return None;
    }
    Some(Item {
        number,
        ready,
        title: std::str::from_utf8(&payload[..title_len]).ok()?.into(),
        body: payload[title_len..].to_vec(),
    })
}
fn parse(bytes: &[u8]) -> Option<Model> {
    let sequence = u64::from_le_bytes(bytes.get(..8)?.try_into().ok()?);
    let first = u32_at(bytes, 8)?;
    let second = u32_at(bytes, 12)?;
    let payload = bytes.get(16..)?;
    if first > second || second > payload.len() || payload.len() - second > 64 {
        return None;
    }
    let child = parse_item(payload.get(..first)?)?;
    let list = payload.get(first..second)?;
    let count = u32_at(list, 0)?;
    if count > 4 {
        return None;
    }
    let header = 4 + count.saturating_sub(1) * 4;
    let body = list.get(header..)?;
    if count == 0 && !body.is_empty() {
        return None;
    }
    let mut items = Vec::new();
    let mut start = 0;
    for i in 0..count {
        let end = if i + 1 == count {
            body.len()
        } else {
            u32_at(list, 4 + i * 4)?
        };
        items.push(parse_item(body.get(start..end)?)?);
        start = end;
    }
    Some(Model {
        sequence,
        child,
        items,
        tail: payload[second..].to_vec(),
    })
}

struct Observed<'a> {
    bytes: &'a [u8],
    allowed: Range<usize>,
    reads: RefCell<Vec<Range<usize>>>,
}
impl Source for Observed<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }
    fn copy_range(&self, at: usize, out: &mut [u8]) -> Result<(), Error> {
        let end = at.checked_add(out.len()).ok_or(Error::Bounds)?;
        assert!(
            at >= self.allowed.start && end <= self.allowed.end,
            "copy escaped the selected window"
        );
        out.copy_from_slice(self.bytes.get(at..end).ok_or(Error::Bounds)?);
        self.reads.borrow_mut().push(at..end);
        Ok(())
    }
    fn borrow_range(&self, at: usize, len: usize) -> Option<&[u8]> {
        let end = at.checked_add(len)?;
        assert!(
            at >= self.allowed.start && end <= self.allowed.end,
            "borrow escaped the selected window"
        );
        self.bytes.get(at..end)
    }
}

fn item(view: Entry<'_>) -> Result<Item, Error> {
    let mut text = [0; 32];
    let title = view.title()?.read_into(&mut text)?.to_owned();
    let body = view.body()?.read_in(Global)?;
    Ok(Item {
        number: view.number(),
        ready: view.ready()?,
        title,
        body,
    })
}
fn materialize(view: Envelope<'_>) -> Result<Model, Error> {
    let child = item(view.child()?)?;
    let list = view.items()?;
    let mut items = Vec::new();
    for next in list.iter() {
        items.push(item(next?)?);
    }
    assert!(list.get(list.len())?.is_none());
    let tail_view = view.tail()?;
    let tail = tail_view.read_in(Global)?;
    let mut scratch = [0; 64];
    assert!(
        tail_view
            .slice(tail.len()..tail.len())?
            .read_into(&mut scratch)?
            .is_empty()
    );
    assert!(tail_view.slice(0..tail.len() + 1).is_err());
    Ok(Model {
        sequence: view.sequence(),
        child,
        items,
        tail,
    })
}
fn check(bytes: &[u8]) {
    let expected = parse(bytes);
    let mut image = vec![0xa5; 7];
    image.extend_from_slice(bytes);
    image.extend_from_slice(&[0x5a; 11]);
    let source = Observed {
        bytes: &image,
        allowed: 7..7 + bytes.len(),
        reads: RefCell::new(Vec::new()),
    };
    let window = SourceWindow::new(&source, source.allowed.clone()).unwrap();
    let actual = Envelope::open_window(window, Envelope::MAX_ENCODED_LEN).and_then(|view| {
        // Opening copies only the compiled fixed area, never child payloads.
        assert_eq!(
            source.reads.borrow().as_slice(),
            &[7..7 + Envelope::FIXED_LEN]
        );
        materialize(view)
    });
    assert_eq!(
        actual.as_ref().ok(),
        expected.as_ref(),
        "observed source differs from eager parser: {actual:?}"
    );
    // SliceSource uses the optimized direct initialization path in read_in;
    // the observed custom Source above exercises the initialized fallback.
    let direct = SliceSource::new(&image);
    let direct_window = SourceWindow::new(&direct, source.allowed.clone()).unwrap();
    let result =
        Envelope::open_window(direct_window, Envelope::MAX_ENCODED_LEN).and_then(materialize);
    assert_eq!(
        result.as_ref().ok(),
        expected.as_ref(),
        "direct source differs from eager parser: {result:?}"
    );
    assert!(window.slice(bytes.len()..bytes.len()).is_ok());
    assert!(window.slice(0..bytes.len() + 1).is_err());
    assert!(window.slice(usize::MAX..usize::MAX).is_err());
}

fn generated_item(input: &mut Input<'_>) -> Item {
    let number = input.word() as u32;
    let ready = input.byte() & 1 != 0;
    let mut title = String::new();
    for _ in 0..input.byte() % 9 {
        title.push_str(["a", "é", "🦀", "\0"][input.byte() as usize % 4]);
    }
    let body = (0..input.byte() % 65).map(|_| input.byte()).collect();
    Item {
        number,
        ready,
        title,
        body,
    }
}
fn item_bytes(value: &Item) -> Vec<u8> {
    let mut bytes = value.number.to_le_bytes().to_vec();
    bytes.push(value.ready as u8);
    bytes.extend_from_slice(&(value.title.len() as u32).to_le_bytes());
    bytes.extend_from_slice(value.title.as_bytes());
    bytes.extend_from_slice(&value.body);
    bytes
}
fn args(value: &Item) -> EntryArgs<'_> {
    EntryArgs {
        number: value.number,
        ready: value.ready,
        title: &value.title,
        body: &value.body,
    }
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let sequence = input.word() as u64;
    let child = generated_item(&mut input);
    let items: Vec<_> = (0..input.byte() % 5)
        .map(|_| generated_item(&mut input))
        .collect();
    let tail: Vec<_> = (0..input.byte() % 65).map(|_| input.byte()).collect();
    let item_args: Vec<_> = items.iter().map(args).collect();
    let value = EnvelopeArgs {
        sequence,
        child: args(&child),
        items: &item_args,
        tail: &tail,
    };
    let encoded = value.encode().unwrap();
    let child_bytes = item_bytes(&child);
    let mut list = (items.len() as u32).to_le_bytes().to_vec();
    let mut payload = Vec::new();
    for (i, item) in items.iter().enumerate() {
        payload.extend_from_slice(&item_bytes(item));
        if i + 1 != items.len() {
            list.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        }
    }
    list.extend_from_slice(&payload);
    let mut expected = sequence.to_le_bytes().to_vec();
    expected.extend_from_slice(&(child_bytes.len() as u32).to_le_bytes());
    expected.extend_from_slice(&((child_bytes.len() + list.len()) as u32).to_le_bytes());
    expected.extend_from_slice(&child_bytes);
    expected.extend_from_slice(&list);
    expected.extend_from_slice(&tail);
    assert_eq!(encoded, expected);
    let mut destination = vec![0xa5; encoded.len() + 17];
    assert_eq!(value.encode_into(&mut destination).unwrap(), encoded);
    assert!(destination[encoded.len()..].iter().all(|&b| b == 0xa5));
    assert_eq!(
        parse(&encoded),
        Some(Model {
            sequence,
            child,
            items,
            tail
        })
    );
    check(&encoded);
    check(&data[..data.len().min(768)]);
    let mut mutated = encoded;
    for chunk in data.chunks(3).take(12) {
        let at = chunk[0] as usize % mutated.len();
        mutated[at] ^= *chunk.get(1).unwrap_or(&0xff);
    }
    check(&mutated);
}
