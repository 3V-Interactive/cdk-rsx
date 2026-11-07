//! Public Nyxus Allocator histories, with exact live layouts and initialized bytes.
//!
//! Every opcode is modulo12. Operands are always consumed; selectors use current
//! vector order. 0/1 allocate(size-tag,alignment-tag,fill:u8), with 1 zeroed;
//! 2/3 grow(handle:u16,size-tag,alignment-tag,fill:u8), with 3 zeroed;
//! 4 shrink(same operands); 5 free(handle:u16); 6 rewrite(handle:u16,fill:u8);
//! 7 Vec push(value:u16); 8 Vec remove(index:u16,mode:u8: pop/remove/truncate);
//! 9 Box replace(value:u16,mode:u8: bit0=drop); 10 Vec reserve/shrink(amount:u8);
//! 11 impossible-grow(handle:u16). Tags select SIZES and powers-of-two alignment.
//! All unsafe calls use the precise live allocation/layout; no stale pointer is
//! dereferenced. Zero-size dangling results are checked but never dereferenced.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_engine_nyxus::{Nyxus, contains};
use core::{alloc::Layout, ptr::NonNull};
use std::{alloc::Allocator, cell::RefCell, rc::Rc};

const MAX_LIVE: usize = 12;
const SIZES: &[usize] = &[
    0, 1, 7, 9, 16, 17, 31, 32, 33, 63, 73, 127, 255, 256, 511, 1025, 4097, 16385,
];

struct Live {
    pointer: NonNull<u8>,
    layout: Layout,
    bytes: Vec<u8>,
}
impl Drop for Live {
    fn drop(&mut self) {
        // SAFETY: this move-only record owns exactly this live pointer/layout.
        unsafe { Nyxus.deallocate(self.pointer, self.layout) };
    }
}

struct Ticket {
    id: usize,
    value: u16,
    drops: Rc<RefCell<Vec<u8>>>,
}
impl Drop for Ticket {
    fn drop(&mut self) {
        self.drops.borrow_mut()[self.id] += 1;
    }
}
fn ticket(value: u16, drops: &Rc<RefCell<Vec<u8>>>) -> Ticket {
    let id = drops.borrow().len();
    drops.borrow_mut().push(0);
    Ticket {
        id,
        value,
        drops: drops.clone(),
    }
}
fn pattern(len: usize, seed: u8) -> Vec<u8> {
    (0..len)
        .map(|i| seed.wrapping_add((i as u8).wrapping_mul(37)))
        .collect()
}
fn selected(raw: u16, len: usize) -> Option<usize> {
    (len != 0).then(|| raw as usize % len)
}
fn layout(input: &mut Input<'_>) -> Layout {
    Layout::from_size_align(
        SIZES[input.byte() as usize % SIZES.len()],
        1 << (input.byte() % 19),
    )
    .unwrap()
}
fn assert_bytes(pointer: NonNull<u8>, expected: &[u8]) {
    // SAFETY: callers supply exact initialized live bytes. The temporary slice
    // cannot escape this function or remain live across an allocator operation.
    let actual = unsafe { core::slice::from_raw_parts(pointer.as_ptr(), expected.len()) };
    assert_eq!(actual, expected);
}
fn assert_zero(pointer: NonNull<u8>, len: usize) {
    // SAFETY: allocate_zeroed/grow_zeroed initialize this entire live range.
    let actual = unsafe { core::slice::from_raw_parts(pointer.as_ptr(), len) };
    assert!(actual.iter().all(|&v| v == 0));
}
fn check(
    live: &[Live],
    retained: &Vec<Ticket, Nyxus>,
    model: &[(usize, u16)],
    boxed: &Option<Box<Ticket, Nyxus>>,
    box_model: Option<(usize, u16)>,
    drops: &Rc<RefCell<Vec<u8>>>,
) {
    for (i, row) in live.iter().enumerate() {
        assert_eq!(row.pointer.addr().get() % row.layout.align(), 0);
        assert_bytes(row.pointer, &row.bytes);
        if !row.bytes.is_empty() {
            let start = row.pointer.addr().get();
            let end = start.checked_add(row.bytes.len()).unwrap();
            assert!(contains(start..end)); // Domain membership, not a liveness oracle.
            for other in &live[..i] {
                if !other.bytes.is_empty() {
                    let other_start = other.pointer.addr().get();
                    assert!(end <= other_start || other_start + other.bytes.len() <= start);
                }
            }
        }
    }
    assert_eq!(retained.len(), model.len());
    for (value, expected) in retained.iter().zip(model) {
        assert_eq!((value.id, value.value), *expected);
    }
    assert_eq!(boxed.as_ref().map(|v| (v.id, v.value)), box_model);
    let counts = drops.borrow();
    for (id, &count) in counts.iter().enumerate() {
        let is_live = model.iter().any(|v| v.0 == id) || box_model.is_some_and(|v| v.0 == id);
        assert_eq!(count, u8::from(!is_live), "owning value drop ledger");
    }
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let mut live: Vec<Live> = Vec::new();
    let drops = Rc::new(RefCell::new(Vec::new()));
    let mut retained = Vec::new_in(Nyxus);
    let mut model = Vec::new();
    let mut boxed: Option<Box<Ticket, Nyxus>> = None;
    let mut box_model = None;
    for _ in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        match op % 12 {
            0 | 1 => {
                let layout = layout(&mut input);
                let fill = input.byte();
                if live.len() < MAX_LIVE {
                    let block = if op % 12 == 1 {
                        Nyxus.allocate_zeroed(layout)
                    } else {
                        Nyxus.allocate(layout)
                    }
                    .unwrap();
                    assert_eq!(block.len(), layout.size());
                    let pointer = block.cast::<u8>();
                    if op % 12 == 1 {
                        assert_zero(pointer, layout.size());
                    }
                    let expected = pattern(layout.size(), fill);
                    // SAFETY: exclusive newly allocated storage of exactly this size.
                    unsafe {
                        pointer
                            .as_ptr()
                            .copy_from_nonoverlapping(expected.as_ptr(), expected.len())
                    };
                    live.push(Live {
                        pointer,
                        layout,
                        bytes: expected,
                    });
                }
            }
            2 | 3 | 4 => {
                let raw = input.word();
                let requested = layout(&mut input);
                let fill = input.byte();
                if let Some(i) = selected(raw, live.len()) {
                    let row = &mut live[i];
                    let size = if op % 12 == 4 {
                        requested.size().min(row.layout.size())
                    } else {
                        requested.size().max(row.layout.size())
                    };
                    let new = Layout::from_size_align(size, requested.align()).unwrap();
                    // SAFETY: exact live allocation and layout; direction preconditions above.
                    let result = unsafe {
                        match op % 12 {
                            2 => Nyxus.grow(row.pointer, row.layout, new),
                            3 => Nyxus.grow_zeroed(row.pointer, row.layout, new),
                            _ => Nyxus.shrink(row.pointer, row.layout, new),
                        }
                    };
                    if let Ok(block) = result {
                        let pointer = block.cast::<u8>();
                        // Publish new physical ownership before an assertion can
                        // unwind: a successful move has retired the old pointer.
                        row.pointer = pointer;
                        row.layout = new;
                        assert_eq!(block.len(), size);
                        let kept = size.min(row.bytes.len());
                        assert_bytes(pointer, &row.bytes[..kept]);
                        if size > row.bytes.len() {
                            if op % 12 == 3 {
                                // SAFETY: grow_zeroed initializes every newly exposed byte.
                                let tail = unsafe { pointer.as_ptr().add(row.bytes.len()) };
                                assert_zero(NonNull::new(tail).unwrap(), size - row.bytes.len());
                            }
                            let tail = pattern(size - row.bytes.len(), fill);
                            // SAFETY: initialize growth before any ordinary-grow tail read.
                            unsafe {
                                pointer
                                    .as_ptr()
                                    .add(row.bytes.len())
                                    .copy_from_nonoverlapping(tail.as_ptr(), tail.len())
                            };
                            row.bytes.extend(tail);
                        } else {
                            row.bytes.truncate(size);
                        }
                    } // An allocation refusal keeps the old record and bytes live.
                }
            }
            5 => {
                let raw = input.word();
                if let Some(i) = selected(raw, live.len()) {
                    drop(live.remove(i));
                }
            }
            6 => {
                let raw = input.word();
                let fill = input.byte();
                if let Some(i) = selected(raw, live.len()) {
                    let row = &mut live[i];
                    row.bytes = pattern(row.bytes.len(), fill);
                    // SAFETY: exact exclusive live initialized payload.
                    unsafe {
                        row.pointer
                            .as_ptr()
                            .copy_from_nonoverlapping(row.bytes.as_ptr(), row.bytes.len())
                    };
                }
            }
            7 => {
                let value = input.word();
                if retained.len() < 32 {
                    let value = ticket(value, &drops);
                    model.push((value.id, value.value));
                    retained.push(value);
                }
            }
            8 => {
                let raw = input.word();
                let mode = input.byte();
                if let Some(i) = selected(raw, retained.len()) {
                    match mode % 3 {
                        0 => {
                            drop(retained.pop());
                            model.pop();
                        }
                        1 => {
                            drop(retained.remove(i));
                            model.remove(i);
                        }
                        _ => {
                            retained.truncate(i);
                            model.truncate(i);
                        }
                    }
                }
            }
            9 => {
                let value = input.word();
                let mode = input.byte();
                if mode & 1 != 0 {
                    boxed = None;
                    box_model = None;
                } else {
                    let value = ticket(value, &drops);
                    box_model = Some((value.id, value.value));
                    boxed = Some(Box::new_in(value, Nyxus));
                }
            }
            10 => {
                let amount = input.byte();
                if amount & 1 == 0 {
                    retained.reserve((amount as usize % 32).min(32 - retained.len()));
                } else {
                    retained.shrink_to_fit();
                }
            }
            _ => {
                let raw = input.word();
                if let Some(i) = selected(raw, live.len()) {
                    let row = &live[i];
                    let impossible = Layout::from_size_align(isize::MAX as usize - 7, 8).unwrap();
                    // SAFETY: valid growth request on exact live storage. This layout
                    // exceeds the native provider's representable page allocation.
                    assert!(unsafe { Nyxus.grow(row.pointer, row.layout, impossible) }.is_err());
                }
            }
        }
        check(&live, &retained, &model, &boxed, box_model, &drops);
    }
    while !live.is_empty() {
        drop(live.pop());
        check(&live, &retained, &model, &boxed, box_model, &drops);
    }
    while !retained.is_empty() {
        model.pop();
        drop(retained.pop());
        check(&live, &retained, &model, &boxed, box_model, &drops);
    }
    retained = Vec::new_in(Nyxus); // Also release the emptied Vec's backing.
    check(&live, &retained, &model, &boxed, box_model, &drops);
    box_model = None;
    boxed = None;
    check(&live, &retained, &model, &boxed, box_model, &drops);
    assert!(drops.borrow().iter().all(|&n| n == 1));
}
