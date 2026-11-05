//! Source-linked inclusive boundary lookup over the full production tables.
use super::*;
use super::boundary_bits::{boundary_in_word, word_clear};
use super::updates::{boundary_consistent, table_bit};
use super::partition::partition;
use super::queries::{all_owned, committed_model};

#[logic(open(super))]
pub(super) fn clear_pages(image: Seq<u64>, table: usize, start: usize, end: usize) -> bool {
    pearlite! { forall<q: usize> start <= q && q < end ==> !table_bit(image, table, q) }
}

#[logic(open(super))]
pub(super) fn clear_words(image: Seq<u64>, table: usize, start: usize, end: usize) -> bool {
    pearlite! { forall<w: usize> start <= w && w < end ==> word_at(image, table, w) == 0u64 }
}

#[logic(open(super))]
pub(super) fn nearest_boundary(image: Seq<u64>, table: usize, page: usize, forward: bool, q: usize) -> bool {
    pearlite! { page < MAX_PAGES && q < MAX_PAGES && table_bit(image, table, q)
        && if forward { page <= q && clear_pages(image, table, page, q) }
        else { q <= page && clear_pages(image, table, q + 1usize, page + 1usize) } }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(page < MAX_PAGES)]
#[ensures(div64(page) < BOUNDARY_WORDS && mod64(page) < 64usize)]
#[ensures(div64(page) * 64usize + mod64(page) == page)]
#[ensures((div64(page) + 1usize) * 64usize <= MAX_PAGES)]
#[ensures(forall<bit: usize> bit < 64usize ==>
    div64(page) * 64usize + bit < MAX_PAGES
    && div64(div64(page) * 64usize + bit) == div64(page)
    && mod64(div64(page) * 64usize + bit) == bit)]
#[ensures(forall<q: usize> div64(page) * 64usize <= q && q < (div64(page) + 1usize) * 64usize ==>
    div64(q) == div64(page))]
fn boundary_geometry(page: usize) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*image) && (table == HEAD_OFFSET || table == END_OFFSET))]
#[requires(page < MAX_PAGES && word == word_at(*image, table, div64(page)))]
#[requires((choice == None) == if forward { word_clear(word, mod64(page), 64usize) }
    else { word_clear(word, 0usize, mod64(page) + 1usize) })]
#[requires(match choice {
    None => true,
    Some(bit) => bit < 64usize && word & (1u64 << bit) != 0u64
        && if forward { mod64(page) <= bit && word_clear(word, mod64(page), bit) }
        else { bit <= mod64(page) && word_clear(word, bit + 1usize, mod64(page) + 1usize) },
})]
#[ensures(match choice {
    None => if forward { clear_pages(*image, table, page, (div64(page) + 1usize) * 64usize) }
        else { clear_pages(*image, table, div64(page) * 64usize, page + 1usize) },
    Some(bit) => nearest_boundary(*image, table, page, forward, div64(page) * 64usize + bit),
})]
fn boundary_word_correspondence(image: Snapshot<Seq<u64>>, table: usize, page: usize,
    forward: bool, word: u64, choice: Option<usize>) {
    boundary_geometry(page);
    proof_assert!(forall<q: usize> div64(page) * 64usize <= q && q < (div64(page) + 1usize) * 64usize ==>
        table_bit(*image, table, q) == (word & (1u64 << mod64(q)) != 0u64));
    if let Some(bit) = choice {
        proof_assert!(table_bit(*image, table, div64(page) * 64usize + bit));
        if forward {
            proof_assert!(forall<q: usize> page <= q && q < div64(page) * 64usize + bit ==>
                mod64(page) <= mod64(q) && mod64(q) < bit);
        } else {
            proof_assert!(forall<q: usize> div64(page) * 64usize + bit < q && q <= page ==>
                bit < mod64(q) && mod64(q) <= mod64(page));
        }
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(n < BOUNDARY_WORDS)]
#[ensures(n < (div64(n) + 1usize) * 64usize && (div64(n) + 1usize) * 64usize <= BOUNDARY_WORDS)]
#[ensures(div64(n) * 64usize <= n)]
#[ensures(forall<bit: usize> bit < 64usize ==>
    div64(n) * 64usize + bit < BOUNDARY_WORDS
    && div64(div64(n) * 64usize + bit) == div64(n)
    && mod64(div64(n) * 64usize + bit) == bit)]
#[ensures(forall<w: usize> div64(n) * 64usize <= w && w < (div64(n) + 1usize) * 64usize ==>
    div64(w) == div64(n))]
fn boundary_summary_geometry(n: usize) {}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*image) && boundary_consistent(*image, table, summary))]
#[requires((table == HEAD_OFFSET && summary == HEAD_SUMMARY_OFFSET)
    || (table == END_OFFSET && summary == END_SUMMARY_OFFSET))]
#[requires(n < BOUNDARY_WORDS && word == word_at(*image, summary, div64(n)))]
#[requires((choice == None) == if forward { word_clear(word, mod64(n), 64usize) }
    else { word_clear(word, 0usize, mod64(n) + 1usize) })]
#[requires(match choice {
    None => true,
    Some(bit) => bit < 64usize && word & (1u64 << bit) != 0u64
        && if forward { mod64(n) <= bit && word_clear(word, mod64(n), bit) }
        else { bit <= mod64(n) && word_clear(word, bit + 1usize, mod64(n) + 1usize) },
})]
#[ensures(match choice {
    None => if forward { clear_words(*image, table, n, (div64(n) + 1usize) * 64usize) }
        else { clear_words(*image, table, div64(n) * 64usize, n + 1usize) },
    Some(bit) => div64(n) * 64usize + bit < BOUNDARY_WORDS
        && word_at(*image, table, div64(n) * 64usize + bit) != 0u64
        && if forward { n <= div64(n) * 64usize + bit
            && clear_words(*image, table, n, div64(n) * 64usize + bit) }
        else { div64(n) * 64usize + bit <= n
            && clear_words(*image, table, div64(n) * 64usize + bit + 1usize, n + 1usize) },
})]
fn boundary_summary_correspondence(image: Snapshot<Seq<u64>>, table: usize, summary: usize,
    n: usize, forward: bool, word: u64, choice: Option<usize>) {
    boundary_summary_geometry(n);
    proof_assert!(forall<w: usize> div64(n) * 64usize <= w && w < (div64(n) + 1usize) * 64usize ==>
        table_bit(*image, summary, w) == (word & (1u64 << mod64(w)) != 0u64));
}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*image) && (table == HEAD_OFFSET || table == END_OFFSET))]
#[requires(start <= end && end <= BOUNDARY_WORDS)]
#[requires(clear_words(*image, table, start, end))]
#[ensures(clear_pages(*image, table, start * 64usize, end * 64usize))]
fn clear_words_pages(image: Snapshot<Seq<u64>>, table: usize, start: usize, end: usize) {
    proof_assert!(forall<q: usize> start * 64usize <= q && q < end * 64usize ==>
        start <= div64(q) && div64(q) < end);
    proof_assert!(forall<q: usize> start * 64usize <= q && q < end * 64usize ==>
        word_at(*image, table, div64(q)) == 0u64);
}

#[check(ghost)]
#[bitwise_proof]
#[requires(well_sized(*image) && (table == HEAD_OFFSET || table == END_OFFSET))]
#[requires(page < MAX_PAGES && n < BOUNDARY_WORDS && bit < 64usize)]
#[requires(word_at(*image, table, n) & (1u64 << bit) != 0u64)]
#[requires(if forward {
    div64(page) < n && clear_pages(*image, table, page, (div64(page) + 1usize) * 64usize)
        && clear_words(*image, table, div64(page) + 1usize, n)
        && word_clear(word_at(*image, table, n), 0usize, bit)
} else {
    n < div64(page) && clear_pages(*image, table, div64(page) * 64usize, page + 1usize)
        && clear_words(*image, table, n + 1usize, div64(page))
        && word_clear(word_at(*image, table, n), bit + 1usize, 64usize)
})]
#[ensures(nearest_boundary(*image, table, page, forward, n * 64usize + bit))]
fn boundary_candidate(image: Snapshot<Seq<u64>>, table: usize, page: usize, n: usize,
    forward: bool, bit: usize) {
    boundary_geometry(page);
    if forward {
        clear_words_pages(image, table, page / 64 + 1, n);
    } else {
        clear_words_pages(image, table, n + 1, page / 64);
    }
    proof_assert!(table_bit(*image, table, n * 64usize + bit));
    proof_assert!(forall<q: usize> n * 64usize <= q && q < (n + 1usize) * 64usize ==>
        table_bit(*image, table, q) == (word_at(*image, table, n) & (1u64 << mod64(q)) != 0u64));
}

#[logic(open(super))]
pub(super) fn exact_run(image: Seq<u64>, owner: u64, run: Run) -> bool {
    pearlite! { 0usize < run.count && run.start < MAX_PAGES
        && run.count <= MAX_PAGES - run.start
        && all_owned(image, run.start, run.start + run.count, owner)
        && table_bit(image, HEAD_OFFSET, run.start)
        && table_bit(image, END_OFFSET, run.start + run.count - 1usize)
        && clear_pages(image, HEAD_OFFSET, run.start + 1usize, run.start + run.count)
        && clear_pages(image, END_OFFSET, run.start, run.start + run.count - 1usize) }
}

/// Derive a head witness from local partition cells and edges, rather than
/// assuming that boundary lookup finds a well-formed run.
#[check(ghost)]
#[requires(partition(*image) && page < MAX_PAGES && owner_bits(*image, page) != 0u64)]
#[ensures(*result <= page && table_bit(*image, HEAD_OFFSET, *result))]
#[ensures(all_owned(*image, *result, page + 1usize, owner_bits(*image, page)))]
#[ensures(clear_pages(*image, HEAD_OFFSET, *result + 1usize, page + 1usize))]
#[ensures(clear_pages(*image, END_OFFSET, *result, page))]
#[ensures(nearest_boundary(*image, HEAD_OFFSET, page, false, *result))]
fn live_head(image: Snapshot<Seq<u64>>, page: usize) -> Ghost<usize> {
    ghost! {
        let mut start = page;
        #[invariant(start <= page)]
        #[invariant(all_owned(*image, start, page + 1usize, owner_bits(*image, page)))]
        #[invariant(clear_pages(*image, HEAD_OFFSET, start + 1usize, page + 1usize))]
        #[invariant(clear_pages(*image, END_OFFSET, start, page))]
        #[variant(start@)]
        while !snapshot!(table_bit(*image, HEAD_OFFSET, start)).into_ghost().into_inner() {
            proof_assert!(start > 0usize);
            proof_assert!(owner_bits(*image, start - 1usize) != 0u64);
            proof_assert!(!table_bit(*image, END_OFFSET, start - 1usize));
            proof_assert!(owner_bits(*image, start - 1usize) == owner_bits(*image, page));
            start -= 1;
        }
        start
    }
}

#[check(ghost)]
#[requires(partition(*image) && page < MAX_PAGES && owner_bits(*image, page) != 0u64)]
#[ensures(page <= *result && *result < MAX_PAGES && table_bit(*image, END_OFFSET, *result))]
#[ensures(all_owned(*image, page, *result + 1usize, owner_bits(*image, page)))]
#[ensures(clear_pages(*image, HEAD_OFFSET, page + 1usize, *result + 1usize))]
#[ensures(clear_pages(*image, END_OFFSET, page, *result))]
#[ensures(nearest_boundary(*image, END_OFFSET, page, true, *result))]
fn live_end(image: Snapshot<Seq<u64>>, page: usize) -> Ghost<usize> {
    ghost! {
        let mut end = page;
        #[invariant(page <= end && end < MAX_PAGES)]
        #[invariant(all_owned(*image, page, end + 1usize, owner_bits(*image, page)))]
        #[invariant(clear_pages(*image, HEAD_OFFSET, page + 1usize, end + 1usize))]
        #[invariant(clear_pages(*image, END_OFFSET, page, end))]
        #[variant(MAX_PAGES@ - end@)]
        while !snapshot!(table_bit(*image, END_OFFSET, end)).into_ghost().into_inner() {
            proof_assert!(end < MAX_PAGES - 1usize);
            proof_assert!(owner_bits(*image, end + 1usize) != 0u64);
            proof_assert!(!table_bit(*image, HEAD_OFFSET, end + 1usize));
            proof_assert!(owner_bits(*image, end + 1usize) == owner_bits(*image, page));
            end += 1;
        }
        end
    }
}

#[check(ghost)]
#[requires(nearest_boundary(*image, table, page, forward, left))]
#[requires(nearest_boundary(*image, table, page, forward, right))]
#[ensures(left == right)]
fn nearest_unique(image: Snapshot<Seq<u64>>, table: usize, page: usize,
    forward: bool, left: usize, right: usize) {
    if left < right {
        if forward {
            proof_assert!(!table_bit(*image, table, left));
        } else {
            proof_assert!(!table_bit(*image, table, right));
        }
    } else if right < left {
        if forward {
            proof_assert!(!table_bit(*image, table, right));
        } else {
            proof_assert!(!table_bit(*image, table, left));
        }
    }
}

/// Logical reachability at the production capacity, including separate adjacent
/// allocations with the same owner. Physical provider permissions stay outside
/// this image-only witness, as in the existing partition examples.
#[check(ghost)]
#[bitwise_proof]
fn lookup_full_cases() {
    let empty = snapshot!(Seq::create(PAGE_BYTES@ / 8, |_| 0u64));
    proof_assert!(partition(*empty) && committed_model(*empty) == 0usize);
    proof_assert!(boundary_consistent(*empty, HEAD_OFFSET, HEAD_SUMMARY_OFFSET));
    proof_assert!(boundary_consistent(*empty, END_OFFSET, END_SUMMARY_OFFSET));
    proof_assert!(clear_pages(*empty, HEAD_OFFSET, 0usize, MAX_PAGES));
    proof_assert!(clear_pages(*empty, END_OFFSET, 0usize, MAX_PAGES));

    let full = snapshot!(Seq::create(PAGE_BYTES@ / 8, |i|
        if i == HEADER_OFFSET@ / 8 { MAX_PAGES as u64 }
        else if OWNER_OFFSET@ / 8 <= i && i < HEAD_OFFSET@ / 8 { EVEN_BITS }
        else if i == HEAD_OFFSET@ / 8 || i == HEAD_SUMMARY_OFFSET@ / 8 { 1u64 }
        else if i == END_OFFSET@ / 8 + BOUNDARY_WORDS@ - 1
            || i == END_SUMMARY_OFFSET@ / 8 + BOUNDARY_SUMMARY_WORDS@ - 1 { 1u64 << 63usize }
        else { 0u64 }));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> owner_bits(*full, q) == 1u64);
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        table_bit(*full, HEAD_OFFSET, q) == (q == 0usize)
        && table_bit(*full, END_OFFSET, q) == (q == MAX_PAGES - 1usize));
    proof_assert!(partition(*full) && committed_model(*full) == MAX_PAGES);
    proof_assert!(boundary_consistent(*full, HEAD_OFFSET, HEAD_SUMMARY_OFFSET));
    proof_assert!(boundary_consistent(*full, END_OFFSET, END_SUMMARY_OFFSET));
    proof_assert!(exact_run(*full, 1u64, Run { start: 0usize, count: MAX_PAGES }));
    proof_assert!(nearest_boundary(*full, HEAD_OFFSET, MAX_PAGES - 1usize, false, 0usize));
    proof_assert!(nearest_boundary(*full, END_OFFSET, 0usize, true, MAX_PAGES - 1usize));
}

#[check(ghost)]
#[bitwise_proof]
fn lookup_adjacent_cases() {
    let adjacent = snapshot!(Seq::create(PAGE_BYTES@ / 8, |i|
        if i == HEADER_OFFSET@ / 8 { 2u64 }
        else if i == OWNER_OFFSET@ / 8 { 5u64 }
        else if i == HEAD_OFFSET@ / 8 || i == END_OFFSET@ / 8 { 3u64 }
        else if i == HEAD_SUMMARY_OFFSET@ / 8 || i == END_SUMMARY_OFFSET@ / 8 { 1u64 }
        else { 0u64 }));
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==>
        word_at(*adjacent, OWNER_OFFSET, n) == if n == 0usize { 5u64 } else { 0u64 });
    proof_assert!(forall<n: usize> n < BOUNDARY_WORDS ==>
        word_at(*adjacent, HEAD_OFFSET, n) == if n == 0usize { 3u64 } else { 0u64 });
    proof_assert!(forall<n: usize> n < BOUNDARY_WORDS ==>
        word_at(*adjacent, END_OFFSET, n) == if n == 0usize { 3u64 } else { 0u64 });
    proof_assert!(forall<n: usize> n < BOUNDARY_WORDS ==>
        table_bit(*adjacent, HEAD_SUMMARY_OFFSET, n) == (n == 0usize)
        && table_bit(*adjacent, END_SUMMARY_OFFSET, n) == (n == 0usize));
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        owner_bits(*adjacent, q) == if q < 2usize { 1u64 } else { 0u64 });
    proof_assert!(forall<q: usize> q < MAX_PAGES ==>
        table_bit(*adjacent, HEAD_OFFSET, q) == (q < 2usize)
        && table_bit(*adjacent, END_OFFSET, q) == (q < 2usize));
    proof_assert!(partition(*adjacent) && committed_model(*adjacent) == 2usize);
    proof_assert!(boundary_consistent(*adjacent, HEAD_OFFSET, HEAD_SUMMARY_OFFSET));
    proof_assert!(boundary_consistent(*adjacent, END_OFFSET, END_SUMMARY_OFFSET));
    proof_assert!(exact_run(*adjacent, 1u64, Run { start: 0usize, count: 1usize }));
    proof_assert!(exact_run(*adjacent, 1u64, Run { start: 1usize, count: 1usize }));
    proof_assert!(!exact_run(*adjacent, 1u64, Run { start: 0usize, count: 2usize }));
    proof_assert!(!exact_run(*adjacent, 2u64, Run { start: 0usize, count: 1usize }));
}

impl<B: Backing + provider::ResourceBacking> Pool<B> {
    #[check(terminates)]
    #[erasure(Pool::<B>::adjacent_boundary)]
    #[bitwise_proof]
    #[requires(well_sized(control_words(**words)) && bound(*self, **words))]
    #[requires((table == HEAD_OFFSET && summary == HEAD_SUMMARY_OFFSET)
        || (table == END_OFFSET && summary == END_SUMMARY_OFFSET))]
    #[requires(page < MAX_PAGES && boundary_consistent(control_words(**words), table, summary))]
    #[ensures((result == None) == if forward {
        clear_pages(control_words(**words), table, page, MAX_PAGES)
    } else { clear_pages(control_words(**words), table, 0usize, page + 1usize) })]
    #[ensures(match result {
        None => true,
        Some(q) => nearest_boundary(control_words(**words), table, page, forward, q),
    })]
    pub(super) fn adjacent_boundary_proof(&self, table: usize, summary: usize, page: usize,
        forward: bool, words: Ghost<&Perm<*const [u8]>>) -> Option<usize> {
        let image = snapshot!(control_words(**words));
        let mut n = page / 64;
        let shift = page % 64;
        let mut bits = self.word_proof(table, n, words)
            & if forward { !0u64 << shift } else { !0u64 >> (63 - shift) };
        let initial_word = snapshot!(word_at(*image, table, div64(page)));
        let initial = ghost! {
            let word = initial_word.into_ghost().into_inner();
            let choice = boundary_in_word(word, page % 64, forward);
            boundary_word_correspondence(image, table, page, forward, word, choice);
            choice
        };
        if bits != 0 {
            proof_assert!(*initial == Some(if forward { bits.trailing_zeros_logic() as usize }
                else { 63usize - bits.leading_zeros_logic() as usize }));
            return Some(n * 64 + if forward { bits.trailing_zeros() as usize }
                else { 63 - bits.leading_zeros() as usize });
        }
        proof_assert!(*initial == None);
        if forward {
            n += 1;
        } else if n == 0 {
            return None;
        } else {
            n -= 1;
        }
        #[invariant(n <= BOUNDARY_WORDS)]
        #[invariant(if forward { div64(page) < n
            && clear_words(*image, table, div64(page) + 1usize, n) }
            else { n < div64(page) && clear_words(*image, table, n + 1usize, div64(page)) })]
        #[invariant(if forward { clear_pages(*image, table, page, (div64(page) + 1usize) * 64usize) }
            else { clear_pages(*image, table, div64(page) * 64usize, page + 1usize) })]
        #[variant(if forward { BOUNDARY_WORDS@ - n@ } else { n@ + 1 })]
        loop {
            if n >= BOUNDARY_WORDS {
                proof_assert!(forward && n == BOUNDARY_WORDS);
                ghost!(clear_words_pages(image, table, page / 64 + 1, n));
                return None;
            }
            let shift = n % 64;
            bits = self.word_proof(summary, n / 64, words)
                & if forward { !0u64 << shift } else { !0u64 >> (63 - shift) };
            let summary_word = snapshot!(word_at(*image, summary, div64(n)));
            let selection = ghost! {
                let word = summary_word.into_ghost().into_inner();
                let choice = boundary_in_word(word, n % 64, forward);
                boundary_summary_correspondence(image, table, summary, n, forward, word, choice);
                choice
            };
            if bits != 0 {
                let old_n = snapshot!(n);
                n = n / 64 * 64 + if forward { bits.trailing_zeros() as usize }
                    else { 63 - bits.leading_zeros() as usize };
                proof_assert!(*selection == Some(n - div64(*old_n) * 64usize));
                proof_assert!(n < BOUNDARY_WORDS && word_at(*image, table, n) != 0u64);
                proof_assert!(if forward { div64(page) < n && clear_words(*image, table, div64(page) + 1usize, n) }
                    else { n < div64(page) && clear_words(*image, table, n + 1usize, div64(page)) });
                bits = self.word_proof(table, n, words);
                let selected_word = snapshot!(word_at(*image, table, n));
                ghost! {
                    let word = selected_word.into_ghost().into_inner();
                    let choice = boundary_in_word(word, if forward { 0 } else { 63 }, forward);
                    match choice {
                        None => proof_assert!(false),
                        Some(bit) => boundary_candidate(image, table, page, n, forward, bit),
                    }
                };
                return Some(n * 64 + if forward { bits.trailing_zeros() as usize }
                    else { 63 - bits.leading_zeros() as usize });
            }
            proof_assert!(*selection == None);
            if forward {
                n = (n / 64 + 1) * 64;
            } else if n < 64 {
                proof_assert!(div64(n) == 0usize);
                ghost!(clear_words_pages(image, table, 0, page / 64));
                return None;
            } else {
                n = n / 64 * 64 - 1;
            }
        }
    }

    #[erasure(Pool::<B>::containing)]
    #[bitwise_proof]
    #[requires(bound(*self, **words) && partition(control_words(**words)))]
    #[requires(committed_model(control_words(**words)) <= MAX_PAGES)]
    #[requires(forall<q: usize> committed_model(control_words(**words)) <= q && q < MAX_PAGES ==>
        owner_bits(control_words(**words), q) == 0u64)]
    #[requires(boundary_consistent(control_words(**words), HEAD_OFFSET, HEAD_SUMMARY_OFFSET))]
    #[requires(boundary_consistent(control_words(**words), END_OFFSET, END_SUMMARY_OFFSET))]
    #[ensures((result == None) == (page >= committed_model(control_words(**words))
        || owner_bits(control_words(**words), page) != owner as u64))]
    #[ensures(match result {
        None => true,
        Some(run) => exact_run(control_words(**words), owner as u64, run)
            && run.start <= page && page < run.start + run.count
            && run.start + run.count <= committed_model(control_words(**words)),
    })]
    pub(super) fn containing_proof(&self, owner: Owner, page: usize,
        words: Ghost<&Perm<*const [u8]>>) -> Option<Run> {
        let image = snapshot!(control_words(**words));
        if page >= self.committed_pages_proof(words) || self.owner_proof(page, words) != owner as u8 {
            return None;
        }
        proof_assert!(owner_bits(*image, page) == owner as u64 && owner as u64 != 0u64);
        let head = ghost!(live_head(image, page));
        let tail = ghost!(live_end(image, page));
        let start = self.adjacent_boundary_proof(HEAD_OFFSET, HEAD_SUMMARY_OFFSET, page, false, words)?;
        ghost!(nearest_unique(image, HEAD_OFFSET, page, false, start, **head));
        let end = self.adjacent_boundary_proof(END_OFFSET, END_SUMMARY_OFFSET, page, true, words)?;
        ghost!(nearest_unique(image, END_OFFSET, page, true, end, **tail));
        Some(Run {
            start,
            count: end - start + 1,
        })
    }
}
