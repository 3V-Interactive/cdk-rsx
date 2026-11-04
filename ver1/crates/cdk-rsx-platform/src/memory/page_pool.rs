//! One allocation-free page authority shared by runtime and retained Store.
//!
//! The table covers the platform address limit; it does not reserve that memory.
//! Two owner bits and one start/end bit per page make exact runs authoritative.
//! All table bytes fit in the common control page. Payload is never relocated.
pub const PAGE_BYTES: usize = 65536;
// Table capacity is common to both profiles, independently of their claim limit.
// Calculate before narrowing: 6usize << 30 would wrap on memory32.
pub const MAX_PAGES: usize = ((6u64 << 30) / PAGE_BYTES as u64) as usize;
use core::{ops::Range, ptr};

pub const ROOT_BYTES: usize = 512;
pub const HEADER_OFFSET: usize = ROOT_BYTES + 64;
const TABLE_OFFSET: usize = HEADER_OFFSET + 64;
const OWNER_WORDS: usize = MAX_PAGES / 32;
const BOUNDARY_WORDS: usize = MAX_PAGES / 64;
const FREE_WORDS: usize = OWNER_WORDS / 64;
const BOUNDARY_SUMMARY_WORDS: usize = BOUNDARY_WORDS / 64;
const OWNER_OFFSET: usize = TABLE_OFFSET;
const HEAD_OFFSET: usize = OWNER_OFFSET + OWNER_WORDS * 8;
const END_OFFSET: usize = HEAD_OFFSET + BOUNDARY_WORDS * 8;
const FREE_OFFSET: usize = END_OFFSET + BOUNDARY_WORDS * 8;
const HEAD_SUMMARY_OFFSET: usize = FREE_OFFSET + FREE_WORDS * 8;
const END_SUMMARY_OFFSET: usize = HEAD_SUMMARY_OFFSET + BOUNDARY_SUMMARY_WORDS * 8;
pub const METADATA_END: usize = END_SUMMARY_OFFSET + BOUNDARY_SUMMARY_WORDS * 8;
const EVEN_BITS: u64 = 0x5555_5555_5555_5555;
const _: () = {
    assert!(MAX_PAGES == 98304 && MAX_PAGES.is_multiple_of(2048));
    assert!(METADATA_END <= PAGE_BYTES);
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Owner {
    Runtime = 1,
    Store = 2,
    Control = 3,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    pub start: usize,
    pub count: usize,
}
impl Run {
    pub fn address(self) -> usize {
        self.start * PAGE_BYTES
    }
    pub fn bytes(self) -> usize {
        self.count * PAGE_BYTES
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PoolError {
    Invalid,
    Exhausted,
    Corrupt,
}

/// Sole backing authority during each provider operation. Growth adds zero
/// pages. `control_ptr` is reacquired after growth, so native byte images may
/// relocate only when no payload loan/pointer exists. Runtime page sources must
/// separately guarantee pinned physical addresses across growth. No reentry or
/// allocation may occur while holding a transient control pointer.
pub unsafe trait Backing {
    fn control_ptr(&self) -> *mut u8;
    fn pages(&self) -> usize;
    /// On success, the page count is exactly `max(old_count, pages)`: newly
    /// exposed pages are zero and all pre-existing bytes remain unchanged.
    /// On failure, the page count and pre-existing bytes remain unchanged.
    /// The saved authority records this exact count without a second observation.
    /// Implementations must not overgrow or partially commit a failed request.
    fn grow_to(&mut self, pages: usize) -> bool;
    /// Zero only the specified already-addressable range; no allocation/reentry.
    unsafe fn zero(&mut self, bytes: Range<usize>);
}

/// Short-lived raw view of the common page, never a reference spanning Store
/// roots or lent payload. Only a provider operation writes these control bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// Permanently reserved prefix, including the common control page.
    pub reserved_pages: usize,
    /// Addressable pages in this image (global platform bound, never a quota).
    pub max_pages: usize,
    /// Page-number origin used to enforce absolute physical alignment.
    pub alignment_origin: usize,
    /// Optional disjoint permanent control run (platform bootstrap/diagnostics).
    pub protected: Option<Run>,
}
pub struct Pool<B> {
    backing: B,
    config: Config,
}
impl<B: Backing> Pool<B> {
    /// Caller exclusively owns unformatted control bytes and the backing.
    pub unsafe fn initialize(mut backing: B, config: Config) -> Result<Self, PoolError> {
        if config.reserved_pages == 0
            || config.reserved_pages > config.max_pages
            || config.max_pages > MAX_PAGES
        {
            return Err(PoolError::Invalid);
        }
        let protected = config.protected.unwrap_or(Run { start: 0, count: 0 });
        if config.protected.is_some()
            && (protected.start < config.reserved_pages
                || protected.count == 0
                || protected
                    .start
                    .checked_add(protected.count)
                    .is_none_or(|end| end > config.max_pages))
        {
            return Err(PoolError::Invalid);
        }
        let initial = config.reserved_pages.max(protected.start + protected.count);
        if backing.pages() < initial && !backing.grow_to(initial) {
            return Err(PoolError::Exhausted);
        }
        if backing.pages() > config.max_pages {
            return Err(PoolError::Corrupt);
        }
        let mut pool = Self { backing, config };
        // The Store root is distinct from provider controls and bitmap tables.
        unsafe {
            ptr::write_bytes(
                pool.backing.control_ptr().add(HEADER_OFFSET),
                0,
                METADATA_END - HEADER_OFFSET,
            );
        }
        pool.write(ROOT_BYTES, protected.start as u64);
        pool.write(ROOT_BYTES + 8, protected.count as u64);
        pool.header(0, pool.backing.pages() as u64);
        pool.header(8, !(pool.backing.pages() as u64));
        pool.header(16, 0); // Store root not installed yet.
        pool.header(24, !0);
        pool.header(32, config.max_pages as u64);
        pool.header(40, METADATA_END as u64);
        pool.header(48, config.reserved_pages as u64);
        pool.header(56, config.alignment_origin as u64);
        for n in 0..FREE_WORDS {
            pool.set(FREE_OFFSET, n, !0);
        }
        pool.mark(
            Owner::Control,
            Run {
                start: 0,
                count: config.reserved_pages,
            },
        );
        if config.protected.is_some() {
            pool.mark(Owner::Control, protected);
        }
        Ok(pool)
    }
    /// The saved format must have been checked before constructing this view.
    /// No references into the control page may alias the operation's writes.
    pub unsafe fn attach(backing: B, config: Config) -> Self {
        Self { backing, config }
    }
    fn read(&self, offset: usize) -> u64 {
        unsafe { ptr::read_unaligned(self.backing.control_ptr().add(offset).cast::<u64>()) }
    }
    fn write(&mut self, offset: usize, value: u64) {
        unsafe {
            ptr::write_unaligned(self.backing.control_ptr().add(offset).cast::<u64>(), value);
        }
    }
    fn word(&self, table: usize, n: usize) -> u64 {
        self.read(table + n * 8)
    }
    fn set(&mut self, table: usize, n: usize, value: u64) {
        self.write(table + n * 8, value);
    }
    fn header(&mut self, n: usize, value: u64) {
        self.write(HEADER_OFFSET + n, value);
    }
    pub fn into_backing(self) -> B {
        self.backing
    }
    pub fn committed_pages(&self) -> usize {
        self.read(HEADER_OFFSET) as usize
    }
    pub fn allocated_pages(&self, owner: Owner) -> usize {
        let mut count = 0;
        for n in 0..self.committed_pages().div_ceil(32) {
            let difference = self.word(OWNER_OFFSET, n) ^ (EVEN_BITS * owner as u64);
            count += (!(difference | (difference >> 1)) & EVEN_BITS).count_ones() as usize;
        }
        count
    }
    pub fn installed(&self) -> Result<bool, PoolError> {
        let n = self.read(HEADER_OFFSET + 16);
        if n > 1 || self.read(HEADER_OFFSET + 24) != !n {
            return Err(PoolError::Corrupt);
        }
        Ok(n != 0)
    }
    pub fn install_store(&mut self) -> Result<(), PoolError> {
        if self.installed()? {
            return Err(PoolError::Invalid);
        }
        self.header(16, 1);
        self.header(24, !1);
        Ok(())
    }
    fn owner(&self, page: usize) -> u8 {
        ((self.word(OWNER_OFFSET, page / 32) >> ((page % 32) * 2)) & 3) as u8
    }
    fn bit(&self, table: usize, page: usize) -> bool {
        self.word(table, page / 64) & (1 << (page % 64)) != 0
    }
    fn boundary(&mut self, table: usize, summary: usize, page: usize, value: bool) {
        let n = page / 64;
        let mask = 1 << (page % 64);
        let old = self.word(table, n);
        let new = if value { old | mask } else { old & !mask };
        self.set(table, n, new);
        let sn = n / 64;
        let sb = 1 << (n % 64);
        let old = self.word(summary, sn);
        self.set(summary, sn, if new != 0 { old | sb } else { old & !sb });
    }
    fn free_summary(&mut self, n: usize, owners: u64) {
        let sn = n / 64;
        let bit = 1 << (n % 64);
        let old = self.word(FREE_OFFSET, sn);
        let free = !(owners | (owners >> 1)) & EVEN_BITS != 0;
        self.set(FREE_OFFSET, sn, if free { old | bit } else { old & !bit });
    }
    fn owners(&mut self, run: Run, owner: u8) {
        let end = run.start + run.count;
        let mut page = run.start;
        while page < end {
            let n = page / 32;
            let slots = (32 - page % 32).min(end - page);
            let bits = slots * 2;
            let mask = if bits == 64 {
                !0
            } else {
                ((1u64 << bits) - 1) << ((page % 32) * 2)
            };
            let pattern = EVEN_BITS * owner as u64;
            let new = (self.word(OWNER_OFFSET, n) & !mask) | (pattern & mask);
            self.set(OWNER_OFFSET, n, new);
            self.free_summary(n, new);
            page += slots;
        }
    }
    fn mark(&mut self, owner: Owner, run: Run) {
        self.owners(run, owner as u8);
        self.boundary(HEAD_OFFSET, HEAD_SUMMARY_OFFSET, run.start, true);
        self.boundary(
            END_OFFSET,
            END_SUMMARY_OFFSET,
            run.start + run.count - 1,
            true,
        );
    }
    fn next_free(&self, from: usize) -> Option<usize> {
        if from >= self.config.max_pages {
            return None;
        }
        let mut n = from / 32;
        let mut free =
            !(self.word(OWNER_OFFSET, n) | (self.word(OWNER_OFFSET, n) >> 1)) & EVEN_BITS;
        free &= !0u64 << ((from % 32) * 2);
        if free != 0 {
            return Some(n * 32 + free.trailing_zeros() as usize / 2);
        }
        n += 1;
        while n < OWNER_WORDS {
            let mut summary = self.word(FREE_OFFSET, n / 64) & (!0u64 << (n % 64));
            if summary == 0 {
                n = (n / 64 + 1) * 64;
                continue;
            }
            n = n / 64 * 64 + summary.trailing_zeros() as usize;
            summary = !(self.word(OWNER_OFFSET, n) | (self.word(OWNER_OFFSET, n) >> 1)) & EVEN_BITS;
            return Some(n * 32 + summary.trailing_zeros() as usize / 2);
        }
        None
    }
    fn first_occupied(&self, run: Run) -> Option<usize> {
        let end = run.start + run.count;
        let mut p = run.start;
        while p < end {
            let n = p / 32;
            let slots = (32 - p % 32).min(end - p);
            let mask = if slots == 32 {
                !0
            } else {
                ((1u64 << (slots * 2)) - 1) << ((p % 32) * 2)
            };
            let value = self.word(OWNER_OFFSET, n) & mask;
            if value != 0 {
                return Some(n * 32 + value.trailing_zeros() as usize / 2);
            }
            p += slots;
        }
        None
    }
    pub fn claim(
        &mut self,
        owner: Owner,
        count: usize,
        alignment: usize,
    ) -> Result<Run, PoolError> {
        if owner == Owner::Control || count == 0 || !alignment.is_power_of_two() {
            return Err(PoolError::Invalid);
        }
        if count > self.config.max_pages {
            return Err(PoolError::Exhausted);
        }
        let mut p = self.config.reserved_pages;
        loop {
            p = self.next_free(p).ok_or(PoolError::Exhausted)?;
            p = p
                .checked_add(self.config.alignment_origin)
                .and_then(|n| n.checked_add(alignment - 1))
                .ok_or(PoolError::Exhausted)?
                & !(alignment - 1);
            p = p
                .checked_sub(self.config.alignment_origin)
                .ok_or(PoolError::Exhausted)?;
            if p > self.config.max_pages - count {
                return Err(PoolError::Exhausted);
            }
            let run = Run { start: p, count };
            if let Some(used) = self.first_occupied(run) {
                p = used + 1;
                continue;
            }
            let committed = self.committed_pages();
            let end = p + count;
            if end > committed {
                if !self.backing.grow_to(end) {
                    return Err(PoolError::Exhausted);
                }
                self.header(0, end as u64);
                self.header(8, !(end as u64));
            }
            if owner == Owner::Store && p < committed {
                // Wasm growth supplies zero pages; recycled runtime bytes do not.
                unsafe {
                    self.backing
                        .zero(p * PAGE_BYTES..end.min(committed) * PAGE_BYTES);
                }
            }
            self.mark(owner, run);
            return Ok(run);
        }
    }
    fn adjacent_boundary(
        &self,
        table: usize,
        summary: usize,
        page: usize,
        forward: bool,
    ) -> Option<usize> {
        let mut n = page / 64;
        let shift = page % 64;
        let mut bits = self.word(table, n)
            & if forward {
                !0u64 << shift
            } else {
                !0u64 >> (63 - shift)
            };
        if bits != 0 {
            return Some(
                n * 64
                    + if forward {
                        bits.trailing_zeros() as usize
                    } else {
                        63 - bits.leading_zeros() as usize
                    },
            );
        }
        if forward {
            n += 1;
        } else if n == 0 {
            return None;
        } else {
            n -= 1;
        }
        loop {
            if n >= BOUNDARY_WORDS {
                return None;
            }
            let shift = n % 64;
            bits = self.word(summary, n / 64)
                & if forward {
                    !0u64 << shift
                } else {
                    !0u64 >> (63 - shift)
                };
            if bits != 0 {
                n = n / 64 * 64
                    + if forward {
                        bits.trailing_zeros() as usize
                    } else {
                        63 - bits.leading_zeros() as usize
                    };
                bits = self.word(table, n);
                return Some(
                    n * 64
                        + if forward {
                            bits.trailing_zeros() as usize
                        } else {
                            63 - bits.leading_zeros() as usize
                        },
                );
            }
            if forward {
                n = (n / 64 + 1) * 64;
            } else if n < 64 {
                return None;
            } else {
                n = n / 64 * 64 - 1;
            }
        }
    }
    pub fn containing(&self, owner: Owner, page: usize) -> Option<Run> {
        if page >= self.committed_pages() || self.owner(page) != owner as u8 {
            return None;
        }
        let start = self.adjacent_boundary(HEAD_OFFSET, HEAD_SUMMARY_OFFSET, page, false)?;
        let end = self.adjacent_boundary(END_OFFSET, END_SUMMARY_OFFSET, page, true)?;
        Some(Run {
            start,
            count: end - start + 1,
        })
    }
    /// Caller supplies the exact currently live run returned by claim. A stale
    /// pointer after reuse violates this unsafe contract (as with GlobalAlloc).
    /// Boundary/owner checks reject partial, double and wrong-owner releases.
    pub unsafe fn release(&mut self, owner: Owner, run: Run) -> Result<(), PoolError> {
        if owner == Owner::Control
            || run.count == 0
            || self.containing(owner, run.start) != Some(run)
        {
            return Err(PoolError::Invalid);
        }
        self.boundary(HEAD_OFFSET, HEAD_SUMMARY_OFFSET, run.start, false);
        self.boundary(
            END_OFFSET,
            END_SUMMARY_OFFSET,
            run.start + run.count - 1,
            false,
        );
        self.owners(run, 0);
        Ok(())
    }
    pub fn contains(&self, owner: Owner, pages: Range<usize>) -> bool {
        if pages.start > pages.end || pages.end > self.committed_pages() {
            return false;
        }
        let mut p = pages.start;
        while p < pages.end {
            let slots = (32 - p % 32).min(pages.end - p);
            let mask = if slots == 32 {
                !0
            } else {
                ((1u64 << (slots * 2)) - 1) << ((p % 32) * 2)
            };
            if self.word(OWNER_OFFSET, p / 32) & mask != EVEN_BITS * owner as u64 & mask {
                return false;
            }
            p += slots;
        }
        true
    }
    /// Check saved authority before any startup recovery writes. The table is
    /// compact, so this scans no old runtime payload or retained object bytes.
    pub fn validate(&self) -> Result<(), PoolError> {
        let pages = self.committed_pages();
        if pages < self.config.reserved_pages
            || pages > self.config.max_pages
            || pages != self.backing.pages()
            || self.read(HEADER_OFFSET + 8) != !(pages as u64)
            || self.read(HEADER_OFFSET + 32) != self.config.max_pages as u64
            || self.read(HEADER_OFFSET + 40) != METADATA_END as u64
            || self.read(HEADER_OFFSET + 48) != self.config.reserved_pages as u64
            || self.read(HEADER_OFFSET + 56) != self.config.alignment_origin as u64
        {
            return Err(PoolError::Corrupt);
        }
        self.installed()?;
        let protected = self.config.protected.unwrap_or(Run { start: 0, count: 0 });
        if self.read(ROOT_BYTES) != protected.start as u64
            || self.read(ROOT_BYTES + 8) != protected.count as u64
        {
            return Err(PoolError::Corrupt);
        }
        let mut active = 0;
        for p in 0..MAX_PAGES {
            let owner = self.owner(p);
            let head = self.bit(HEAD_OFFSET, p);
            let end = self.bit(END_OFFSET, p);
            let control = p < self.config.reserved_pages
                || (p >= protected.start && p < protected.start + protected.count);
            if (control && owner != Owner::Control as u8)
                || (!control && owner == Owner::Control as u8)
                || (p >= pages && owner != 0)
            {
                return Err(PoolError::Corrupt);
            }
            if owner == 0 {
                if active != 0 || head || end {
                    return Err(PoolError::Corrupt);
                }
            } else {
                if head {
                    if active != 0 {
                        return Err(PoolError::Corrupt);
                    }
                    active = owner;
                }
                if active != owner {
                    return Err(PoolError::Corrupt);
                }
                if end {
                    active = 0;
                }
            }
        }
        if active != 0 {
            return Err(PoolError::Corrupt);
        }
        for n in 0..OWNER_WORDS {
            let w = self.word(OWNER_OFFSET, n);
            let free = !(w | (w >> 1)) & EVEN_BITS != 0;
            if (self.word(FREE_OFFSET, n / 64) & (1 << (n % 64)) != 0) != free {
                return Err(PoolError::Corrupt);
            }
        }
        for (table, summary) in [
            (HEAD_OFFSET, HEAD_SUMMARY_OFFSET),
            (END_OFFSET, END_SUMMARY_OFFSET),
        ] {
            for n in 0..BOUNDARY_WORDS {
                if (self.word(summary, n / 64) & (1 << (n % 64)) != 0) != (self.word(table, n) != 0)
                {
                    return Err(PoolError::Corrupt);
                }
            }
        }
        Ok(())
    }
    /// Only a validated quiescent KEEP startup may discard old runtime runs.
    pub fn recover_runtime(&mut self) -> Result<(), PoolError> {
        self.validate()?;
        let mut p = self.config.reserved_pages;
        while p < self.committed_pages() {
            if self.owner(p) == Owner::Runtime as u8 {
                let run = self
                    .containing(Owner::Runtime, p)
                    .ok_or(PoolError::Corrupt)?;
                unsafe {
                    self.release(Owner::Runtime, run)?;
                }
                p += run.count;
            } else {
                p += 1;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    struct Image {
        words: Box<[u64]>,
        pages: usize,
        limit: usize,
        zeros: Vec<Range<usize>>,
    }
    impl Image {
        fn new() -> Self {
            Self {
                words: vec![0; PAGE_BYTES / 8].into_boxed_slice(),
                pages: 1,
                limit: MAX_PAGES,
                zeros: Vec::new(),
            }
        }
    }
    unsafe impl Backing for Image {
        fn control_ptr(&self) -> *mut u8 {
            self.words.as_ptr().cast_mut().cast()
        }
        fn pages(&self) -> usize {
            self.pages
        }
        fn grow_to(&mut self, pages: usize) -> bool {
            if pages > self.limit {
                return false;
            }
            self.pages = self.pages.max(pages);
            true
        }
        unsafe fn zero(&mut self, bytes: Range<usize>) {
            self.zeros.push(bytes);
        }
    }
    const CONFIG: Config = Config {
        reserved_pages: 1,
        max_pages: MAX_PAGES,
        alignment_origin: 0,
        protected: None,
    };
    fn pool() -> Pool<Image> {
        unsafe { Pool::initialize(Image::new(), CONFIG).unwrap() }
    }
    #[test]
    fn runtime_and_store_share_reused_pages_with_exact_run_authority() {
        let mut p = pool();
        let r = p.claim(Owner::Runtime, 3, 1).unwrap();
        let s = p.claim(Owner::Store, 17, 1).unwrap();
        assert_eq!(r, Run { start: 1, count: 3 });
        assert_eq!(s.start, 4);
        assert_eq!(p.containing(Owner::Store, s.start + 16), Some(s));
        assert_eq!(p.containing(Owner::Runtime, s.start), None);
        assert_eq!(
            unsafe { p.release(Owner::Store, r) },
            Err(PoolError::Invalid)
        );
        assert_eq!(
            unsafe {
                p.release(
                    Owner::Runtime,
                    Run {
                        start: r.start,
                        count: 2,
                    },
                )
            },
            Err(PoolError::Invalid)
        );
        unsafe {
            p.release(Owner::Runtime, r).unwrap();
        }
        assert_eq!(
            unsafe { p.release(Owner::Runtime, r) },
            Err(PoolError::Invalid)
        );
        let recycled = p.claim(Owner::Store, 3, 1).unwrap();
        assert_eq!(recycled, r);
        assert_eq!(p.backing.zeros, [PAGE_BYTES..4 * PAGE_BYTES]);
        assert!(p.contains(Owner::Store, 1..21));
        assert!(!p.contains(Owner::Store, 0..1));
        p.validate().unwrap();
    }
    #[test]
    fn failure_preserves_control_and_live_owners() {
        let mut p = pool();
        p.backing.limit = 5;
        let live = p.claim(Owner::Runtime, 4, 1).unwrap();
        assert_eq!(p.backing.pages, 5);
        assert_eq!(p.committed_pages(), p.backing.pages);
        p.validate().unwrap();
        let before = p.backing.words.to_vec();
        assert_eq!(p.claim(Owner::Store, 1, 1), Err(PoolError::Exhausted));
        assert_eq!(p.backing.words.as_ref(), before);
        assert_eq!(p.committed_pages(), p.backing.pages);
        p.validate().unwrap();
        assert_eq!(p.containing(Owner::Runtime, 3), Some(live));
        assert_eq!(p.claim(Owner::Store, 0, 1), Err(PoolError::Invalid));
        assert_eq!(
            p.claim(Owner::Runtime, MAX_PAGES + 1, 1),
            Err(PoolError::Exhausted)
        );
        assert_eq!(p.claim(Owner::Store, 1, 3), Err(PoolError::Invalid));
    }
    #[test]
    fn absolute_alignment_and_addresses_above_four_gib_are_checked() {
        let config = Config {
            alignment_origin: 32,
            ..CONFIG
        };
        let mut p = unsafe { Pool::initialize(Image::new(), config).unwrap() };
        let aligned = p.claim(Owner::Runtime, 1, 64).unwrap();
        assert_eq!((aligned.start + 32) % 64, 0);
        let gap = p.claim(Owner::Runtime, 31, 1).unwrap();
        assert_eq!(gap.start, 1);
        let low = p.claim(Owner::Runtime, 70000, 1).unwrap();
        let high = p.claim(Owner::Store, 17, 1).unwrap();
        assert!(high.address() > u32::MAX as usize);
        assert_eq!(p.containing(Owner::Store, high.start + 8), Some(high));
        unsafe {
            p.release(Owner::Runtime, low).unwrap();
        }
        p.validate().unwrap();
    }
    #[test]
    fn platform_geometry_preserves_absolute_alignment_and_the_free_floor() {
        use crate::profile;
        for alignment in [1, 2, 4, 8, 16, 32, 64, 128, 256, 512] {
            let config = Config {
                reserved_pages: profile::POOL_RESERVED_PAGES,
                max_pages: profile::POOL_MAX_PAGES,
                alignment_origin: profile::CONTROL_BASE / PAGE_BYTES,
                protected: Some(Run {
                    start: profile::BOOTSTRAP_PAGE,
                    count: 1,
                }),
            };
            let mut p = unsafe { Pool::initialize(Image::new(), config).unwrap() };
            assert_eq!(p.committed_pages(), 225);
            let run = p.claim(Owner::Runtime, 1, alignment).unwrap();
            let absolute = profile::CONTROL_BASE + run.address();
            assert_eq!(absolute % (alignment * PAGE_BYTES), 0);
            assert_ne!(run.start, profile::BOOTSTRAP_PAGE);
            assert_eq!(p.containing(Owner::Control, 224), config.protected);
            p.validate().unwrap();
        }
    }
    #[test]
    fn dense_store_can_exceed_four_gib_without_alignment_holes() {
        let mut p = pool();
        for i in 0..3900 {
            let run = p.claim(Owner::Store, 17, 1).unwrap();
            assert_eq!(run.start, 1 + i * 17);
        }
        assert_eq!(p.committed_pages(), 1 + 3900 * 17);
        assert!(p.committed_pages() * PAGE_BYTES > 4usize << 30);
        p.validate().unwrap();
    }
    #[test]
    fn validated_keep_recovery_changes_only_runtime_metadata() {
        let mut p = pool();
        p.install_store().unwrap();
        let r = p.claim(Owner::Runtime, 67, 1).unwrap();
        let s = p.claim(Owner::Store, 17, 1).unwrap();
        let r2 = p.claim(Owner::Runtime, 2, 1).unwrap();
        let before_pages = p.backing.pages;
        let before_zeros = p.backing.zeros.clone();
        p.recover_runtime().unwrap();
        assert_eq!(p.containing(Owner::Store, s.start + 4), Some(s));
        assert_eq!(p.containing(Owner::Runtime, r.start), None);
        assert_eq!(p.containing(Owner::Runtime, r2.start), None);
        assert_eq!(p.backing.pages, before_pages);
        assert_eq!(p.backing.zeros, before_zeros);
        assert!(p.installed().unwrap());
        assert_eq!(p.claim(Owner::Runtime, 67, 1).unwrap(), r);
        p.validate().unwrap();
    }
    #[test]
    fn corrupt_saved_bounds_reject_before_recovery_writes() {
        let mut p = pool();
        p.claim(Owner::Runtime, 5, 1).unwrap();
        p.header(8, 0);
        let before = p.backing.words.to_vec();
        assert_eq!(p.recover_runtime(), Err(PoolError::Corrupt));
        assert_eq!(p.backing.words.as_ref(), before);
    }
    #[test]
    fn boundaries_and_summaries_cross_multiple_words() {
        let mut p = pool();
        let a = p.claim(Owner::Store, 4101, 1).unwrap();
        let b = p.claim(Owner::Store, 19, 1).unwrap();
        for n in [a.start, a.start + 63, a.start + 4096, a.start + a.count - 1] {
            assert_eq!(p.containing(Owner::Store, n), Some(a));
        }
        assert_eq!(p.containing(Owner::Store, b.start), Some(b));
        unsafe {
            p.release(Owner::Store, a).unwrap();
        }
        assert_eq!(p.claim(Owner::Runtime, a.count, 1).unwrap(), a);
        p.validate().unwrap();
    }
    #[test]
    fn repeated_interleaved_claim_release_has_no_temporal_overlap() {
        let mut p = pool();
        let mut live = Vec::<(Owner, Run)>::new();
        let mut rng = 173u64;
        for step in 0..2000 {
            rng ^= rng << 13;
            rng ^= rng >> 7;
            rng ^= rng << 17;
            if !live.is_empty() && rng & 3 == 0 {
                let (owner, run) = live.swap_remove(rng as usize % live.len());
                unsafe {
                    p.release(owner, run).unwrap();
                }
            } else {
                let owner = if step % 3 == 0 {
                    Owner::Store
                } else {
                    Owner::Runtime
                };
                let run = p
                    .claim(
                        owner,
                        1 + (rng as usize % 37),
                        1 << ((rng >> 12) as usize % 4),
                    )
                    .unwrap();
                for (_, other) in &live {
                    assert!(
                        run.start + run.count <= other.start
                            || other.start + other.count <= run.start
                    );
                }
                live.push((owner, run));
            }
        }
        for (owner, run) in live {
            unsafe {
                p.release(owner, run).unwrap();
            }
        }
        assert_eq!(p.allocated_pages(Owner::Runtime), 0);
        assert_eq!(p.allocated_pages(Owner::Store), 0);
        p.validate().unwrap();
    }
    #[test]
    fn native_growth_can_relocate_control_without_stale_table_pointers() {
        struct Moving {
            words: Vec<u64>,
        }
        unsafe impl Backing for Moving {
            fn control_ptr(&self) -> *mut u8 {
                self.words.as_ptr().cast_mut().cast()
            }
            fn pages(&self) -> usize {
                self.words.len() * 8 / PAGE_BYTES
            }
            fn grow_to(&mut self, pages: usize) -> bool {
                let mut moved = vec![0; pages * PAGE_BYTES / 8];
                moved[..self.words.len()].copy_from_slice(&self.words);
                self.words = moved;
                true
            }
            unsafe fn zero(&mut self, r: Range<usize>) {
                unsafe {
                    ptr::write_bytes(self.control_ptr().add(r.start), 0, r.len());
                }
            }
        }
        let mut p = unsafe {
            Pool::initialize(
                Moving { words: Vec::new() },
                Config {
                    max_pages: 128,
                    ..CONFIG
                },
            )
            .unwrap()
        };
        let first = p.claim(Owner::Store, 3, 1).unwrap();
        let second = p.claim(Owner::Store, 5, 1).unwrap();
        assert_eq!(first.start, 1);
        assert_eq!(second.start, 4);
        p.validate().unwrap();
    }
}

#[cfg(test)]
mod protected_tests {
    use super::*;
    #[test]
    fn protected_bootstrap_hole_never_becomes_a_payload_run() {
        struct Image {
            words: Box<[u64]>,
            pages: usize,
        }
        unsafe impl Backing for Image {
            fn control_ptr(&self) -> *mut u8 {
                self.words.as_ptr().cast_mut().cast()
            }
            fn pages(&self) -> usize {
                self.pages
            }
            fn grow_to(&mut self, n: usize) -> bool {
                self.pages = self.pages.max(n);
                true
            }
            unsafe fn zero(&mut self, _: Range<usize>) {}
        }
        let config = Config {
            reserved_pages: 1,
            max_pages: MAX_PAGES,
            alignment_origin: 32,
            protected: Some(Run {
                start: 224,
                count: 1,
            }),
        };
        let mut p = unsafe {
            Pool::initialize(
                Image {
                    words: vec![0; PAGE_BYTES / 8].into_boxed_slice(),
                    pages: 1,
                },
                config,
            )
            .unwrap()
        };
        assert_eq!(p.committed_pages(), 225);
        let low = p.claim(Owner::Runtime, 223, 1).unwrap();
        let high = p.claim(Owner::Store, 17, 1).unwrap();
        assert_eq!(low.start, 1);
        assert_eq!(high.start, 225);
        p.recover_runtime().unwrap();
        assert_eq!(
            p.containing(Owner::Control, 224),
            Some(Run {
                start: 224,
                count: 1
            })
        );
        assert_eq!(p.containing(Owner::Store, high.start), Some(high));
        p.validate().unwrap();
    }
}
