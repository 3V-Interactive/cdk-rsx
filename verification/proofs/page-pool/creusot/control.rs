//! Erasure-linked proof of the production control-table operations.
//! `read` and `write` are trusted raw-pointer bridges. `provider` declares
//! the separate, conditional physical-observation boundary. Original staged
//! methods are erasure targets and are never called by these verified methods.
use super::*;
use creusot_std::{ghost::Perm, logic::Seq, prelude::*, std::ptr::{SizedPointerExt, PtrAddExt}};

// Actual metadata-only byte permission. A borrowed owner supplies the token;
// the receiver relation binds both its base and its actual count observation.
// The root prefix is not inside this mutable permission.
struct PhysicalState<'p> {
    control: &'p mut Perm<*const [u8]>,
    pages: usize,
    // Conservative ghost bookkeeping, meaningful only while the caller retains
    // exclusive payload authority. A handout invalidates its pages before use.
    clean: Seq<bool>,
    zeroes: Seq<(usize, usize)>,
}


#[path="copy_fill.rs"] mod copy_fill;
#[path="provider.rs"] pub(super) mod provider;
#[path="boundary_bits.rs"] mod boundary_bits;
#[path="lookup.rs"] mod lookup;

#[path="initialize.rs"] mod initialize;
#[path="lifecycle.rs"] mod lifecycle;
#[path="claim.rs"] mod claim;
#[path="bit_queries.rs"] mod bit_queries;
#[path="queries.rs"] mod queries;
#[path="updates.rs"] mod updates;
#[path="partition.rs"] mod partition;
#[path="free_bits.rs"] mod free_bits;
#[path="free_queries.rs"] mod free_queries;
#[path="equality.rs"] mod equality;
#[path="validation_helpers.rs"] mod validation_helpers;
#[path="validation.rs"] mod validation;

// Ownership covers metadata bytes only. The word view decodes unaligned little-
// endian bytes and uses zero padding for indices below ROOT_BYTES/8; that padding
// is not a model of Store root contents. Root byte loans are separate resources.
// Receiver identity includes both the actual base and its independent page count.
// Raw load/store semantics remain the explicitly listed physical primitives.
#[logic(open(self))]
fn pool_key<B: provider::ResourceBacking>(pool: Pool<B>) -> (*mut u8, usize) {
    (provider::backing_key(pool.backing), provider::backing_pages(pool.backing))
}

#[logic(open(self))]
fn control_words(permission: Perm<*const [u8]>) -> Seq<u64> {
    pearlite! { Seq::create(ROOT_BYTES@ / 8 + permission.val_unsized()@.len() / 8,
        |i: Int| if i < ROOT_BYTES@ / 8 { 0u64 } else {
            decode_word(permission.val_unsized()@, i * 8 - ROOT_BYTES@)
        }) }
}

#[logic(open(self))]
fn decode_word(bytes: Seq<u8>, start: Int) -> u64 {
    (bytes[start] as u64)
        | ((bytes[start + 1] as u64) << 8usize)
        | ((bytes[start + 2] as u64) << 16usize)
        | ((bytes[start + 3] as u64) << 24usize)
        | ((bytes[start + 4] as u64) << 32usize)
        | ((bytes[start + 5] as u64) << 40usize)
        | ((bytes[start + 6] as u64) << 48usize)
        | ((bytes[start + 7] as u64) << 56usize)
}

#[logic(open(self))]
fn bound<B: provider::ResourceBacking>(pool: Pool<B>, permission: Perm<*const [u8]>) -> bool {
    pearlite! { permission.val_unsized()@.len() == (PAGE_BYTES - ROOT_BYTES)@
        && permission.ward().thin().offset_logic(-ROOT_BYTES@) as *mut u8 == pool_key(pool).0 }
}

#[logic(open(self))]
fn well_sized(words: Seq<u64>) -> bool {
    pearlite! { words.len() == PAGE_BYTES@ / 8 }
}

#[logic(open(self))]
fn word_at(words: Seq<u64>, table: usize, n: usize) -> u64 {
    pearlite! { words[table@ / 8 + n@] }
}

#[logic(open(self))]
fn div32(x: usize) -> usize { x >> 5usize }
#[logic(open(self))]
fn mod32(x: usize) -> usize { x & 31usize }
#[logic(open(self))]
fn div64(x: usize) -> usize { x >> 6usize }
#[logic(open(self))]
fn mod64(x: usize) -> usize { x & 63usize }
#[logic(open(self))]
fn div4096(x: usize) -> usize { x >> 12usize }
#[logic(open(self))]
fn owner_bits(words: Seq<u64>, page: usize) -> u64 {
    (word_at(words, OWNER_OFFSET, div32(page)) >> (mod32(page) * 2usize)) & 3u64
}

#[logic(open(self))]
fn has_free(owners: u64) -> bool {
    !(owners | (owners >> 1i32)) & EVEN_BITS != 0u64
}

#[logic(open(self))]
fn free_bit(words: Seq<u64>, n: usize) -> bool {
    word_at(words, FREE_OFFSET, div64(n)) & (1u64 << mod64(n)) != 0u64
}

#[logic(open(self))]
fn free_consistent(words: Seq<u64>) -> bool {
    pearlite! { forall<n: usize> n < OWNER_WORDS ==> free_bit(words, n) == has_free(word_at(words, OWNER_OFFSET, n)) }
}

// This pure bitvector lemma is proved, not assumed. It states the exact frame
// property needed by each iteration of the production multiword update.
#[check(ghost)]
#[bitwise_proof]
#[requires(offset < 32usize && 0usize < slots && slots <= 32usize - offset && owner <= 3u8)]
#[ensures(result == (old & !(if slots * 2usize == 64usize { !0u64 } else {
    ((1u64 << (slots * 2usize)) - 1u64) << (offset * 2usize)
})) | ((EVEN_BITS * owner as u64) & (if slots * 2usize == 64usize { !0u64 } else {
    ((1u64 << (slots * 2usize)) - 1u64) << (offset * 2usize)
})))]
#[ensures(forall<q: usize> q < 32usize ==> ((result >> (q * 2usize)) & 3u64) ==
    if offset <= q && q < offset + slots { owner as u64 }
    else { (old >> (q * 2usize)) & 3u64 })]
fn owner_chunk(old: u64, offset: usize, slots: usize, owner: u8) -> u64 {
    let bits = slots * 2usize;
    let mask = if bits == 64usize { !0 } else { ((1u64 << bits) - 1) << (offset * 2usize) };
    let pattern = EVEN_BITS * owner as u64;
    (old & !mask) | (pattern & mask)
}

#[check(ghost)]
#[bitwise_proof]
fn admitted_owner_update_exists() {
    let full = owner_chunk(0, 0, 32, 3);
    proof_assert!(full == !0u64);
    let empty = owner_chunk(full, 0, 32, 0);
    proof_assert!(empty == 0u64);
}

// A checked client of the public production installation operation. It obtains
// the installation guarantee while preserving every ownership-table word.
#[requires(well_sized(control_words(**words)))]
    #[requires(bound(*pool, **words))]
#[requires((control_words(**words))[(HEADER_OFFSET + 16usize)@ / 8] == 0u64)]
#[requires((control_words(**words))[(HEADER_OFFSET + 24usize)@ / 8] == !0u64)]
#[ensures(result == Ok(()))]
#[ensures((control_words(^*words))[(HEADER_OFFSET + 16usize)@ / 8] == 1u64)]
#[ensures(forall<i> OWNER_OFFSET@ / 8 <= i && i < METADATA_END@ / 8 ==> (control_words(^*words))[i] == (control_words(**words))[i])]
pub fn install_client<B: Backing + provider::ResourceBacking>(pool: &mut Pool<B>, words: Ghost<&mut Perm<*const [u8]>>) -> Result<(), PoolError> {
    pool.install_store_proof(words)
}

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    // TCB: the ghost sequence describes the exclusively owned control page;
    // valid aligned offsets read its little-endian u64 word without side effects.
    #[trusted]
    #[check(terminates)]
    #[erasure(Pool::<B>::read)]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(ROOT_BYTES <= offset && offset@ % 8 == 0 && offset <= PAGE_BYTES - 8usize)]
    #[ensures(result == (control_words(**words))[offset@ / 8])]
    fn read_proof(&self, offset: usize, words: Ghost<&Perm<*const [u8]>>) -> u64 {
        unsafe { ptr::read_unaligned(self.backing.control_ptr().add(offset).cast::<u64>()) }
    }

    // TCB: a write changes exactly the addressed u64 of the same control page.
    #[trusted]
    #[check(terminates)]
    #[erasure(Pool::<B>::write)]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(ROOT_BYTES <= offset && offset@ % 8 == 0 && offset <= PAGE_BYTES - 8usize)]
    #[ensures(well_sized(control_words(^*words)))]
    #[ensures(pool_key(^self) == pool_key(*self))]
    #[ensures(provider::backing_payload((^self).backing) == provider::backing_payload(self.backing))]
    #[ensures(provider::backing_end((^self).backing) == provider::backing_end(self.backing))]
    #[ensures((^*words).ward() == (**words).ward())]
    #[ensures(bound(^self, ^*words))]
    #[ensures((control_words(^*words))[offset@ / 8] == value)]
    #[ensures(control_words(^*words) == control_words(**words).set(offset@ / 8, value))]
    #[ensures(forall<i> 0 <= i && i < (control_words(**words)).len() && i != offset@ / 8 ==> (control_words(^*words))[i] == (control_words(**words))[i])]
    #[ensures((^self).config == self.config)]
    fn write_proof(&mut self, offset: usize, value: u64, words: Ghost<&mut Perm<*const [u8]>>) {
        unsafe {
            ptr::write_unaligned(self.backing.control_ptr().add(offset).cast::<u64>(), value);
        }
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::word)]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(ROOT_BYTES <= table && table@ % 8 == 0 && table <= PAGE_BYTES - 8usize)]
    #[requires(n@ <= (PAGE_BYTES@ - 8 - table@) / 8)]
    #[ensures(result == word_at(control_words(**words), table, n))]
    fn word_proof(&self, table: usize, n: usize, words: Ghost<&Perm<*const [u8]>>) -> u64 {
        self.read_proof(table + n * 8, words)
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::set)]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(ROOT_BYTES <= table && table@ % 8 == 0 && table <= PAGE_BYTES - 8usize)]
    #[requires(n@ <= (PAGE_BYTES@ - 8 - table@) / 8)]
    #[ensures(well_sized(control_words(^*words)))]
    #[ensures(pool_key(^self) == pool_key(*self))]
    #[ensures(provider::backing_payload((^self).backing) == provider::backing_payload(self.backing))]
    #[ensures(provider::backing_end((^self).backing) == provider::backing_end(self.backing))]
    #[ensures((^*words).ward() == (**words).ward())]
    #[ensures(bound(^self, ^*words))]
    #[ensures(word_at(control_words(^*words), table, n) == value)]
    #[ensures(control_words(^*words) == control_words(**words).set(table@ / 8 + n@, value))]
    #[ensures(table == OWNER_OFFSET && n < OWNER_WORDS ==> forall<q: usize> q < FREE_WORDS ==>
        word_at(control_words(^*words), FREE_OFFSET, q) == word_at(control_words(**words), FREE_OFFSET, q))]
    #[ensures(forall<i> 0 <= i && i < (control_words(**words)).len() && i != table@ / 8 + n@ ==> (control_words(^*words))[i] == (control_words(**words))[i])]
    #[ensures((^self).config == self.config)]
    fn set_proof(&mut self, table: usize, n: usize, value: u64, mut words: Ghost<&mut Perm<*const [u8]>>) {
        self.write_proof(table + n * 8, value, ghost!(&mut **words));
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::committed_pages)]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[ensures(result == (control_words(**words))[HEADER_OFFSET@ / 8] as usize)]
    pub fn committed_pages_proof(&self, words: Ghost<&Perm<*const [u8]>>) -> usize {
        self.read_proof(HEADER_OFFSET, words) as usize
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::header)]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(n@ % 8 == 0 && n <= 56usize)]
    #[ensures(well_sized(control_words(^*words)))]
    #[ensures(pool_key(^self) == pool_key(*self))]
    #[ensures(provider::backing_payload((^self).backing) == provider::backing_payload(self.backing))]
    #[ensures(provider::backing_end((^self).backing) == provider::backing_end(self.backing))]
    #[ensures((^*words).ward() == (**words).ward())]
    #[ensures(bound(^self, ^*words))]
    #[ensures((control_words(^*words))[HEADER_OFFSET@ / 8 + n@ / 8] == value)]
    #[ensures(control_words(^*words) == control_words(**words).set(HEADER_OFFSET@ / 8 + n@ / 8, value))]
    #[ensures(forall<i> 0 <= i && i < (control_words(**words)).len() && i != HEADER_OFFSET@ / 8 + n@ / 8 ==> (control_words(^*words))[i] == (control_words(**words))[i])]
    #[ensures((^self).config == self.config)]
    fn header_proof(&mut self, n: usize, value: u64, words: Ghost<&mut Perm<*const [u8]>>) {
        self.write_proof(HEADER_OFFSET + n, value, words);
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::installed)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[ensures(match result {
        Ok(installed) => (control_words(**words))[(HEADER_OFFSET + 16usize)@ / 8] <= 1u64
            && (control_words(**words))[(HEADER_OFFSET + 24usize)@ / 8] == !(control_words(**words))[(HEADER_OFFSET + 16usize)@ / 8]
            && installed == ((control_words(**words))[(HEADER_OFFSET + 16usize)@ / 8] != 0u64),
        Err(e) => e == PoolError::Corrupt
            && ((control_words(**words))[(HEADER_OFFSET + 16usize)@ / 8] > 1u64
                || (control_words(**words))[(HEADER_OFFSET + 24usize)@ / 8] != !(control_words(**words))[(HEADER_OFFSET + 16usize)@ / 8]),
    })]
    pub fn installed_proof(&self, words: Ghost<&Perm<*const [u8]>>) -> Result<bool, PoolError> {
        let n = self.read_proof(HEADER_OFFSET + 16, words);
        if n > 1 || self.read_proof(HEADER_OFFSET + 24, words) != !n {
            return Err(PoolError::Corrupt);
        }
        Ok(n != 0)
    }

    #[erasure(Pool::<B>::install_store)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[ensures(well_sized(control_words(^*words)))]
    #[ensures(pool_key(^self) == pool_key(*self))]
    #[ensures(provider::backing_payload((^self).backing) == provider::backing_payload(self.backing))]
    #[ensures(provider::backing_end((^self).backing) == provider::backing_end(self.backing))]
    #[ensures((^*words).ward() == (**words).ward())]
    #[ensures(bound(^self, ^*words))]
    #[ensures(match result {
        Ok(()) => (control_words(**words))[(HEADER_OFFSET + 16usize)@ / 8] == 0u64
            && (control_words(**words))[(HEADER_OFFSET + 24usize)@ / 8] == !0u64
            && (control_words(^*words))[(HEADER_OFFSET + 16usize)@ / 8] == 1u64
            && (control_words(^*words))[(HEADER_OFFSET + 24usize)@ / 8] == !1u64,
        Err(e) => control_words(^*words) == control_words(**words)
            && (e == PoolError::Invalid || e == PoolError::Corrupt)
            && ((control_words(**words))[(HEADER_OFFSET + 16usize)@ / 8] != 0u64
                || (control_words(**words))[(HEADER_OFFSET + 24usize)@ / 8] != !0u64),
    })]
    #[ensures(forall<i> 0 <= i && i < (control_words(**words)).len()
        && i != (HEADER_OFFSET + 16usize)@ / 8 && i != (HEADER_OFFSET + 24usize)@ / 8
        ==> (control_words(^*words))[i] == (control_words(**words))[i])]
    pub fn install_store_proof(&mut self, mut words: Ghost<&mut Perm<*const [u8]>>) -> Result<(), PoolError> {
        if self.installed_proof(ghost!(&**words))? {
            return Err(PoolError::Invalid);
        }
        self.header_proof(16, 1, ghost!(&mut **words));
        self.header_proof(24, !1, ghost!(&mut **words));
        Ok(())
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::owner)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(page < MAX_PAGES)]
    #[ensures(result == ((word_at(control_words(**words), OWNER_OFFSET, div32(page)) >> ((mod32(page)) * 2usize)) & 3u64) as u8)]
    #[ensures(result <= 3u8)]
    #[ensures(result as u64 == owner_bits(control_words(**words), page))]
    fn owner_proof(&self, page: usize, words: Ghost<&Perm<*const [u8]>>) -> u8 {
        ((self.word_proof(OWNER_OFFSET, page / 32, words) >> ((page % 32) * 2)) & 3) as u8
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::bit)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(table == HEAD_OFFSET || table == END_OFFSET)]
    #[requires(page < MAX_PAGES)]
    #[ensures(result == (word_at(control_words(**words), table, div64(page)) & (1u64 << (mod64(page))) != 0u64))]
    fn bit_proof(&self, table: usize, page: usize, words: Ghost<&Perm<*const [u8]>>) -> bool {
        self.word_proof(table, page / 64, words) & (1 << (page % 64)) != 0
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::boundary)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires((table == HEAD_OFFSET && summary == HEAD_SUMMARY_OFFSET) || (table == END_OFFSET && summary == END_SUMMARY_OFFSET))]
    #[requires(page < MAX_PAGES)]
    #[ensures(well_sized(control_words(^*words)))]
    #[ensures(pool_key(^self) == pool_key(*self))]
    #[ensures(provider::backing_payload((^self).backing) == provider::backing_payload(self.backing))]
    #[ensures(provider::backing_end((^self).backing) == provider::backing_end(self.backing))]
    #[ensures((^*words).ward() == (**words).ward())]
    #[ensures(bound(^self, ^*words))]
    #[ensures((word_at(control_words(^*words), table, div64(page)) & (1u64 << (mod64(page))) != 0u64) == value)]
    #[ensures((word_at(control_words(^*words), summary, div4096(page)) & (1u64 << (mod64(div64(page)))) != 0u64) == (word_at(control_words(^*words), table, div64(page)) != 0u64))]
    #[ensures(word_at(control_words(^*words), table, div64(page)) == if value {
        word_at(control_words(**words), table, div64(page)) | (1u64 << mod64(page))
    } else { word_at(control_words(**words), table, div64(page)) & !(1u64 << mod64(page)) })]
    #[ensures(word_at(control_words(^*words), summary, div4096(page)) == if word_at(control_words(^*words), table, div64(page)) != 0u64 {
        word_at(control_words(**words), summary, div4096(page)) | (1u64 << mod64(div64(page)))
    } else { word_at(control_words(**words), summary, div4096(page)) & !(1u64 << mod64(div64(page))) })]
    #[ensures(forall<i> 0 <= i && i < (control_words(**words)).len() && i != table@ / 8 + page@ / 64 && i != summary@ / 8 + page@ / 4096 ==> (control_words(^*words))[i] == (control_words(**words))[i])]
    #[ensures((^self).config == self.config)]
    fn boundary_proof(&mut self, table: usize, summary: usize, page: usize, value: bool, mut words: Ghost<&mut Perm<*const [u8]>>) {
        let summary_before = snapshot!(word_at(control_words(**words), summary, div4096(page)));
        let n = page / 64;
        let mask = 1 << (page % 64);
        let old = self.word_proof(table, n, ghost!(&**words));
        let new = if value { old | mask } else { old & !mask };
        self.set_proof(table, n, new, ghost!(&mut **words));
        let sn = n / 64;
        let sb = 1 << (n % 64);
        proof_assert!(sn == div4096(page));
        proof_assert!(summary@ / 8 + sn@ != table@ / 8 + n@);
        let old = self.word_proof(summary, sn, ghost!(&**words));
        proof_assert!(old == *summary_before);
        self.set_proof(summary, sn, if new != 0 { old | sb } else { old & !sb }, ghost!(&mut **words));
    }

    #[check(terminates)]
    #[erasure(Pool::<B>::free_summary)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(n < OWNER_WORDS)]
    #[ensures(well_sized(control_words(^*words)))]
    #[ensures(pool_key(^self) == pool_key(*self))]
    #[ensures(provider::backing_payload((^self).backing) == provider::backing_payload(self.backing))]
    #[ensures(provider::backing_end((^self).backing) == provider::backing_end(self.backing))]
    #[ensures((^*words).ward() == (**words).ward())]
    #[ensures(bound(^self, ^*words))]
    #[ensures((word_at(control_words(^*words), FREE_OFFSET, div64(n)) & (1u64 << (mod64(n))) != 0u64) == (!(owners | (owners >> 1i32)) & EVEN_BITS != 0u64))]
    #[ensures(word_at(control_words(^*words), FREE_OFFSET, div64(n)) == if !(owners | (owners >> 1i32)) & EVEN_BITS != 0u64 {
        word_at(control_words(**words), FREE_OFFSET, div64(n)) | (1u64 << (mod64(n)))
    } else {
        word_at(control_words(**words), FREE_OFFSET, div64(n)) & !(1u64 << (mod64(n)))
    })]
    #[ensures(control_words(^*words) == control_words(**words).set(FREE_OFFSET@ / 8 + div64(n)@,
        if has_free(owners) { word_at(control_words(**words), FREE_OFFSET, div64(n)) | (1u64 << mod64(n)) }
        else { word_at(control_words(**words), FREE_OFFSET, div64(n)) & !(1u64 << mod64(n)) }))]
    #[ensures(forall<i> 0 <= i && i < (control_words(**words)).len() && i != FREE_OFFSET@ / 8 + n@ / 64 ==> (control_words(^*words))[i] == (control_words(**words))[i])]
    #[ensures((^self).config == self.config)]
    fn free_summary_proof(&mut self, n: usize, owners: u64, mut words: Ghost<&mut Perm<*const [u8]>>) {
        let sn = n / 64;
        let bit = 1 << (n % 64);
        let old = self.word_proof(FREE_OFFSET, sn, ghost!(&**words));
        let free = !(owners | (owners >> 1)) & EVEN_BITS != 0;
        self.set_proof(FREE_OFFSET, sn, if free { old | bit } else { old & !bit }, ghost!(&mut **words));
    }

    #[erasure(Pool::<B>::owners)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)))]
    #[requires(bound(*self, **words))]
    #[requires(owner <= 3u8)]
    #[requires(run.start <= MAX_PAGES && run.count <= MAX_PAGES - run.start)]
    #[ensures(well_sized(control_words(^*words)))]
    #[ensures(pool_key(^self) == pool_key(*self))]
    #[ensures(provider::backing_payload((^self).backing) == provider::backing_payload(self.backing))]
    #[ensures(provider::backing_end((^self).backing) == provider::backing_end(self.backing))]
    #[ensures((^*words).ward() == (**words).ward())]
    #[ensures(bound(^self, ^*words))]
    #[ensures(forall<q: usize> q < MAX_PAGES ==> owner_bits(control_words(^*words), q) == if run.start <= q && q < run.start + run.count {
        owner as u64
    } else { owner_bits(control_words(**words), q) })]
    #[ensures(free_consistent(control_words(**words)) ==> free_consistent(control_words(^*words)))]
    #[ensures(forall<i> 0 <= i && i < (control_words(**words)).len()
        && !(OWNER_OFFSET@ / 8 <= i && i < HEAD_OFFSET@ / 8)
        && !(FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8)
        ==> (control_words(^*words))[i] == (control_words(**words))[i])]
    #[ensures((^self).config == self.config)]
    fn owners_proof(&mut self, run: Run, owner: u8, mut words: Ghost<&mut Perm<*const [u8]>>) {
        let before = snapshot!(control_words(**words));
        let key = snapshot!(pool_key(*self));
        let payload_before = snapshot!(provider::backing_payload(self.backing));
        let backing_before = snapshot!(self.backing);
        let config_before = snapshot!(self.config);
        let ward = snapshot!((**words).ward());
        let final_permission = snapshot!(*words);
        let end = run.start + run.count;
        let mut page = run.start;
        #[invariant(run.start <= page && page <= end)]
        #[invariant(well_sized(control_words(**words)))]
        #[invariant(bound(*self, **words))]
        #[invariant(pool_key(*self) == *key)]
        #[invariant(provider::backing_payload(self.backing) == *payload_before)]
        #[invariant(provider::backing_end(self.backing) == provider::backing_end(*backing_before))]
        #[invariant(self.config == *config_before)]
        #[invariant((**words).ward() == *ward)]
        #[invariant(^*words == ^*final_permission)]
        #[invariant(free_consistent(*before) ==> free_consistent(control_words(**words)))]
        #[invariant(forall<q: usize> q < MAX_PAGES ==> owner_bits(control_words(**words), q) == if run.start <= q && q < page {
            owner as u64
        } else { owner_bits(*before, q) })]
        #[invariant(forall<i> 0 <= i && i < (control_words(**words)).len()
            && !(OWNER_OFFSET@ / 8 <= i && i < HEAD_OFFSET@ / 8)
            && !(FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8)
            ==> (control_words(**words))[i] == (*before)[i])]
        #[variant(end@ - page@)]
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
            let step_before = snapshot!(control_words(**words));
            let old = self.word_proof(OWNER_OFFSET, n, ghost!(&**words));
            let effect = ghost!(owner_chunk(old, page % 32, slots, owner));
            let new = (old & !mask) | (pattern & mask);
            proof_assert!(*effect == new);
            self.set_proof(OWNER_OFFSET, n, new, ghost!(&mut **words));
            let after_set = snapshot!(control_words(**words));
            proof_assert!(n < OWNER_WORDS && div64(n) < FREE_WORDS);
            proof_assert!(word_at(*after_set, FREE_OFFSET, div64(n)) == word_at(*step_before, FREE_OFFSET, div64(n)));
            ghost!(owner_word_effect(step_before, after_set, page, slots, owner, new));
            self.free_summary_proof(n, new, ghost!(&mut **words));
            let after_summary = snapshot!(control_words(**words));
            ghost!(owner_region_frame(after_set, after_summary));
            ghost!(table_write_frame(step_before, after_set, after_summary, n, new));
            ghost!(free_summary_step(step_before, after_summary, n, new));
            page += slots;
        }
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(page < MAX_PAGES)]
#[requires(0usize < slots && slots <= 32usize - mod32(page))]
#[requires(slots <= MAX_PAGES - page)]
#[ensures(mod32(page) < 32usize)]
#[ensures(forall<q: usize> q < MAX_PAGES ==>
    (page <= q && q < page + slots) ==
    (div32(q) == div32(page) && mod32(page) <= mod32(q) && mod32(q) < mod32(page) + slots))]
fn owner_step_geometry(page: usize, slots: usize) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*old))]
#[requires(page < MAX_PAGES)]
#[requires(0usize < slots && slots <= 32usize - mod32(page))]
#[requires(slots <= MAX_PAGES - page && owner <= 3u8)]
#[requires(*updated == old.set(OWNER_OFFSET@ / 8 + div32(page)@, new))]
#[requires(forall<slot: usize> slot < 32usize ==>
    ((new >> (slot * 2usize)) & 3u64) == if mod32(page) <= slot && slot < mod32(page) + slots {
        owner as u64
    } else { (word_at(*old, OWNER_OFFSET, div32(page)) >> (slot * 2usize)) & 3u64 })]
#[ensures(forall<q: usize> q < MAX_PAGES ==> owner_bits(*updated, q) ==
    if page <= q && q < page + slots { owner as u64 } else { owner_bits(*old, q) })]
fn owner_word_effect(old: Snapshot<Seq<u64>>, updated: Snapshot<Seq<u64>>, page: usize, slots: usize, owner: u8, new: u64) {
    owner_step_geometry(page, slots);
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> mod32(q) < 32usize);
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        word_at(*updated, OWNER_OFFSET, div32(q)) == if div32(q) == div32(page) { new }
            else { word_at(*old, OWNER_OFFSET, div32(q)) });
    proof_assert!(forall<q: usize> q < MAX_PAGES && div32(q) == div32(page) ==>
        owner_bits(*updated, q) == if mod32(page) <= mod32(q) && mod32(q) < mod32(page) + slots {
            owner as u64
        } else { owner_bits(*old, q) });
    proof_assert!(forall<q: usize> q < MAX_PAGES && div32(q) != div32(page) ==>
        owner_bits(*updated, q) == owner_bits(*old, q));
}

#[check(ghost)]
#[bitwise_proof]
#[requires(forall<n: usize> n < div32(MAX_PAGES) ==>
    word_at(*after, OWNER_OFFSET, n) == word_at(*before, OWNER_OFFSET, n))]
#[ensures(forall<q: usize> q < MAX_PAGES ==> owner_bits(*after, q) == owner_bits(*before, q))]
fn owner_region_frame(before: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>) {
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> div32(q) < div32(MAX_PAGES));
}

#[check(ghost)]
#[requires(well_sized(*old) && well_sized(*middle) && well_sized(*after))]
#[requires(n < OWNER_WORDS)]
#[requires(*middle == old.set(OWNER_OFFSET@ / 8 + n@, value))]
#[requires(forall<i> 0 <= i && i < old.len() && i != FREE_OFFSET@ / 8 + n@ / 64 ==> after[i] == middle[i])]
#[ensures(forall<i> 0 <= i && i < old.len()
    && !(OWNER_OFFSET@ / 8 <= i && i < HEAD_OFFSET@ / 8)
    && !(FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8)
    ==> after[i] == old[i])]
fn table_write_frame(old: Snapshot<Seq<u64>>, middle: Snapshot<Seq<u64>>, after: Snapshot<Seq<u64>>, n: usize, value: u64) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(bit < 64usize)]
#[requires(*after == if value { *before | (1u64 << bit) } else { *before & !(1u64 << bit) })]
#[ensures(forall<q: usize> q < 64usize ==> ((*after & (1u64 << q)) != 0u64) ==
    if q == bit { value } else { (*before & (1u64 << q)) != 0u64 })]
fn summary_bit_update(before: Snapshot<u64>, after: Snapshot<u64>, bit: usize, value: bool) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*old) && well_sized(*updated))]
#[requires(n < OWNER_WORDS)]
#[requires(*updated == old.set(OWNER_OFFSET@ / 8 + n@, owners).set(FREE_OFFSET@ / 8 + div64(n)@,
    if has_free(owners) { word_at(*old, FREE_OFFSET, div64(n)) | (1u64 << mod64(n)) }
    else { word_at(*old, FREE_OFFSET, div64(n)) & !(1u64 << mod64(n)) }))]
#[ensures(free_consistent(*old) ==> free_consistent(*updated))]
fn free_summary_step(old: Snapshot<Seq<u64>>, updated: Snapshot<Seq<u64>>, n: usize, owners: u64) {
    let before_word = snapshot!(word_at(*old, FREE_OFFSET, div64(n)));
    let after_word = snapshot!(word_at(*updated, FREE_OFFSET, div64(n)));
    summary_bit_update(before_word, after_word, n % 64, !(owners | (owners >> 1)) & EVEN_BITS != 0);
    proof_assert!(forall<q: usize> q < OWNER_WORDS ==> div64(q) < FREE_WORDS && mod64(q) < 64usize);
    proof_assert!(forall<q: usize> q < OWNER_WORDS && div64(q) == div64(n) ==>
        free_bit(*updated, q) == if q == n { has_free(owners) } else { free_bit(*old, q) });
    proof_assert!(forall<q: usize> q < OWNER_WORDS && div64(q) != div64(n) ==>
        free_bit(*updated, q) == free_bit(*old, q));
}

#[check(ghost)]
#[bitwise_proof]
fn free_summary_invariant_reachable() {
    let empty = snapshot!(Seq::create(PAGE_BYTES@ / 8, |i|
        if FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8 { !0u64 } else { 0u64 }));
    proof_assert!(well_sized(*empty));
    proof_assert!(free_consistent(*empty));
}

#[path="option_equality.rs"] mod option_equality;
#[path="release.rs"] mod release;

#[path="recovery.rs"] mod recovery;

#[path="counting.rs"] mod counting;
