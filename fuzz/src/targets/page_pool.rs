//! Stateful page authority over the actual public Pool implementation.
//!
//! Header: capacity(16 + byte%17), flags(reserved=1+bit0, protected=bit1,
//! protected_count=1+bit2), absolute alignment origin, protected-position byte.
//! Opcodes are byte%8: 0/1 claim Runtime/Store(count byte, alignment selector,
//! payload tag); 2 release(handle u16); 3 write(handle u16, offset u16,
//! length byte, value); 4 set next-growth refusal(bool byte); 5 set growth
//! ceiling(byte, mapped to committed..=capacity); 6 quiescent runtime recovery;
//! 7 validate and reattach. Full recovery runs at most twice, reattach once.
//! Counts map to 0..=capacity+1; alignment selectors include safe refusals 0/3.
//! Handles always select exact live claims: unsafe release never receives a
//! fabricated, expired, partial or wrong-owner run.

use crate::{MAX_STEPS, input::Input};
use cdk_rsx_platform::memory::page_pool::{
    Backing, Config, METADATA_END, Owner, PAGE_BYTES, Pool, PoolError, ROOT_BYTES, Run,
};
use std::{cell::RefCell, ops::Range, rc::Rc};

const GUARD: u8 = 0xa5;
const CONTROL_PAYLOAD: u8 = 0xc7;
const ALIGNMENTS: [usize; 9] = [1, 2, 4, 8, 16, 32, 64, 0, 3];

struct Image {
    bytes: Vec<u8>,
    growth_limit: usize,
    fail_next_growth: bool,
    growth_calls: usize,
}

// This is the only Backing instance. The other Rc is a harness observer used
// exclusively between Pool operations; no slice, borrow or raw payload pointer
// survives an operation boundary. Moving the complete Vec on growth is lawful
// for this native authority, unlike a runtime provider promising pinned pages.
struct MovingBacking(Rc<RefCell<Image>>);

// SAFETY: the initialized Vec is the sole byte image. All calls are synchronous
// and non-reentrant. Growth preserves old bytes and adds exactly zeroed pages;
// a refusal changes neither bytes nor the page count. Pool reacquires its
// transient control pointer after growth. No harness loan crosses a Pool call.
unsafe impl Backing for MovingBacking {
    fn control_ptr(&self) -> *mut u8 {
        self.0.borrow_mut().bytes.as_mut_ptr()
    }

    fn pages(&self) -> usize {
        self.0.borrow().bytes.len() / PAGE_BYTES
    }

    fn grow_to(&mut self, pages: usize) -> bool {
        let mut image = self.0.borrow_mut();
        let current = image.bytes.len() / PAGE_BYTES;
        if pages <= current {
            return true;
        }
        image.growth_calls += 1;
        let refuse = std::mem::take(&mut image.fail_next_growth);
        if refuse || pages > image.growth_limit {
            return false;
        }
        // Allocate the new image while the old one is still live, forcing
        // relocation rather than relying on Vec's in-place growth behavior.
        let mut next = vec![0; pages * PAGE_BYTES];
        next[..image.bytes.len()].copy_from_slice(&image.bytes);
        image.bytes = next;
        true
    }

    unsafe fn zero(&mut self, bytes: Range<usize>) {
        let mut image = self.0.borrow_mut();
        assert!(bytes.start <= bytes.end && bytes.end <= image.bytes.len());
        image.bytes[bytes].fill(0);
    }
}

#[derive(Clone, Copy)]
struct Claim {
    owner: Owner,
    run: Run,
}

struct Model {
    config: Config,
    committed: usize,
    pages: Vec<Option<Owner>>,
    live: Vec<Claim>,
    expected: Vec<u8>,
    installed: bool,
    growth_limit: usize,
    fail_next_growth: bool,
    growth_calls: usize,
}

impl Model {
    fn containing(&self, owner: Owner, page: usize) -> Option<Run> {
        if page >= self.committed {
            return None;
        }
        if owner == Owner::Control {
            if page < self.config.reserved_pages {
                return Some(Run {
                    start: 0,
                    count: self.config.reserved_pages,
                });
            }
            return self
                .config
                .protected
                .filter(|r| r.start <= page && page < r.start + r.count);
        }
        self.live
            .iter()
            .find(|c| c.owner == owner && c.run.start <= page && page < c.run.start + c.run.count)
            .map(|c| c.run)
    }

    // Independent linear first-fit oracle, with no bitmap, summary or boundary
    // helpers from the implementation. Exact placement describes this Pool's
    // current first-fit behavior as well as disjoint ownership and alignment.
    // A lawful future placement-policy change must update this policy oracle.
    fn claim(&self, count: usize, alignment: usize) -> (Result<Run, PoolError>, bool) {
        if count == 0 || !alignment.is_power_of_two() {
            return (Err(PoolError::Invalid), false);
        }
        if count > self.config.max_pages {
            return (Err(PoolError::Exhausted), false);
        }
        let candidate =
            (self.config.reserved_pages..=self.config.max_pages - count).find(|&start| {
                (start + self.config.alignment_origin) % alignment == 0
                    && self.pages[start..start + count].iter().all(Option::is_none)
            });
        let Some(start) = candidate else {
            return (Err(PoolError::Exhausted), false);
        };
        let run = Run { start, count };
        let grows = start + count > self.committed;
        if grows && (self.fail_next_growth || start + count > self.growth_limit) {
            (Err(PoolError::Exhausted), true)
        } else {
            (Ok(run), grows)
        }
    }

    fn check(&self, pool: &Pool<MovingBacking>, image: &Rc<RefCell<Image>>, step: usize) {
        assert_eq!(pool.committed_pages(), self.committed);
        assert_eq!(pool.installed(), Ok(self.installed));
        for owner in [Owner::Runtime, Owner::Store, Owner::Control] {
            let count = self.pages[..self.committed]
                .iter()
                .filter(|p| **p == Some(owner))
                .count();
            assert_eq!(pool.allocated_pages(owner), count);
            for page in 0..=self.config.max_pages {
                assert_eq!(pool.containing(owner, page), self.containing(owner, page));
                assert_eq!(
                    pool.contains(owner, page..page + 1),
                    page < self.committed && self.pages[page] == Some(owner)
                );
            }
            let a = step % (self.committed + 1);
            let b = (step * 7 + 3) % (self.committed + 2);
            let expected = a <= b
                && b <= self.committed
                && self.pages[a..b.min(self.pages.len())]
                    .iter()
                    .all(|p| *p == Some(owner));
            assert_eq!(pool.contains(owner, a..b), expected);
            assert!(pool.contains(owner, self.committed..self.committed));
        }
        // SDK calls above end before this backing-image observation begins.
        let image = image.borrow();
        assert_eq!(image.bytes.len(), self.committed * PAGE_BYTES);
        assert_eq!(image.growth_limit, self.growth_limit);
        assert_eq!(image.fail_next_growth, self.fail_next_growth);
        assert_eq!(image.growth_calls, self.growth_calls);
        assert!(
            image.bytes[..ROOT_BYTES].iter().all(|b| *b == GUARD),
            "Store-root prefix changed"
        );
        assert!(
            image.bytes[METADATA_END..PAGE_BYTES]
                .iter()
                .all(|b| *b == GUARD),
            "unused control-page tail changed"
        );
        // Free payload has no preservation contract. Compare all bytes of every
        // currently live run and every permanently protected payload page.
        for page in 1..self.committed {
            if self.pages[page].is_some() {
                let range = page * PAGE_BYTES..(page + 1) * PAGE_BYTES;
                assert!(
                    image.bytes[range.clone()] == self.expected[range],
                    "live or protected payload changed"
                );
            }
        }
    }

    fn release(&mut self, pool: &mut Pool<MovingBacking>, index: usize) {
        let claim = self.live.swap_remove(index);
        // SAFETY: this exact live owner/run came from a successful claim and
        // has not been released or invalidated by runtime recovery.
        unsafe { pool.release(claim.owner, claim.run).unwrap() };
        for page in claim.run.start..claim.run.start + claim.run.count {
            assert_eq!(self.pages[page], Some(claim.owner));
            self.pages[page] = None;
        }
    }
}

pub fn run(data: &[u8]) {
    let mut input = Input::new(data);
    let max_pages = 16 + input.byte() as usize % 17;
    let flags = input.byte();
    let reserved_pages = 1 + (flags & 1) as usize;
    let alignment_origin = input.byte() as usize;
    let position = input.byte() as usize;
    let protected = if flags & 2 != 0 {
        let count = 1 + ((flags >> 2) & 1) as usize;
        Some(Run {
            start: reserved_pages + position % (max_pages - reserved_pages - count + 1),
            count,
        })
    } else {
        None
    };
    let config = Config {
        reserved_pages,
        max_pages,
        alignment_origin,
        protected,
    };
    let committed = protected.map_or(reserved_pages, |r| r.start + r.count);
    let image = Rc::new(RefCell::new(Image {
        bytes: vec![GUARD; reserved_pages * PAGE_BYTES],
        growth_limit: max_pages,
        fail_next_growth: false,
        growth_calls: 0,
    }));
    // SAFETY: this input exclusively owns fresh unformatted initialized bytes;
    // config has a nonempty control prefix and an in-range disjoint control run.
    let mut pool = unsafe { Pool::initialize(MovingBacking(Rc::clone(&image)), config).unwrap() };
    let mut pages = vec![None; max_pages];
    pages[..reserved_pages].fill(Some(Owner::Control));
    if let Some(run) = protected {
        pages[run.start..run.start + run.count].fill(Some(Owner::Control));
    }
    let mut expected = vec![GUARD; reserved_pages * PAGE_BYTES];
    expected.resize(committed * PAGE_BYTES, 0);
    {
        let mut backing = image.borrow_mut();
        for page in 1..committed {
            if pages[page] == Some(Owner::Control) {
                let range = page * PAGE_BYTES..(page + 1) * PAGE_BYTES;
                backing.bytes[range.clone()].fill(CONTROL_PAYLOAD);
                expected[range].fill(CONTROL_PAYLOAD);
            }
        }
    }
    let mut model = Model {
        config,
        committed,
        pages,
        live: Vec::new(),
        expected,
        installed: false,
        growth_limit: max_pages,
        fail_next_growth: false,
        growth_calls: usize::from(protected.is_some()),
    };
    model.check(&pool, &image, 0);
    let mut recoveries = 0;
    let mut reattachments = 0;
    for step in 0..MAX_STEPS {
        let Some(op) = input.next() else { break };
        match op % 8 {
            owner @ (0 | 1) => {
                let owner = if owner == 0 {
                    Owner::Runtime
                } else {
                    Owner::Store
                };
                let count = input.byte() as usize % (max_pages + 2);
                let alignment = ALIGNMENTS[input.byte() as usize % ALIGNMENTS.len()];
                let tag = input.byte();
                let (expected, grows) = model.claim(count, alignment);
                let before = expected
                    .is_err()
                    .then(|| image.borrow().bytes[..PAGE_BYTES].to_vec());
                let actual = pool.claim(owner, count, alignment);
                assert_eq!(actual, expected);
                if grows {
                    model.growth_calls += 1;
                    model.fail_next_growth = false;
                }
                if let Ok(run) = actual {
                    model.committed = model.committed.max(run.start + run.count);
                    model.expected.resize(model.committed * PAGE_BYTES, 0);
                    let range = run.address()..run.address() + run.bytes();
                    {
                        let mut backing = image.borrow_mut();
                        if owner == Owner::Store {
                            assert!(
                                backing.bytes[range.clone()].iter().all(|b| *b == 0),
                                "Store reused bytes were not zeroed"
                            );
                        }
                        assert!(
                            model.pages[run.start..run.start + run.count]
                                .iter()
                                .all(Option::is_none)
                        );
                        assert_eq!((run.start + alignment_origin) % alignment, 0);
                        backing.bytes[range.clone()].fill(tag);
                    }
                    model.expected[range].fill(tag);
                    model.pages[run.start..run.start + run.count].fill(Some(owner));
                    model.live.push(Claim { owner, run });
                } else {
                    let backing = image.borrow();
                    assert!(
                        &backing.bytes[..PAGE_BYTES] == before.as_ref().unwrap().as_slice(),
                        "failed claim changed metadata"
                    );
                }
            }
            2 => {
                let handle = input.word() as usize;
                if !model.live.is_empty() {
                    let index = handle % model.live.len();
                    model.release(&mut pool, index);
                }
            }
            3 => {
                let handle = input.word() as usize;
                let offset = input.word() as usize;
                let len = 1 + input.byte() as usize % 64;
                let value = input.byte();
                if !model.live.is_empty() {
                    let run = model.live[handle % model.live.len()].run;
                    let offset = offset % run.bytes();
                    let start = run.address() + offset;
                    let end = start + len.min(run.bytes() - offset);
                    image.borrow_mut().bytes[start..end].fill(value);
                    model.expected[start..end].fill(value);
                }
            }
            4 => {
                let refuse = input.byte() & 1 != 0;
                image.borrow_mut().fail_next_growth = refuse;
                model.fail_next_growth = refuse;
            }
            5 => {
                let extra = input.byte() as usize % (max_pages - model.committed + 1);
                model.growth_limit = model.committed + extra;
                image.borrow_mut().growth_limit = model.growth_limit;
            }
            6 if recoveries < 2 => {
                if !model.installed {
                    pool.install_store().unwrap();
                    model.installed = true;
                }
                // All payload observations have ended. This is a validated,
                // quiescent KEEP recovery, so Runtime claims cease to be live.
                pool.recover_runtime().unwrap();
                for claim in &model.live {
                    if claim.owner == Owner::Runtime {
                        model.pages[claim.run.start..claim.run.start + claim.run.count].fill(None);
                    }
                }
                model.live.retain(|c| c.owner == Owner::Store);
                recoveries += 1;
            }
            7 if reattachments == 0 => {
                pool.validate().unwrap();
                let backing = pool.into_backing();
                // SAFETY: the unchanged saved image was just validated, and the
                // previous sole Pool was consumed; no control/payload loan lives.
                pool = unsafe { Pool::attach(backing, config) };
                reattachments += 1;
            }
            _ => {}
        }
        if crate::full_check(step) {
            model.check(&pool, &image, step + 1);
        }
    }
    model.check(&pool, &image, MAX_STEPS);
    while !model.live.is_empty() {
        let index = model.live.len() - 1;
        model.release(&mut pool, index);
        model.check(&pool, &image, MAX_STEPS + 1);
    }
    model.check(&pool, &image, MAX_STEPS + 1);
    assert_eq!(pool.allocated_pages(Owner::Runtime), 0);
    assert_eq!(pool.allocated_pages(Owner::Store), 0);
    pool.validate().unwrap();
    drop(pool.into_backing());
    assert_eq!(
        Rc::strong_count(&image),
        1,
        "backing authority escaped this input"
    );
}
