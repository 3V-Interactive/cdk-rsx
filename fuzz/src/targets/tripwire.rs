//! Lazy requests, nested lists and exact source windows against a plain parser.
//!
//! Every input generates a bounded valid envelope, then also tests raw input and
//! mutations of that valid frame. Header selects sequence:u16, child fields,
//! list length:u8%5, list children and tail length:u8%65. A child consumes
//! number:u16, bool:u8, title tokens:u8%9, tokens:u8, body length:u8%65, bytes.
//! Missing operand bytes are zero. The independent parser eagerly validates all
//! selected fields; production opening remains lazy and is fully visited here.
//! Further structured frames aim every directory word at its boundaries, because
//! random mutation rarely forms a nearly valid directory. Each frame also checks
//! ranged reads, chunked reads, child windows, tight byte limits and Sources that
//! fail or return a foreign initialized span.
use crate::input::Input;
use cdk_rsx_tripwire::{Error, Message, SliceSource, Source, SourceWindow, message};
use std::{alloc::Global, cell::{Cell, RefCell}, mem::MaybeUninit, ops::Range};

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

/// Interesting values for one directory word in a frame of `len` bytes.
fn boundary(choice: u8, valid: u32, len: usize) -> u32 {
    let len = len as u32;
    match choice % 12 {
        0 => valid,
        1 => valid.wrapping_add(1),
        2 => valid.wrapping_sub(1),
        3 => 0,
        4 => 1,
        5 => len,
        6 => len.wrapping_sub(1),
        7 => len.wrapping_add(1),
        8 => len.wrapping_sub(16),
        9 => u32::MAX,
        10 => u32::MAX - 15,
        _ => 1 << 31,
    }
}
/// Rewrite the top directory, child title length, list count and list offsets.
fn hostile(valid: &[u8], input: &mut Input<'_>) -> Vec<u8> {
    let mut bytes = valid.to_vec();
    let len = bytes.len();
    let first = u32_at(&bytes, 8).unwrap_or(0);
    let words = [8, 12, 16 + 5, 16 + first, 16 + first + 4, 16 + first + 8, 16 + first + 12];
    for at in words {
        let choice = input.byte();
        if let Some(slot) = bytes.get_mut(at..at + 4) {
            let valid = u32::from_le_bytes((&*slot).try_into().unwrap());
            slot.copy_from_slice(&boundary(choice, valid, len).to_le_bytes());
        }
    }
    bytes.truncate(len - (input.byte() as usize % 4).min(len));
    bytes
}
/// A Source implementation may be wrong. Faults must surface as errors.
struct Faulty<'a> {
    bytes: &'a [u8],
    copies_left: Cell<usize>,
    lie: u8,
}
impl Source for Faulty<'_> {
    fn len(&self) -> usize {
        self.bytes.len()
    }
    fn copy_range(&self, at: usize, out: &mut [u8]) -> Result<(), Error> {
        let left = self.copies_left.get();
        if left == 0 {
            return Err(Error::Source);
        }
        self.copies_left.set(left - 1);
        let end = at.checked_add(out.len()).ok_or(Error::Bounds)?;
        out.copy_from_slice(self.bytes.get(at..end).ok_or(Error::Bounds)?);
        Ok(())
    }
    fn copy_range_uninit<'d>(
        &self,
        at: usize,
        out: &'d mut [MaybeUninit<u8>],
    ) -> Result<&'d mut [u8], Error> {
        for byte in out.iter_mut() {
            byte.write(0);
        }
        // SAFETY: every element was initialized above.
        let initialized = unsafe { out.assume_init_mut() };
        self.copy_range(at, initialized)?;
        // A wrong but safe implementation: a short initialized span.
        if self.lie & 1 != 0 && !initialized.is_empty() {
            let len = initialized.len() - 1;
            return Ok(&mut initialized[..len]);
        }
        Ok(initialized)
    }
    fn borrow_range(&self, at: usize, len: usize) -> Option<&[u8]> {
        // A short borrow must never be returned as the selected field.
        let end = at.checked_add(len)?;
        if self.lie & 2 != 0 && len != 0 {
            return self.bytes.get(at..end - 1);
        }
        self.bytes.get(at..end)
    }
}
/// Compare every read path over one selected field with its known bytes.
fn views(view: Envelope<'_>, expected: &Model, a: usize, b: usize) {
    let Ok(tail) = view.tail() else {
        panic!("admitted frame refused its tail");
    };
    assert_eq!(tail.len(), expected.tail.len());
    assert_eq!(tail.is_empty(), expected.tail.is_empty());
    let len = tail.len();
    let (start, end) = (a % (len + 1), b % (len + 1));
    let mut buffer = [0; 64];
    match tail.read_range_into(start..end, &mut buffer) {
        Ok(out) => assert_eq!(out, &expected.tail[start..end]),
        Err(error) => {
            assert!(start > end, "valid range refused: {error:?}");
            assert_eq!(error, Error::Bounds);
        }
    }
    assert_eq!(tail.read_range_into(0..len + 1, &mut buffer).err(), Some(Error::Bounds));
    if len != 0 {
        assert_eq!(
            tail.read_range_into(0..len, &mut buffer[..len - 1]).err(),
            Some(Error::BufferTooSmall)
        );
    }
    let mut chunk = vec![0; 1 + a % 7];
    let mut rebuilt = Vec::new();
    loop {
        let out = tail.read_chunk_into(rebuilt.len(), &mut chunk).unwrap();
        if out.is_empty() {
            break;
        }
        rebuilt.extend_from_slice(out);
    }
    assert_eq!(rebuilt, expected.tail);
    assert_eq!(tail.read_chunk_into(len + 1, &mut chunk).err(), Some(Error::Bounds));
    if let Some(borrowed) = tail.as_slice() {
        assert_eq!(borrowed, expected.tail);
    }
    // A selected field can carry a nested frame on the same original source.
    let child = Entry::open_window(tail.window(), Entry::MAX_ENCODED_LEN).and_then(item);
    assert_eq!(child.as_ref().ok(), parse_item(&expected.tail).as_ref());
}
fn check_limits(bytes: &[u8], cut: usize) {
    let max = cut % (bytes.len() + 1);
    let source = SliceSource::new(bytes);
    let limited = Envelope::open_window(SourceWindow::from_source(&source), max);
    if bytes.len() > max {
        assert_eq!(limited.err(), Some(Error::Limit), "frame above its byte limit");
    }
    let run = Envelope::with_slice(bytes, max, |_| ());
    if bytes.len() > max {
        assert_eq!(run, Err(Error::Limit));
    }
    if parse(bytes).is_none() {
        // Eager admission may accept lazily checked frames, but a frame the
        // parser accepts must also open at exactly its own length.
        return;
    }
    assert!(Envelope::with_slice(bytes, bytes.len(), |_| ()).is_ok());
}
fn check_faults(bytes: &[u8], copies: usize, lie: u8) {
    let expected = parse(bytes);
    let source = Faulty {
        bytes,
        copies_left: Cell::new(copies),
        lie,
    };
    let window = SourceWindow::from_source(&source);
    let result = Envelope::open_window(window, Envelope::MAX_ENCODED_LEN).and_then(materialize);
    if let Ok(model) = &result {
        // Success after a fault or lie is allowed only with exactly correct data.
        assert_eq!(Some(model), expected.as_ref(), "fault produced wrong data");
    }
    if let Ok(view) = Envelope::open_window(window, Envelope::MAX_ENCODED_LEN) {
        if let Ok(tail) = view.tail() {
            if lie & 1 != 0 && !tail.is_empty() {
                // Owned reads publish only an exact initialized span.
                assert!(tail.read_in(Global).is_err(), "short span was published");
            }
            if lie & 2 != 0 && !tail.is_empty() {
                assert!(tail.as_slice().is_none(), "short borrow was returned");
            }
        }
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
    let valid = encoded.clone();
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
    let parsed = parse(&valid).unwrap();
    let (a, b) = (input.word() as usize, input.word() as usize);
    Envelope::with_slice(&valid, valid.len(), |view| views(view, &parsed, a, b)).unwrap();
    check_limits(&valid, input.word() as usize);
    check_limits(&mutated, input.word() as usize);
    // Exhaustive single-word sweep: a frame valid except for one directory word is
    // what random mutation rarely forms, and where a missing limit would show.
    let first = u32_at(&valid, 8).unwrap_or(0);
    for at in [8, 12, 16 + 5, 16 + first, 16 + first + 4, 16 + first + 8, 16 + first + 12] {
        if at + 4 <= valid.len() {
            let original = u32::from_le_bytes(valid[at..at + 4].try_into().unwrap());
            let mut swept = valid.clone();
            for choice in 1..12 {
                let word = boundary(choice, original, valid.len());
                swept[at..at + 4].copy_from_slice(&word.to_le_bytes());
                check(&swept);
            }
        }
    }
    let frame = hostile(&valid, &mut input);
    check(&frame);
    check_limits(&frame, input.word() as usize);
    let control = input.byte();
    check_faults(&frame, (control >> 2) as usize % 16, control & 3);
    check_faults(&valid, (control >> 2) as usize % 16, control & 3);
    check_faults(&valid, usize::MAX, control & 3);
}
