//! Query-only admission for the actual native sparse bounds adapter.
//! This creates no ResourceBacking implementation or payload/growth authority.
use super::*;
use crate::page_pool;
use crate::page_pool::{VecBounds, RetainedBounds, native_pool_config};

extern_spec! {
    impl usize {
        #[requires(rhs > 0usize)]
        #[ensures(result@ == (self@ + rhs@ - 1) / rhs@)]
        const fn div_ceil(self, rhs: usize) -> usize;
    }
}

#[logic(open(in super::super))]
pub(in crate::page_pool) fn query_bound(bounds: VecBounds, permission: Perm<*const [u8]>) -> bool {
    pearlite! { permission.val_unsized()@.len() == (PAGE_BYTES - ROOT_BYTES)@
        && permission.ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 == bounds.pointer }
}

#[logic(open(in super::super))]
pub(in crate::page_pool) fn admitted(bounds: VecBounds, permission: Perm<*const [u8]>) -> bool {
    pearlite! { query_bound(bounds, permission) && 1usize <= bounds.pages
        && bounds.pages <= MAX_PAGES
        && (control_words(permission))[HEADER_OFFSET@ / 8] == bounds.pages as u64 }
}

#[logic(open(in super::super))]
fn byte_window(bounds: VecBounds, words: Seq<u64>, bytes: Range<usize>) -> bool {
    pearlite! { bytes.start <= bytes.end && bytes.end@ <= bounds.pages@ * PAGE_BYTES@
        && (bytes.end <= ROOT_BYTES || (PAGE_BYTES <= bytes.start
            && (forall<q: usize> bytes.start@ / PAGE_BYTES@ <= q@
                && q@ < (bytes.end@ + PAGE_BYTES@ - 1) / PAGE_BYTES@ ==> owner_bits(words, q) == 2u64))) }
}

#[erasure(native_pool_config)]
#[ensures(result.reserved_pages == 1usize && result.max_pages == MAX_PAGES)]
#[ensures(result.alignment_origin == 0usize && result.protected == None)]
fn config_query() -> Config {
    page_pool::Config {
        reserved_pages: 1,
        max_pages: page_pool::MAX_PAGES,
        alignment_origin: 0,
        protected: None,
    }
}

impl VecBounds {
    #[erasure(<VecBounds as Backing>::control_ptr)]
    #[ensures(result == self.pointer)]
    fn base_query(&self) -> *mut u8 { self.pointer }

    #[erasure(<VecBounds as Backing>::pages)]
    #[ensures(result == self.pages)]
    fn pages_query(&self) -> usize { self.pages }

    #[erasure(VecBounds::pool)]
    #[ensures(result.backing.pointer == self.pointer && result.backing.pages == self.pages)]
    #[ensures(result.config.reserved_pages == 1usize && result.config.max_pages == MAX_PAGES)]
    fn pool_query(self) -> Pool<Self> {
        unsafe { Pool::attach_query(self, config_query()) }
    }

    #[erasure(<VecBounds as RetainedBounds>::contains)]
    #[requires(admitted(*self, **metadata))]
    #[ensures(result == byte_window(*self, control_words(**metadata), bytes))]
    pub(in crate::page_pool) fn contains_query(&self, bytes: Range<usize>, metadata: Ghost<&Perm<*const [u8]>>) -> bool {
        if bytes.start > bytes.end || bytes.end > self.pages * page_pool::PAGE_BYTES {
            return false;
        }
        if bytes.end <= page_pool::ROOT_BYTES {
            return true;
        }
        if bytes.start < page_pool::PAGE_BYTES {
            return false;
        }
        if self.pages > page_pool::MAX_PAGES || self.pool_query().committed_query(metadata) != self.pages {
            return false;
        }
        let end_page = bytes.end.div_ceil(page_pool::PAGE_BYTES);
        self.pool_query().contains_query(
            page_pool::Owner::Store,
            bytes.start / page_pool::PAGE_BYTES..end_page,
            metadata,
        )
    }
}

impl Pool<VecBounds> {
    #[erasure(Pool::<VecBounds>::attach)]
    #[ensures(result.backing.pointer == backing.pointer && result.backing.pages == backing.pages)]
    #[ensures(result.config == config)]
    unsafe fn attach_query(backing: VecBounds, config: Config) -> Self {
        Self { backing, config }
    }

    // Explicit physical TCB: same read_unaligned bridge as the core, restricted
    // to this real Copy query adapter and its separately supplied metadata token.
    #[trusted]
    #[erasure(Pool::<VecBounds>::read)]
    #[requires(query_bound(self.backing, **metadata))]
    #[requires(ROOT_BYTES <= offset && offset@ % 8 == 0 && offset <= PAGE_BYTES - 8usize)]
    #[ensures(result == (control_words(**metadata))[offset@ / 8])]
    fn read_query(&self, offset: usize, metadata: Ghost<&Perm<*const [u8]>>) -> u64 {
        unsafe { ptr::read_unaligned(self.backing.control_ptr().add(offset).cast::<u64>()) }
    }

    #[erasure(Pool::<VecBounds>::word)]
    #[requires(query_bound(self.backing, **metadata))]
    #[requires(ROOT_BYTES <= table && table@ % 8 == 0 && table <= PAGE_BYTES - 8usize)]
    #[requires(n@ <= (PAGE_BYTES@ - 8 - table@) / 8)]
    #[ensures(result == word_at(control_words(**metadata), table, n))]
    fn word_query(&self, table: usize, n: usize, metadata: Ghost<&Perm<*const [u8]>>) -> u64 {
        self.read_query(table + n * 8, metadata)
    }

    #[erasure(Pool::<VecBounds>::committed_pages)]
    #[requires(query_bound(self.backing, **metadata))]
    #[ensures(result == (control_words(**metadata))[HEADER_OFFSET@ / 8] as usize)]
    fn committed_query(&self, metadata: Ghost<&Perm<*const [u8]>>) -> usize {
        self.read_query(HEADER_OFFSET, metadata) as usize
    }

    #[erasure(Pool::<VecBounds>::contains)]
    #[bitwise_proof]
    #[requires(query_bound(self.backing, **metadata))]
    #[requires(super::committed_model(control_words(**metadata)) <= MAX_PAGES)]
    #[ensures(result == (pages.start <= pages.end
        && pages.end <= super::committed_model(control_words(**metadata))
        && super::all_owned(control_words(**metadata), pages.start, pages.end, owner as u64)))]
    fn contains_query(&self, owner: Owner, pages: Range<usize>, metadata: Ghost<&Perm<*const [u8]>>) -> bool {
        let image = snapshot!(control_words(**metadata));
        if pages.start > pages.end || pages.end > self.committed_query(metadata) {
            return false;
        }
        let mut p = pages.start;
        #[invariant(pages.start <= p && p <= pages.end)]
        #[invariant(super::all_owned(*image, pages.start, p, owner as u64))]
        #[variant(pages.end@ - p@)]
        while p < pages.end {
            let slots = (32 - p % 32).min(pages.end - p);
            let mask = if slots == 32 {
                !0
            } else {
                ((1u64 << (slots * 2)) - 1) << ((p % 32) * 2)
            };
            let modeled_word = snapshot!(word_at(*image, OWNER_OFFSET, div32(p)));
            let matches = ghost! {
                let word = modeled_word.into_ghost().into_inner();
                let matches = chunk_matches(word, p % 32, slots, owner as u8);
                super::range_match_correspondence(image, p, slots, owner as u8, word, matches);
                matches
            };
            proof_assert!(*matches == (*modeled_word & mask == EVEN_BITS * owner as u64 & mask));
            if self.word_query(OWNER_OFFSET, p / 32, metadata) & mask != EVEN_BITS * owner as u64 & mask {
                return false;
            }
            p += slots;
        }
        true
    }
}

#[requires(admitted(bounds, **metadata))]
#[requires(byte_window(bounds, control_words(**metadata), bytes))]
#[ensures(result)]
fn admitted_client(bounds: VecBounds, bytes: Range<usize>, metadata: Ghost<&Perm<*const [u8]>>) -> bool {
    bounds.contains_query(bytes, metadata)
}

// Isolate packed-word geometry from the owning byte/permission context.
#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*before) && well_sized(*after))]
#[requires(forall<i> 0 <= i && i < before.len()
    && i != (HEADER_OFFSET + 16usize)@ / 8 && i != (HEADER_OFFSET + 24usize)@ / 8
    ==> after[i] == before[i])]
#[ensures(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) == owner_bits(*before, q))]
pub(in crate::page_pool) fn installation_owner_frame(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>) {
    proof_assert!(forall<n: usize> n < div32(MAX_PAGES) ==>
        word_at(*after, OWNER_OFFSET, n) == word_at(*before, OWNER_OFFSET, n));
    super::super::owner_region_frame(before, after);
}

#[check(ghost)]
#[requires(bytes.end > ROOT_BYTES && PAGE_BYTES <= bytes.start)]
#[requires(bytes.start@ / PAGE_BYTES@ <= page@)]
#[requires(page@ < (bytes.end@ + PAGE_BYTES@ - 1) / PAGE_BYTES@)]
#[requires(owner_bits(*words, page) != 2u64)]
#[ensures(!byte_window(bounds, *words, bytes))]
pub(in crate::page_pool) fn rejecting_page(bounds: VecBounds, words: Snapshot<Seq<u64>>,
    bytes: Range<usize>, page: usize) {}

#[check(ghost)]
#[requires(bytes.start <= bytes.end && bytes.end@ <= bounds.pages@ * PAGE_BYTES@)]
#[requires(PAGE_BYTES <= bytes.start)]
#[requires(bytes.start@ / PAGE_BYTES@ == page@)]
#[requires((bytes.end@ + PAGE_BYTES@ - 1) / PAGE_BYTES@ == page@ + 1)]
#[requires(owner_bits(*words, page) == 2u64)]
#[ensures(byte_window(bounds, *words, bytes))]
pub(in crate::page_pool) fn single_store_page(bounds: VecBounds, words: Snapshot<Seq<u64>>,
    bytes: Range<usize>, page: usize) {
    proof_assert!(forall<q: usize> page@ <= q@ && q@ < page@ + 1 ==> q == page);
}
