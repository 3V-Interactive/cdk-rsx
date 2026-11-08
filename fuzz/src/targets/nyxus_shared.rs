//! Nyxus SharedSlice, SharedBytes, SharedText, append builder, String, Rc and Vec.
//!
//! The unsafe tail allocation, reference counts and range checks run against byte
//! and owner models. Fixed operations (op,a,b,c), op modulo16:
//! 0 owner via a constructor chosen by c; 1 clone owner; 2 drop owner; 3 span from an
//! owner; 4 subspan including invalid ranges; 5 drop span; 6 new builder; 7 append;
//! 8 drop builder, leaving its spans; 9 SharedText from a span (invalid UTF-8 too);
//! 10 text subslice including split code points; 11 drop text; 12 typed owner with
//! destructor ledger; 13 clone or drop typed owner; 14 String edits against std;
//! 15 Rc and Weak against expected counts; 16 retained Vec, Map, Set, Queue and Box of
//! destructor-counted tokens through split_off, into_boxed_slice and replacement, plus
//! Rc make_mut and try_unwrap. Ordering and hashing must match the bytes.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_collections::nyxus::{
    Box as NBox, Map as NMap, Queue as NQueue, Rc, Set as NSet, SharedBytes, SharedBytesBuilder,
    SharedSlice, SharedText, String as NString, Vec as NVec, Weak,
};
use cdk_rsx_engine_nyxus::NyxusData;
use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet, VecDeque},
    hash::{DefaultHasher, Hash, Hasher},
    mem::MaybeUninit,
};

thread_local! { static LIVE: RefCell<Vec<i64>> = const { RefCell::new(Vec::new()) }; }
#[derive(NyxusData)]
struct Token {
    serial: u64,
}
impl Token {
    fn new() -> Self {
        LIVE.with(|l| {
            let mut l = l.borrow_mut();
            l.push(1);
            Self { serial: l.len() as u64 - 1 }
        })
    }
}
impl Clone for Token {
    fn clone(&self) -> Self {
        Self::new()
    }
}
impl Drop for Token {
    fn drop(&mut self) {
        LIVE.with(|l| l.borrow_mut()[self.serial as usize] -= 1);
    }
}
fn hash_of<T: Hash + ?Sized>(value: &T) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}
fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len).map(|i| seed.wrapping_add((i as u8).wrapping_mul(31))).collect()
}
struct Span {
    bytes: SharedBytes,
    allocation: usize,
    range: std::ops::Range<usize>,
}
struct Text {
    text: SharedText,
    allocation: usize,
    range: std::ops::Range<usize>,
}
/// Retained containers of tokens beside std models of their serial numbers.
#[derive(Default)]
struct Containers {
    vec: NVec<Token>,
    mvec: Vec<u64>,
    map: NMap<u64, Token>,
    mmap: BTreeMap<u64, u64>,
    set: NSet<u64>,
    mset: BTreeSet<u64>,
    queue: NQueue<Token>,
    mqueue: VecDeque<u64>,
    boxed: Option<NBox<Token>>,
    mboxed: Option<u64>,
}
impl Containers {
    fn check(&self) {
        assert_eq!(self.vec.iter().map(|t| t.serial).collect::<Vec<_>>(), self.mvec);
        assert_eq!(self.map.iter().map(|(k, t)| (*k, t.serial)).collect::<BTreeMap<_, _>>(), self.mmap);
        assert_eq!(self.set.iter().copied().collect::<BTreeSet<_>>(), self.mset);
        assert_eq!(self.queue.iter().map(|t| t.serial).collect::<VecDeque<_>>(), self.mqueue);
        assert_eq!(self.boxed.as_ref().map(|t| t.serial), self.mboxed);
    }
    fn step(&mut self, a: u8, b: u8, c: u8) {
        match a % 9 {
            0 => {
                let token = Token::new();
                let at = b as usize % (self.mvec.len() + 1);
                self.mvec.insert(at, token.serial);
                self.vec.insert(at, token);
            }
            1 => {
                let at = b as usize % (self.mvec.len() + 1);
                let tail = self.vec.split_off(at);
                let mtail = self.mvec.split_off(at);
                assert_eq!(tail.iter().map(|t| t.serial).collect::<Vec<_>>(), mtail);
                if c & 1 == 0 {
                    let boxed = tail.into_boxed_slice();
                    assert_eq!(boxed.len(), mtail.len());
                } else {
                    self.vec.extend(tail);
                    self.mvec.extend(mtail);
                }
            }
            2 => {
                let token = Token::new();
                self.mmap.insert(b as u64, token.serial);
                self.map.insert(b as u64, token);
            }
            3 => {
                let tail = self.map.split_off(&(b as u64));
                let mtail = self.mmap.split_off(&(b as u64));
                assert_eq!(tail.iter().map(|(k, t)| (*k, t.serial)).collect::<BTreeMap<_, _>>(), mtail);
                if c & 1 != 0 {
                    self.map.extend(tail);
                    self.mmap.extend(mtail);
                }
            }
            4 => {
                assert_eq!(self.set.insert(b as u64), self.mset.insert(b as u64));
                let tail = self.set.split_off(&(c as u64));
                let mtail = self.mset.split_off(&(c as u64));
                assert_eq!(tail.iter().copied().collect::<BTreeSet<_>>(), mtail);
            }
            5 => {
                let token = Token::new();
                if c & 1 == 0 {
                    self.mqueue.push_back(token.serial);
                    self.queue.push_back(token);
                } else {
                    self.mqueue.push_front(token.serial);
                    self.queue.push_front(token);
                }
            }
            6 => {
                let at = b as usize % (self.mqueue.len() + 1);
                let tail = self.queue.split_off(at);
                let mtail = self.mqueue.split_off(at);
                assert_eq!(tail.iter().map(|t| t.serial).collect::<VecDeque<_>>(), mtail);
                if c & 1 != 0 {
                    self.queue.extend(tail);
                    self.mqueue.extend(mtail);
                }
            }
            7 => {
                if let Some(old) = self.boxed.take() {
                    if c & 1 == 0 {
                        assert_eq!(Some(old.into_inner().serial), self.mboxed);
                    } else {
                        drop(old);
                    }
                    self.mboxed = None;
                } else {
                    let token = Token::new();
                    self.mboxed = Some(token.serial);
                    self.boxed = Some(NBox::new(token));
                }
            }
            _ => {
                let mut first = Rc::try_new(b as u64).unwrap();
                let second = first.clone();
                assert_eq!(Rc::strong_count(&first), 2);
                // Copy-on-write leaves the other owner untouched.
                *Rc::make_mut(&mut first) = c as u64;
                assert_eq!((*first, *second), (c as u64, b as u64));
                assert!(!Rc::ptr_eq(&first, &second));
                let weak = Rc::downgrade(&second);
                assert_eq!(Rc::weak_count(&second), 1);
                let retained = second.clone();
                let second = Rc::try_unwrap(second).expect_err("shared Rc unwrapped");
                drop(retained);
                assert_eq!(Rc::try_unwrap(second).ok(), Some(b as u64));
                assert!(weak.upgrade().is_none());
                assert_eq!(*first, c as u64);
            }
        }
        self.check();
    }
}
#[derive(Default)]
struct State {
    contents: Vec<Vec<u8>>,
    owners: Vec<(SharedSlice<u8>, usize)>,
    spans: Vec<Span>,
    texts: Vec<Text>,
    builder: Option<(SharedBytesBuilder, usize)>,
}
impl State {
    fn count(&self, allocation: usize) -> usize {
        self.owners.iter().filter(|o| o.1 == allocation).count()
            + self.spans.iter().filter(|s| s.allocation == allocation).count()
            + self.texts.iter().filter(|t| t.allocation == allocation).count()
            + self.builder.as_ref().filter(|b| b.1 == allocation).map_or(0, |_| 1)
    }
    fn check(&self) {
        for (owner, allocation) in &self.owners {
            assert_eq!(owner.as_slice(), self.contents[*allocation]);
            assert_eq!(SharedSlice::strong_count(owner), self.count(*allocation));
            assert_eq!(hash_of(owner), hash_of(self.contents[*allocation].as_slice()));
        }
        for span in &self.spans {
            let want = &self.contents[span.allocation][span.range.clone()];
            assert_eq!(span.bytes.as_slice(), want);
            assert_eq!(span.bytes.len(), want.len());
            assert_eq!(SharedBytes::strong_count(&span.bytes), self.count(span.allocation));
            assert_eq!(hash_of(&span.bytes), hash_of(want));
        }
        for text in &self.texts {
            let want = &self.contents[text.allocation][text.range.clone()];
            assert_eq!(text.text.as_bytes(), want);
            assert_eq!(hash_of(&text.text), hash_of(std::str::from_utf8(want).unwrap()));
        }
        for pair in self.spans.windows(2) {
            assert_eq!(pair[0].bytes.cmp(&pair[1].bytes), pair[0].bytes.as_slice().cmp(pair[1].bytes.as_slice()));
            assert_eq!(
                SharedBytes::shares_owner(&pair[0].bytes, &pair[1].bytes),
                pair[0].allocation == pair[1].allocation
            );
        }
    }
}
const TEXT: &[&str] = &["a", "é", "🦀", "\0", "ß"];
pub fn run(data: &[u8]) {
    LIVE.with(|l| l.borrow_mut().clear());
    let mut input = Input::new(data);
    let mut s = State::default();
    let mut typed: Vec<(SharedSlice<Token>, usize)> = Vec::new();
    let mut lengths: Vec<usize> = Vec::new();
    let mut string = NString::new();
    let mut model = String::new();
    let mut rcs: Vec<Rc<u64>> = Vec::new();
    let mut weak: Vec<(Weak<u64>, u64)> = Vec::new();
    let mut containers = Containers::default();
    for step in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        let (a, b, c) = (input.byte(), input.byte(), input.byte());
        match op % 17 {
            0 if s.contents.len() < 32 => {
                let bytes = pattern(a as usize * 3, b);
                let owner = match c % 5 {
                    0 => SharedSlice::copy_from_slice(&bytes),
                    1 => SharedSlice::from_slice(&bytes),
                    2 => SharedSlice::from_std_vec(bytes.clone()),
                    3 => SharedSlice::from_vec(bytes.iter().copied().collect::<NVec<u8>>()),
                    _ => SharedSlice::from_reader(bytes.len(), |out: &mut [MaybeUninit<u8>]| {
                        out.write_copy_of_slice(&bytes)
                    }),
                };
                assert_eq!(owner.len(), bytes.len());
                s.contents.push(bytes);
                s.owners.push((owner, s.contents.len() - 1));
            }
            1 if !s.owners.is_empty() => {
                let (owner, allocation) = &s.owners[a as usize % s.owners.len()];
                let (copy, allocation) = (owner.clone(), *allocation);
                assert!(SharedSlice::ptr_eq(&copy, &s.owners[a as usize % s.owners.len()].0));
                s.owners.push((copy, allocation));
            }
            2 if !s.owners.is_empty() => {
                s.owners.swap_remove(a as usize % s.owners.len());
            }
            3 if !s.owners.is_empty() => {
                let (owner, allocation) = &s.owners[a as usize % s.owners.len()];
                let allocation = *allocation;
                let len = owner.len();
                let bytes = SharedBytes::whole(owner.clone());
                assert!(SharedBytes::shares_slice(&bytes, owner));
                s.spans.push(Span { bytes, allocation, range: 0..len });
            }
            4 if !s.spans.is_empty() => {
                let i = a as usize % s.spans.len();
                let len = s.spans[i].bytes.len();
                let (start, end) = (b as usize % (len + 3), c as usize % (len + 3));
                #[allow(clippy::reversed_empty_ranges)]
                let child = s.spans[i].bytes.slice(start..end);
                if start <= end && end <= len {
                    let base = s.spans[i].range.start;
                    let allocation = s.spans[i].allocation;
                    s.spans.push(Span {
                        bytes: child.expect("valid subrange refused"),
                        allocation,
                        range: base + start..base + end,
                    });
                } else {
                    assert!(child.is_none(), "invalid subrange admitted");
                }
            }
            5 if !s.spans.is_empty() => {
                s.spans.swap_remove(a as usize % s.spans.len());
            }
            6 if s.builder.is_none() && s.contents.len() < 32 => {
                let capacity = a as usize * 7;
                let builder = SharedBytesBuilder::new(capacity);
                assert_eq!((builder.capacity(), builder.len()), (capacity, 0));
                s.contents.push(vec![0; capacity]);
                s.builder = Some((builder, s.contents.len() - 1));
            }
            7 => {
                if let Some((builder, allocation)) = &mut s.builder {
                    let allocation = *allocation;
                    let bytes: Vec<u8> = (0..a % 96)
                        .flat_map(|i| TEXT[(b as usize + i as usize) % TEXT.len()].bytes())
                        .collect();
                    let used = builder.len();
                    let span = if c & 1 == 0 {
                        builder.append_copy(&bytes)
                    } else {
                        builder.append_from_reader(bytes.len(), |out: &mut [MaybeUninit<u8>]| {
                            out.write_copy_of_slice(&bytes)
                        })
                    };
                    match span {
                        Some(span) => {
                            assert!(used + bytes.len() <= builder.capacity());
                            assert_eq!(builder.len(), used + bytes.len());
                            s.contents[allocation][used..used + bytes.len()].copy_from_slice(&bytes);
                            s.spans.push(Span { bytes: span, allocation, range: used..used + bytes.len() });
                        }
                        None => {
                            assert!(used + bytes.len() > builder.capacity());
                            assert_eq!(builder.len(), used, "refused append moved the builder");
                        }
                    }
                    assert_eq!(builder.remaining(), builder.capacity() - builder.len());
                }
            }
            8 => s.builder = None,
            9 if !s.spans.is_empty() => {
                let span = &s.spans[a as usize % s.spans.len()];
                let (allocation, range) = (span.allocation, span.range.clone());
                let valid = std::str::from_utf8(span.bytes.as_slice()).is_ok();
                match SharedText::from_utf8(span.bytes.clone()) {
                    Ok(text) => {
                        assert!(valid);
                        s.texts.push(Text { text, allocation, range });
                    }
                    Err(_) => assert!(!valid),
                }
            }
            10 if !s.texts.is_empty() => {
                let i = a as usize % s.texts.len();
                let len = s.texts[i].text.len();
                let (start, end) = (b as usize % (len + 2), c as usize % (len + 2));
                let expected = s.texts[i].text.as_str().get(start..end).map(str::to_owned);
                let child = s.texts[i].text.slice(start..end);
                assert_eq!(child.as_deref(), expected.as_deref(), "text subslice");
                if let Some(text) = child {
                    let base = s.texts[i].range.start;
                    let allocation = s.texts[i].allocation;
                    s.texts.push(Text { text, allocation, range: base + start..base + end });
                }
            }
            11 if !s.texts.is_empty() => {
                s.texts.swap_remove(a as usize % s.texts.len());
            }
            12 if lengths.len() < 16 => {
                let values: Vec<Token> = (0..a % 40).map(|_| Token::new()).collect();
                let len = values.len();
                let owner = match c % 3 {
                    0 => SharedSlice::from_std_vec(values),
                    1 => SharedSlice::from_vec(values.into_iter().collect::<NVec<Token>>()),
                    _ => SharedSlice::from_slice(&values),
                };
                assert_eq!(owner.len(), len);
                lengths.push(len);
                typed.push((owner, lengths.len() - 1));
            }
            13 if !typed.is_empty() => {
                let i = a as usize % typed.len();
                if b & 1 == 0 {
                    let copy = (typed[i].0.clone(), typed[i].1);
                    typed.push(copy);
                } else {
                    let (owner, group) = typed.swap_remove(i);
                    let others = typed.iter().filter(|t| t.1 == group).count();
                    assert_eq!(SharedSlice::strong_count(&owner), others + 1);
                    if others == 0 {
                        let serials: Vec<u64> = owner.iter().map(|t| t.serial).collect();
                        drop(owner);
                        LIVE.with(|l| {
                            for serial in serials {
                                assert_eq!(l.borrow()[serial as usize], 0, "tail element not destroyed once");
                            }
                        });
                    } else {
                        assert!(owner.iter().all(|t| LIVE.with(|l| l.borrow()[t.serial as usize] == 1)));
                    }
                }
            }
            14 => {
                match a % 7 {
                    0 => {
                        let piece = TEXT[b as usize % TEXT.len()];
                        string.push_str(piece);
                        model.push_str(piece);
                    }
                    1 => {
                        let ch = char::from_u32(b as u32 * 977).unwrap_or('x');
                        string.push(ch);
                        model.push(ch);
                    }
                    2 => assert_eq!(string.pop(), model.pop()),
                    3 => {
                        let at = b as usize % (model.len() + 1);
                        if model.is_char_boundary(at) {
                            string.truncate(at);
                            model.truncate(at);
                        }
                    }
                    4 => {
                        string.reserve(b as usize);
                        assert!(string.capacity() >= model.len() + b as usize);
                    }
                    5 => string.shrink_to_fit(),
                    _ => {
                        string = NString::from_utf8(std::mem::take(&mut string).into_bytes()).unwrap();
                        let bad = NVec::from([0xc3u8, c | 0x80 & 0x3f]);
                        let valid = std::str::from_utf8(&bad).is_ok();
                        assert_eq!(NString::from_utf8(bad).is_ok(), valid);
                    }
                }
                assert_eq!(string.as_str(), model);
                assert_eq!(hash_of(&string), hash_of(model.as_str()));
            }
            15 => match a % 4 {
                0 if rcs.len() < 16 => {
                    let rc = Rc::new(b as u64);
                    weak.push((Rc::downgrade(&rc), b as u64));
                    rcs.push(rc);
                }
                1 if !rcs.is_empty() => {
                    let copy = rcs[b as usize % rcs.len()].clone();
                    rcs.push(copy);
                }
                2 if !rcs.is_empty() => {
                    rcs.swap_remove(b as usize % rcs.len());
                }
                _ => {
                    for (w, value) in &weak {
                        let strong = rcs.iter().filter(|r| w.upgrade().is_some_and(|u| Rc::ptr_eq(&u, r))).count();
                        assert_eq!(w.strong_count(), strong);
                        match w.upgrade() {
                            Some(alive) => assert_eq!(*alive, *value),
                            None => assert_eq!(strong, 0, "weak outlived its strong owner"),
                        }
                    }
                }
            },
            16 => containers.step(a, b, c),
            _ => {}
        }
        if crate::full_check(step) {
            s.check();
        }
    }
    s.check();
    drop(s);
    drop(typed);
    containers.check();
    drop(containers);
    LIVE.with(|l| assert!(l.borrow().iter().all(|n| *n == 0), "typed tail leaked or double dropped"));
}
