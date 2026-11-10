//! Public native VecMemory operations with a separate byte/extent oracle.
//!
//! Opcodes use the low nibble: 0 grow(pages:u8,tail:u16), 1 initialize,
//! 2 claim(count:u8,alignment:u8), 3 release(handle:u16), 4 write(range,fill),
//! 5 read(range), 6 read callback(range), 7 mutable callback(range,fill),
//! 8 pair(source range,target range,fill), 9 region read(range),
//! 10 region mutation(range,fill), 11 reopen/independent plain clone,
//! 12 invalid claim(kind:u8), 13 extent query(range), 14 Runtime toggle(fill),
//! 15 audit. A range is selector:u8,a:u16,b:u16,length:u8 (length modulo129).
//! Selectors target absolute/control, live, end, overflow, Runtime/free-hole,
//! page boundary, root and bounded absolute addresses. Live selector bit4
//! chooses its end. Opcode bit7 makes callbacks return an ordinary Err after
//! their writes; opcode6 bit4 chooses with_bytes and its reusable scratch.
//!
//! No abort is caught, no invalid release is generated, and no pointer escapes
//! a loan. Runtime fixture authority comes from a real Pool claim over the
//! uniquely owned saved image, not fabricated metadata or raw payload loans.
use crate::{MAX_STEPS, input::Input};
use cdk_rsx_platform::memory::{Memory, MemoryError, VecMemory, page_pool};
use std::ops::Range;

const PAGE: usize = page_pool::PAGE_BYTES;
const ROOT: usize = page_pool::ROOT_BYTES;
const MAX_PAGES: usize = 16;
const MAX_LIVE: usize = 8;
const MAX_WINDOW: usize = 128;

#[derive(Clone, Copy, Debug)]
struct Extent {
    start: usize,
    len: usize,
}
impl Extent {
    fn end(self) -> usize {
        self.start + self.len
    }
    fn contains_page(self, page: usize) -> bool {
        self.start / PAGE <= page && page < self.end() / PAGE
    }
}

#[derive(Default)]
struct Model {
    bytes: Vec<u8>,
    sparse: bool,
    live: Vec<Extent>,
    runtime: Option<page_pool::Run>,
}
impl Model {
    fn store_page(&self, page: usize) -> bool {
        self.live.iter().any(|extent| extent.contains_page(page))
    }
    fn occupied(&self, page: usize) -> bool {
        page == 0
            || self.store_page(page)
            || self
                .runtime
                .is_some_and(|run| run.start <= page && page < run.start + run.count)
    }
    fn room(&self, count: usize, alignment: usize) -> bool {
        (1..=MAX_PAGES - count).any(|start| {
            start % alignment == 0 && (start..start + count).all(|page| !self.occupied(page))
        })
    }
    fn window(&self, offset: u64, len: usize) -> Option<Range<usize>> {
        let start = usize::try_from(offset).ok()?;
        let end = start.checked_add(len)?;
        if end > self.bytes.len() {
            return None;
        }
        if !self.sparse || end <= ROOT {
            return Some(start..end);
        }
        if start < PAGE {
            return None;
        }
        // Empty windows at page boundaries require no Store payload page;
        // empty interior windows still pass that page's ownership check.
        (start / PAGE..end.div_ceil(PAGE))
            .all(|page| self.store_page(page))
            .then_some(start..end)
    }
    fn range(&self, input: &mut Input<'_>) -> (u64, usize) {
        let selector = input.byte();
        let a = input.word() as usize;
        let b = input.word() as usize;
        let len = input.byte() as usize % (MAX_WINDOW + 1);
        let offset = match selector & 7 {
            0 => a as u64,
            1 if !self.live.is_empty() => {
                let extent = self.live[a % self.live.len()];
                if selector & 16 != 0 {
                    extent.end().saturating_sub(b % (MAX_WINDOW + 1)) as u64
                } else {
                    (extent.start + b % (extent.len + 1)) as u64
                }
            }
            2 => self.bytes.len() as u64 + (a % 3) as u64,
            3 => u64::MAX - (a % 8) as u64,
            4 => {
                let page = self
                    .runtime
                    .map(|run| run.start)
                    .or_else(|| (1..self.bytes.len() / PAGE).find(|&page| !self.occupied(page)));
                page.map_or(ROOT as u64, |page| (page * PAGE + b % PAGE) as u64)
            }
            5 => ((a % MAX_PAGES) * PAGE).saturating_sub(b % (MAX_WINDOW + 1)) as u64,
            6 => (a % (ROOT + 1)) as u64,
            _ => (a % (self.bytes.len() + 1)) as u64,
        };
        (offset, len)
    }
    fn audit(&self, memory: &VecMemory) {
        assert_eq!(memory.len() as usize, self.bytes.len());
        assert!(self.bytes.len() <= MAX_PAGES * PAGE);
        if !self.sparse {
            assert_eq!(memory.as_bytes(), self.bytes);
            assert_eq!(
                memory.retained_allocated_bytes().unwrap(),
                self.bytes.len() as u64
            );
            return;
        }
        memory.validate_retained_storage().unwrap();
        assert_eq!(&memory.as_bytes()[..ROOT], &self.bytes[..ROOT]);
        let allocated = ROOT + self.live.iter().map(|extent| extent.len).sum::<usize>();
        assert_eq!(memory.retained_allocated_bytes().unwrap(), allocated as u64);
        for (i, extent) in self.live.iter().enumerate() {
            assert!(extent.start >= PAGE && extent.end() <= self.bytes.len());
            assert!(
                self.live[..i]
                    .iter()
                    .all(|other| { extent.end() <= other.start || other.end() <= extent.start })
            );
            let expected = Some((extent.start as u64, extent.len as u64));
            assert_eq!(
                memory
                    .retained_extent_containing(extent.start as u64)
                    .unwrap(),
                expected
            );
            assert_eq!(
                memory
                    .retained_extent_containing((extent.end() - 1) as u64)
                    .unwrap(),
                expected
            );
            memory
                .with_retained_bytes(extent.start as u64, extent.len, |bytes| {
                    assert_eq!(bytes, &self.bytes[extent.start..extent.end()]);
                    Ok(())
                })
                .unwrap();
        }
        if let Some(run) = self.runtime {
            let range = run.address()..run.address() + run.bytes();
            assert_eq!(&memory.as_bytes()[range.clone()], &self.bytes[range]);
            assert_eq!(
                memory
                    .retained_extent_containing(run.address() as u64)
                    .unwrap(),
                None
            );
        }
    }
}

fn callback_error() -> MemoryError {
    MemoryError::InvalidInput("fuzz ordinary callback error")
}
fn pattern(fill: u8, index: usize) -> u8 {
    fill.wrapping_add(index as u8)
}
fn checked_result(result: Result<(), MemoryError>, admitted: bool, called: bool, fail: bool) {
    assert_eq!(called, admitted);
    if !admitted {
        assert_eq!(result, Err(MemoryError::Bounds));
    } else if fail {
        assert_eq!(result, Err(callback_error()));
    } else {
        assert_eq!(result, Ok(()));
    }
}

// Same configuration as VecMemory's native_pool_config. Every attach follows
// VecMemory validation of the saved image produced by its public initializer.
fn fixture_config() -> page_pool::Config {
    page_pool::Config {
        reserved_pages: 1,
        max_pages: page_pool::MAX_PAGES,
        alignment_origin: 0,
        protected: None,
    }
}
struct FixtureBacking(Vec<u8>);
// SAFETY: this fixture owns the initialized Vec exclusively. No pointer or
// payload loan survives a Pool operation; growth is exact/zero and failure
// preserves the existing image. Pool reacquires control_ptr after relocation.
unsafe impl page_pool::Backing for FixtureBacking {
    fn control_ptr(&self) -> *mut u8 {
        self.0.as_ptr().cast_mut()
    }
    fn pages(&self) -> usize {
        self.0.len() / PAGE
    }
    fn grow_to(&mut self, pages: usize) -> bool {
        if pages > MAX_PAGES {
            return false;
        }
        let size = pages * PAGE;
        if size > self.0.len() {
            if self.0.try_reserve_exact(size - self.0.len()).is_err() {
                return false;
            }
            self.0.resize(size, 0);
        }
        true
    }
    unsafe fn zero(&mut self, bytes: Range<usize>) {
        self.0[bytes].fill(0);
    }
}

struct State {
    memory: VecMemory,
    model: Model,
    scratch: Vec<u8>,
}
impl State {
    fn grow(&mut self, input: &mut Input<'_>) {
        let pages = input.byte() as usize % (MAX_PAGES + 1);
        let size = (pages * PAGE + input.word() as usize % 257).min(MAX_PAGES * PAGE);
        let old = self.model.bytes.len();
        let result = self.memory.grow_to(size as u64);
        if self.model.sparse && size > old {
            assert!(matches!(result, Err(MemoryError::InvalidInput(_))));
        } else {
            result.unwrap();
            self.model.bytes.resize(old.max(size), 0);
        }
    }
    fn initialize(&mut self) {
        let old = self.model.bytes.len();
        let result = self.memory.initialize_retained_storage();
        if self.model.sparse || old % PAGE != 0 {
            assert!(matches!(result, Err(MemoryError::InvalidInput(_))));
        } else {
            result.unwrap();
            if old >= PAGE {
                assert_eq!(
                    &self.memory.as_bytes()[PAGE..old],
                    &self.model.bytes[PAGE..]
                );
            }
            self.model.bytes.resize(old.max(PAGE), 0);
            self.model.sparse = true;
        }
    }
    fn claim(&mut self, input: &mut Input<'_>) {
        let count = 1 + input.byte() as usize % 2;
        let alignment = 1usize << (input.byte() % 3);
        if !self.model.sparse
            || self.model.live.len() >= MAX_LIVE
            || !self.model.room(count, alignment)
        {
            return;
        }
        let old = self.model.bytes.len();
        let start = self
            .memory
            .allocate_retained_extent((count * PAGE) as u64, (alignment * PAGE) as u64)
            .unwrap() as usize;
        let extent = Extent {
            start,
            len: count * PAGE,
        };
        assert_eq!(start % (alignment * PAGE), 0);
        assert!(start >= PAGE && extent.end() <= MAX_PAGES * PAGE);
        assert!((start / PAGE..extent.end() / PAGE).all(|page| !self.model.occupied(page)));
        assert!(self.memory.len() as usize >= old);
        assert!(self.memory.as_bytes()[old..].iter().all(|&byte| byte == 0));
        assert!(
            self.memory.as_bytes()[start..extent.end()]
                .iter()
                .all(|&byte| byte == 0)
        );
        self.model.bytes.resize(self.memory.len() as usize, 0);
        self.model.bytes[start..extent.end()].fill(0);
        self.model.live.push(extent);
    }
    fn release(&mut self, input: &mut Input<'_>) {
        let handle = input.word() as usize;
        if !self.model.live.is_empty() {
            self.release_index(handle % self.model.live.len());
        }
    }
    fn release_index(&mut self, index: usize) {
        let extent = self.model.live[index];
        assert!(
            self.memory
                .release_retained_extent(extent.start as u64, extent.len as u64)
                .unwrap()
        );
        self.model.live.remove(index);
    }
    fn write(&mut self, input: &mut Input<'_>) {
        let (offset, len) = self.model.range(input);
        let fill = input.byte();
        let bytes: Vec<_> = (0..len).map(|i| pattern(fill, i)).collect();
        let range = self.model.window(offset, len);
        let result = self.memory.write(offset, &bytes);
        if let Some(range) = range {
            result.unwrap();
            self.model.bytes[range].copy_from_slice(&bytes);
        } else {
            assert_eq!(result, Err(MemoryError::Bounds));
        }
    }
    fn read(&self, input: &mut Input<'_>) {
        let (offset, len) = self.model.range(input);
        let mut out = vec![0xd7; len];
        let result = self.memory.read(offset, &mut out);
        if let Some(range) = self.model.window(offset, len) {
            result.unwrap();
            assert_eq!(out, self.model.bytes[range]);
        } else {
            assert_eq!(result, Err(MemoryError::Bounds));
            assert!(out.iter().all(|&byte| byte == 0xd7));
        }
    }
    fn read_callback(&mut self, input: &mut Input<'_>, opcode: u8) {
        let (offset, len) = self.model.range(input);
        let expected = self
            .model
            .window(offset, len)
            .map(|range| self.model.bytes[range].to_vec());
        let fail = opcode & 128 != 0;
        let mut called = false;
        let callback = |bytes: &[u8]| {
            called = true;
            assert_eq!(bytes, expected.as_ref().unwrap());
            if fail { Err(callback_error()) } else { Ok(()) }
        };
        let result = if opcode & 16 != 0 {
            self.memory
                .with_bytes(offset, len, &mut self.scratch, callback)
        } else {
            self.memory.with_retained_bytes(offset, len, callback)
        };
        checked_result(result, expected.is_some(), called, fail);
    }
    fn mutate(&mut self, input: &mut Input<'_>, opcode: u8, region: bool) {
        let (offset, len) = self.model.range(input);
        let fill = input.byte();
        let range = self.model.window(offset, len);
        let expected = range.clone().map(|range| self.model.bytes[range].to_vec());
        let fail = opcode & 128 != 0;
        let mut called = false;
        let mut update = |bytes: &mut [u8]| {
            called = true;
            assert_eq!(bytes, expected.as_ref().unwrap());
            for (i, byte) in bytes.iter_mut().enumerate() {
                *byte = pattern(fill, i);
            }
        };
        if region {
            let requested = usize::try_from(offset)
                .ok()
                .and_then(|start| start.checked_add(len).map(|end| start..end));
            let result = self.memory.with_retained_region_mut(|mut view| {
                assert_eq!(view.len(), self.model.bytes.len());
                if let Some(requested) = requested {
                    assert_eq!(
                        view.as_region().get(requested.clone()).is_some(),
                        expected.is_some()
                    );
                    if let Some(bytes) = view.get_mut(requested) {
                        update(bytes);
                    }
                }
                if fail { Err(callback_error()) } else { Ok(()) }
            });
            assert_eq!(called, expected.is_some());
            assert_eq!(result, if fail { Err(callback_error()) } else { Ok(()) });
        } else {
            let result = self.memory.with_retained_bytes_mut(offset, len, |bytes| {
                update(bytes);
                if fail { Err(callback_error()) } else { Ok(()) }
            });
            checked_result(result, expected.is_some(), called, fail);
        }
        if let Some(range) = range {
            for (i, byte) in self.model.bytes[range].iter_mut().enumerate() {
                *byte = pattern(fill, i);
            }
        }
    }
    fn pair(&mut self, input: &mut Input<'_>, opcode: u8) {
        let source = self.model.range(input);
        let target = self.model.range(input);
        let fill = input.byte();
        let a = self.model.window(source.0, source.1);
        let b = self.model.window(target.0, target.1);
        let disjoint = match (&a, &b) {
            (Some(a), Some(b)) => !(a.end > b.start && b.end > a.start),
            _ => false,
        };
        let original = a.clone().map(|range| self.model.bytes[range].to_vec());
        let target_before = b.clone().map(|range| self.model.bytes[range].to_vec());
        let fail = opcode & 128 != 0;
        let value = |i: usize| {
            original
                .as_ref()
                .and_then(|bytes| {
                    if bytes.is_empty() {
                        None
                    } else {
                        Some(bytes[i % bytes.len()])
                    }
                })
                .unwrap_or(fill)
                .wrapping_add(fill)
        };
        let mut called = false;
        let result = self
            .memory
            .with_retained_pair(source, target, |source, target| {
                called = true;
                assert_eq!(source, original.as_ref().unwrap());
                assert_eq!(target, target_before.as_ref().unwrap());
                for (i, byte) in target.iter_mut().enumerate() {
                    *byte = value(i);
                }
                if fail { Err(callback_error()) } else { Ok(()) }
            });
        assert_eq!(called, disjoint);
        if a.is_none() || b.is_none() {
            assert_eq!(result, Err(MemoryError::Bounds));
        } else if !disjoint {
            assert!(matches!(result, Err(MemoryError::InvalidInput(_))));
        } else {
            assert_eq!(result, if fail { Err(callback_error()) } else { Ok(()) });
            for (i, byte) in self.model.bytes[b.unwrap()].iter_mut().enumerate() {
                *byte = value(i);
            }
        }
    }
    fn region_read(&self, input: &mut Input<'_>) {
        let (offset, len) = self.model.range(input);
        let expected = self.model.window(offset, len);
        let requested = usize::try_from(offset)
            .ok()
            .and_then(|start| start.checked_add(len).map(|end| start..end));
        self.memory
            .with_retained_region(|view| {
                assert_eq!(view.len(), self.model.bytes.len());
                let bytes = requested.and_then(|range| view.get(range));
                assert_eq!(bytes.is_some(), expected.is_some());
                if let Some(bytes) = bytes {
                    assert_eq!(bytes, &self.model.bytes[expected.unwrap()]);
                }
                Ok(())
            })
            .unwrap();
    }
    fn reopen_or_clone(&mut self, fill: u8) {
        if self.model.sparse {
            let bytes = std::mem::take(&mut self.memory).into_bytes();
            self.memory = VecMemory::reopen_retained(bytes).unwrap();
        } else {
            let mut clone = self.memory.clone();
            clone.grow_to(1).unwrap();
            clone.write(0, &[fill]).unwrap();
            assert_eq!(self.memory.as_bytes(), self.model.bytes);
            assert_eq!(clone.as_bytes()[0], fill);
        }
    }
    fn invalid_claim(&mut self, kind: u8) {
        let page = PAGE as u64;
        let (bytes, alignment) = match kind % 6 {
            0 => (0, page),
            1 => (page + 1, page),
            2 => (page, 0),
            3 => (page, page + 1),
            4 => (page, 3 * page),
            _ => (u64::MAX, page),
        };
        let before = self.memory.as_bytes().to_vec();
        assert_eq!(
            self.memory.allocate_retained_extent(bytes, alignment),
            Err(MemoryError::Bounds)
        );
        assert_eq!(self.memory.as_bytes(), before);
    }
    fn query(&self, input: &mut Input<'_>) {
        let (offset, _) = self.model.range(input);
        let result = self.memory.retained_extent_containing(offset);
        if !self.model.sparse {
            assert_eq!(result, Err(MemoryError::UnsupportedFormat));
        } else if usize::try_from(offset / PAGE as u64).is_err() {
            assert_eq!(result, Err(MemoryError::Bounds));
        } else {
            let expected = self
                .model
                .live
                .iter()
                .find(|extent| offset >= extent.start as u64 && offset < extent.end() as u64)
                .map(|extent| (extent.start as u64, extent.len as u64));
            assert_eq!(result.unwrap(), expected);
        }
    }
    fn runtime_toggle(&mut self, fill: u8) {
        if !self.model.sparse {
            return;
        }
        if self.model.runtime.is_none() && !self.model.room(1, 1) {
            return;
        }
        self.memory.validate_retained_storage().unwrap();
        let bytes = std::mem::take(&mut self.memory).into_bytes();
        // SAFETY: saved format was validated above; the moved backing is the
        // sole initialized owner, with no live payload/control reference.
        let mut pool = unsafe { page_pool::Pool::attach(FixtureBacking(bytes), fixture_config()) };
        let fresh = if let Some(run) = self.model.runtime.take() {
            // SAFETY: exact still-live Runtime run from this fixture's claim;
            // all payload loans ended before moving the owning Vec.
            unsafe { pool.release(page_pool::Owner::Runtime, run) }.unwrap();
            None
        } else {
            Some(pool.claim(page_pool::Owner::Runtime, 1, 1).unwrap())
        };
        let mut bytes = pool.into_backing().0;
        let old = self.model.bytes.len();
        assert!(bytes.len() >= old && bytes[old..].iter().all(|&byte| byte == 0));
        self.model.bytes.resize(bytes.len(), 0);
        if let Some(run) = fresh {
            assert!((run.start..run.start + run.count).all(|page| !self.model.occupied(page)));
            let range = run.address()..run.address() + run.bytes();
            bytes[range.clone()].fill(fill);
            self.model.bytes[range].fill(fill);
            self.model.runtime = Some(run);
        }
        self.memory = VecMemory::reopen_retained(bytes).unwrap();
    }
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let mut state = State {
        memory: VecMemory::new(),
        model: Model::default(),
        scratch: vec![0x5a; 17],
    };
    for step in 0..MAX_STEPS {
        let Some(opcode) = input.next() else {
            break;
        };
        match opcode & 15 {
            0 => state.grow(&mut input),
            1 => state.initialize(),
            2 => state.claim(&mut input),
            3 => state.release(&mut input),
            4 => state.write(&mut input),
            5 => state.read(&mut input),
            6 => state.read_callback(&mut input, opcode),
            7 => state.mutate(&mut input, opcode, false),
            8 => state.pair(&mut input, opcode),
            9 => state.region_read(&mut input),
            10 => state.mutate(&mut input, opcode, true),
            11 => state.reopen_or_clone(input.byte()),
            12 => state.invalid_claim(input.byte()),
            13 => state.query(&mut input),
            14 => state.runtime_toggle(input.byte()),
            _ => {}
        }
        if crate::full_check(step) {
            state.model.audit(&state.memory);
        }
    }
    state.model.audit(&state.memory);
    while !state.model.live.is_empty() {
        state.release_index(state.model.live.len() - 1);
        state.model.audit(&state.memory);
    }
    if state.model.runtime.is_some() {
        state.runtime_toggle(0);
    }
    state.model.audit(&state.memory);
}
