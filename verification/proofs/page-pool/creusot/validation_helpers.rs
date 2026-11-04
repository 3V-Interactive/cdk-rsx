//! Inductive relation between the saved-table scanner and concrete run records.
use super::*;
use super::partition::{partition, partition_cell, partition_edge};
use super::updates::{boundary_consistent, table_bit};
use super::validation::{boundary_prefix, config_control, config_well_formed, coverage_prefix, free_prefix,
    saved_header, saved_coverage, saved_valid};

#[logic(open(super))]
pub(super) fn scanned_cell(words: Seq<u64>, page: usize) -> bool {
    pearlite! {
        (owner_bits(words, page) == 0u64 ==>
            !table_bit(words, HEAD_OFFSET, page) && !table_bit(words, END_OFFSET, page))
        && (page == 0usize && owner_bits(words, page) != 0u64 ==>
            table_bit(words, HEAD_OFFSET, page))
    }
}

#[logic(open(super))]
pub(super) fn scan_prefix(words: Seq<u64>, cursor: Int, active: u8) -> bool {
    pearlite! {
        well_sized(words) && 0 <= cursor && cursor <= MAX_PAGES@
        && (forall<q: usize> q < MAX_PAGES && q@ < cursor ==> scanned_cell(words, q))
        && (forall<q: usize> q < MAX_PAGES - 1usize && q@ + 1 < cursor ==> partition_edge(words, q))
        && (cursor == 0 ==> active == 0u8)
        && (forall<q: usize> q < MAX_PAGES && q@ + 1 == cursor ==>
            active as u64 == if owner_bits(words, q) != 0u64 && !table_bit(words, END_OFFSET, q) {
                owner_bits(words, q)
            } else { 0u64 })
    }
}

#[check(ghost)]
#[bitwise_proof]
#[requires(p < MAX_PAGES)]
#[ensures(owner_bits(*image, p) <= 3u64)]
pub(super) fn scanned_owner_range(image: Snapshot<Seq<u64>>, p: usize) {}

#[check(ghost)]
#[requires(p < MAX_PAGES)]
#[requires(scan_prefix(*image, p@, *before))]
#[requires(if owner_bits(*image, p) == 0u64 {
    *before == 0u8 && !table_bit(*image, HEAD_OFFSET, p) && !table_bit(*image, END_OFFSET, p)
        && after == 0u8
} else {
    (table_bit(*image, HEAD_OFFSET, p) ==> *before == 0u8)
        && (if table_bit(*image, HEAD_OFFSET, p) { owner_bits(*image, p) } else { *before as u64 })
            == owner_bits(*image, p)
        && after as u64 == if table_bit(*image, END_OFFSET, p) { 0u64 } else { owner_bits(*image, p) }
})]
#[ensures(scan_prefix(*image, p@ + 1, after))]
pub(super) fn scan_step(image: Snapshot<Seq<u64>>, p: usize, before: Snapshot<u8>, after: u8) {
    proof_assert!(scanned_cell(*image, p));
    if p > 0 {
        proof_assert!((*before as u64) == if owner_bits(*image, p - 1usize) != 0u64
            && !table_bit(*image, END_OFFSET, p - 1usize) {
                owner_bits(*image, p - 1usize)
            } else { 0u64 });
        proof_assert!(partition_edge(*image, p - 1usize));
    }
    proof_assert!(forall<q: usize> q < MAX_PAGES && q@ < p@ + 1 ==> scanned_cell(*image, q));
    proof_assert!(forall<q: usize> q < MAX_PAGES - 1usize && q@ + 1 < p@ + 1 ==> partition_edge(*image, q));
}

#[check(ghost)]
#[requires(scan_prefix(*image, MAX_PAGES@, active) && active == 0u8)]
#[ensures(partition(*image))]
pub(super) fn scan_complete(image: Snapshot<Seq<u64>>, active: u8) {
    proof_assert!(active as u64 == if owner_bits(*image, MAX_PAGES - 1usize) != 0u64
        && !table_bit(*image, END_OFFSET, MAX_PAGES - 1usize) {
            owner_bits(*image, MAX_PAGES - 1usize)
        } else { 0u64 });
    proof_assert!(forall<q: usize> q < MAX_PAGES ==> partition_cell(*image, q));
    proof_assert!(forall<q: usize> q < MAX_PAGES - 1usize ==> partition_edge(*image, q));
}

#[check(ghost)]
#[requires(p < MAX_PAGES && scan_prefix(*image, p@, *active))]
#[ensures(partition(*image) ==> if owner_bits(*image, p) == 0u64 {
    *active == 0u8 && !table_bit(*image, HEAD_OFFSET, p) && !table_bit(*image, END_OFFSET, p)
} else {
    (table_bit(*image, HEAD_OFFSET, p) ==> *active == 0u8)
        && (if table_bit(*image, HEAD_OFFSET, p) { owner_bits(*image, p) } else { *active as u64 })
            == owner_bits(*image, p)
})]
pub(super) fn partition_scan_accepts(image: Snapshot<Seq<u64>>, p: usize, active: Snapshot<u8>) {
    if p > 0 {
        proof_assert!((*active as u64) == if owner_bits(*image, p - 1usize) != 0u64
            && !table_bit(*image, END_OFFSET, p - 1usize) {
                owner_bits(*image, p - 1usize)
            } else { 0u64 });
        proof_assert!(partition(*image) ==> partition_edge(*image, p - 1usize));
    }
}

#[check(ghost)]
#[requires(scan_prefix(*image, MAX_PAGES@, active))]
#[ensures(partition(*image) ==> active == 0u8)]
pub(super) fn partition_scan_closed(image: Snapshot<Seq<u64>>, active: u8) {
    proof_assert!(active as u64 == if owner_bits(*image, MAX_PAGES - 1usize) != 0u64
        && !table_bit(*image, END_OFFSET, MAX_PAGES - 1usize) {
            owner_bits(*image, MAX_PAGES - 1usize)
        } else { 0u64 });
    proof_assert!(partition(*image) ==> partition_cell(*image, MAX_PAGES - 1usize));
}

#[check(ghost)]
#[requires(p < MAX_PAGES && coverage_prefix(*image, *config, pages, p@))]
#[requires((owner_bits(*image, p) == 3u64) == config_control(*config, p))]
#[requires(pages <= p ==> owner_bits(*image, p) == 0u64)]
#[ensures(coverage_prefix(*image, *config, pages, p@ + 1))]
pub(super) fn coverage_step(image: Snapshot<Seq<u64>>, config: Snapshot<Config>, pages: usize, p: usize) {
    proof_assert!(forall<q: usize> q < MAX_PAGES && q@ < p@ + 1 ==>
        ((owner_bits(*image, q) == 3u64) == config_control(*config, q))
        && (pages <= q ==> owner_bits(*image, q) == 0u64));
}

#[check(ghost)]
#[requires(config_well_formed(*config) && p < MAX_PAGES)]
#[requires(protected.start == super::validation::protected_model(*config).start)]
#[requires(protected.count == super::validation::protected_model(*config).count)]
#[requires(control == (p < config.reserved_pages
    || (p >= protected.start && p < protected.start + protected.count)))]
#[ensures(control == config_control(*config, p))]
pub(super) fn control_guard(config: Snapshot<Config>, protected: Run, p: usize, control: bool) {}

#[check(ghost)]
#[requires(n < OWNER_WORDS && free_prefix(*image, n@))]
#[requires(free_bit(*image, n) == has_free(word_at(*image, OWNER_OFFSET, n)))]
#[ensures(free_prefix(*image, n@ + 1))]
pub(super) fn free_scan_step(image: Snapshot<Seq<u64>>, n: usize) {
    proof_assert!(forall<q: usize> q < OWNER_WORDS && q@ < n@ + 1 ==>
        free_bit(*image, q) == has_free(word_at(*image, OWNER_OFFSET, q)));
}

#[check(ghost)]
#[requires(n < BOUNDARY_WORDS && boundary_prefix(*image, table, summary, n@))]
#[requires(table_bit(*image, summary, n) == (word_at(*image, table, n) != 0u64))]
#[ensures(boundary_prefix(*image, table, summary, n@ + 1))]
pub(super) fn boundary_scan_step(image: Snapshot<Seq<u64>>, table: usize, summary: usize, n: usize) {
    proof_assert!(forall<q: usize> q < BOUNDARY_WORDS && q@ < n@ + 1 ==>
        table_bit(*image, summary, q) == (word_at(*image, table, q) != 0u64));
}

#[check(ghost)]
#[bitwise_proof]
pub(super) fn scan_examples() {
    let empty = snapshot!(Seq::create(PAGE_BYTES@ / 8, |_| 0u64));
    proof_assert!(scan_prefix(*empty, 0, 0u8));
    proof_assert!(scan_prefix(*empty, MAX_PAGES@, 0u8));
    scan_complete(empty, 0);
    let head_without_owner = snapshot!((*empty).set(HEAD_OFFSET@ / 8, 1u64));
    proof_assert!(!scanned_cell(*head_without_owner, 0usize));
    proof_assert!(!scan_prefix(*head_without_owner, 1, 0u8));
}

/// A concrete full-size accepted-format image: one committed control page.
#[check(ghost)]
#[bitwise_proof]
pub(super) fn saved_image_witness() {
    let config = snapshot!(Config {
        reserved_pages: 1usize, max_pages: MAX_PAGES, alignment_origin: 0usize, protected: None,
    });
    let image = snapshot!(Seq::create(PAGE_BYTES@ / 8, |i|
        if i == HEADER_OFFSET@ / 8 { 1u64 }
        else if i == HEADER_OFFSET@ / 8 + 1 { !1u64 }
        else if i == HEADER_OFFSET@ / 8 + 3 { !0u64 }
        else if i == HEADER_OFFSET@ / 8 + 4 { MAX_PAGES as u64 }
        else if i == HEADER_OFFSET@ / 8 + 5 { METADATA_END as u64 }
        else if i == HEADER_OFFSET@ / 8 + 6 { 1u64 }
        else if i == OWNER_OFFSET@ / 8 { 3u64 }
        else if i == HEAD_OFFSET@ / 8 || i == END_OFFSET@ / 8
            || i == HEAD_SUMMARY_OFFSET@ / 8 || i == END_SUMMARY_OFFSET@ / 8 { 1u64 }
        else if FREE_OFFSET@ / 8 <= i && i < HEAD_SUMMARY_OFFSET@ / 8 { !0u64 }
        else { 0u64 }));
    proof_assert!(config_well_formed(*config));
    proof_assert!(forall<p: usize> p < MAX_PAGES ==>
        owner_bits(*image, p) == if p == 0usize { 3u64 } else { 0u64 });
    proof_assert!(forall<p: usize> p < MAX_PAGES ==>
        table_bit(*image, HEAD_OFFSET, p) == (p == 0usize)
        && table_bit(*image, END_OFFSET, p) == (p == 0usize));
    proof_assert!(partition(*image));
    proof_assert!(saved_header(*image, *config, 1usize));
    proof_assert!(forall<p: usize> p < MAX_PAGES ==> config_control(*config, p) == (p == 0usize));
    proof_assert!(forall<p: usize> p < MAX_PAGES ==> (1usize <= p ==> owner_bits(*image, p) == 0u64));
    proof_assert!(saved_coverage(*image, *config));
    proof_assert!(forall<n: usize> n < OWNER_WORDS ==>
        word_at(*image, OWNER_OFFSET, n) == if n == 0usize { 3u64 } else { 0u64 });
    proof_assert!(free_consistent(*image));
    proof_assert!(boundary_consistent(*image, HEAD_OFFSET, HEAD_SUMMARY_OFFSET));
    proof_assert!(boundary_consistent(*image, END_OFFSET, END_SUMMARY_OFFSET));
    proof_assert!(saved_valid(*image, *config, 1usize));
}
