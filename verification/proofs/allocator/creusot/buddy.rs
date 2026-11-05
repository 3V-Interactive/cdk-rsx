//! Source-linked buddy geometry and permission-aware metadata operations.
use super::*;
use creusot_std::ghost::Perm;
#[path="numeric.rs"] mod numeric;
#[path="clear.rs"] mod clear;
#[path="steps.rs"] mod steps;
use steps::{merge_geometry, merge_coverage, insertion_coverage};
#[path="coalesce.rs"] mod coalesce;

#[logic(open(self))]
fn start(order: usize) -> usize {
    if order == 0usize { 0usize } else if order == 1usize { 256usize } else if order == 2usize { 384usize }
    else if order == 3usize { 448usize } else if order == 4usize { 480usize } else if order == 5usize { 496usize }
    else if order == 6usize { 504usize } else { 508usize }
}
#[logic(open(self))]
fn width(order: usize) -> usize {
    if order == 0usize { 256usize } else if order == 1usize { 512usize } else if order == 2usize { 1024usize }
    else if order == 3usize { 2048usize } else if order == 4usize { 4096usize } else if order == 5usize { 8192usize }
    else if order == 6usize { 16384usize } else { 32768usize }
}

#[logic(open(self))]
fn packed_bit(offset: usize, order: usize) -> usize {
    start(order) + (offset >> (8usize + order))
}

#[check(terminates)]
#[erasure(super::tree_start)]
#[bitwise_proof]
#[requires(order < 8usize)]
#[ensures(result == start(order))]
fn tree_start_proof(order: usize) -> usize { 2 * CELLS - ((2 * CELLS) >> order) }

#[check(terminates)]
#[erasure(super::block_bytes)]
#[bitwise_proof]
#[requires(order < 8usize)]
#[ensures(result == width(order))]
fn block_bytes_proof(order: usize) -> usize { MIN_BLOCK << order }

#[check(terminates)]
#[erasure(super::tree_index)]
#[bitwise_proof]
#[ensures(result == packed_bit(offset, order))]
#[requires(order < 8usize && offset < PAGE)]
#[ensures(result@ == start(order)@ + offset@ / width(order)@)]
#[ensures(start(order) <= result && result@ < start(order)@ + 65536 / width(order)@)]
#[ensures(result < 510usize)]
fn tree_index_proof(offset: usize, order: usize) -> usize {
    tree_start_proof(order) + offset / block_bytes_proof(order)
}

#[check(terminates)]
#[erasure(super::order_word_mask)]
#[bitwise_proof]
#[requires(order < 8usize)]
#[ensures(result == if order == 0usize { 0x0fu8 } else if order == 1usize { 0x30u8 }
    else if order == 2usize { 0x40u8 } else { 0x80u8 })]
fn order_word_mask_proof(order: usize) -> u8 {
    let count = (CELLS >> order).div_ceil(64);
    (((1u16 << count) - 1) << (tree_start_proof(order) / 64)) as u8
}

#[check(terminates)]
#[erasure(super::order_bit_mask)]
#[bitwise_proof]
#[requires(order < 8usize)]
#[ensures(result == if order <= 2usize { u64::MAX } else if order == 3usize { 0x00000000ffffffffu64 }
    else if order == 4usize { 0x0000ffff00000000u64 } else if order == 5usize { 0x00ff000000000000u64 }
    else if order == 6usize { 0x0f00000000000000u64 } else { 0x3000000000000000u64 })]
fn order_bit_mask_proof(order: usize) -> u64 {
    let nodes = CELLS >> order;
    if nodes >= 64 { u64::MAX }
    else { ((1u64 << nodes) - 1) << (tree_start_proof(order) % 64) }
}

#[check(terminates)]
#[erasure(super::ceil64)]
#[ensures(result@ == (value@ + 63) / 64)]
fn ceil64_model_checked(value: usize) -> usize { value.div_ceil(64) }

#[check(terminates)]
#[erasure(super::set_free)]
#[bitwise_proof]
#[requires(order < 8usize && offset < PAGE)]
#[requires(*(**own).ward() == page as *const PageHeader)]
#[ensures((^*own).ward() == (**own).ward())]
#[ensures(forall<i> 0 <= i && i < 8 ==> (^*own).val().free@[i] ==
    if i == (packed_bit(offset, order) >> 6usize)@ {
        (**own).val().free@[i] | (1u64 << (packed_bit(offset, order) & 63usize))
    } else { (**own).val().free@[i] })]
#[ensures((^*own).val().nonempty_words == (**own).val().nonempty_words | (1u8 << (packed_bit(offset, order) >> 6usize)))]
#[ensures((^*own).val().available == (**own).val().available | (1u8 << order))]
#[ensures((^*own).val().previous == (**own).val().previous && (^*own).val().next == (**own).val().next)]
#[ensures((^*own).val().live_spans == (**own).val().live_spans && (^*own).val().band == (**own).val().band)]
unsafe fn set_free_proof(page: *mut PageHeader, offset: usize, order: usize,
    mut own: Ghost<&mut Perm<*const PageHeader>>) {
    let bit = tree_index_proof(offset, order);
    unsafe {
        (*Perm::as_mut(page, ghost!(&mut **own))).free[bit / 64] |= 1 << (bit % 64);
        (*Perm::as_mut(page, ghost!(&mut **own))).nonempty_words |= 1 << (bit / 64);
        (*Perm::as_mut(page, ghost!(&mut **own))).available |= 1 << order;
    }
}

#[bitwise_proof]
fn set_free_resource_client() {
    let (page, mut own) = Perm::new(PageHeader {
        previous: core::ptr::null_mut(), next: core::ptr::null_mut(), free: [0; TREE_WORDS],
        live_spans: 1, available: 0, nonempty_words: 0, band: 0,
    });
    unsafe { set_free_proof(page, 512, 1, ghost!(&mut *own)); }
    let header = unsafe { Perm::to_box(page, own) };
    assert!(header.free[4] == 2 && header.available == 2 && header.nonempty_words == 16);
    assert!(header.live_spans == 1 && header.band == 0);
}

#[bitwise_proof]
fn clear_free_resource_client() {
    let (page, mut own) = Perm::new(PageHeader {
        previous: core::ptr::null_mut(), next: core::ptr::null_mut(),
        free: [0, 0, 0, 0, 0, 0, 0, (1u64 << 0) | (1u64 << 32)],
        live_spans: 2, available: 24, nonempty_words: 128, band: 0,
    });
    unsafe { clear::clear_free_import(page, 0, 3, ghost!(&mut *own)); }
    let header = unsafe { Perm::to_box(page, own) };
    assert!(header.free[7] == 1u64 << 32);
    assert!(header.available == 16 && header.nonempty_words == 128);
    assert!(header.live_spans == 2 && header.band == 0);
}

#[logic(open(self))]
fn free_level(words: creusot_std::logic::Seq<u64>, cell: usize, level: usize) -> bool {
    pearlite! {
        words[((start(level) + (cell >> level)) >> 6usize)@]
            & (1u64 << ((start(level) + (cell >> level)) & 63usize)) != 0u64
    }
}
#[logic(open(self))]
fn free_prefix(words: creusot_std::logic::Seq<u64>, cell: usize, levels: Int) -> Int {
    pearlite! {
        (if 0 < levels && free_level(words, cell, 0usize) { 1 } else { 0 })
        + (if 1 < levels && free_level(words, cell, 1usize) { 1 } else { 0 })
        + (if 2 < levels && free_level(words, cell, 2usize) { 1 } else { 0 })
        + (if 3 < levels && free_level(words, cell, 3usize) { 1 } else { 0 })
        + (if 4 < levels && free_level(words, cell, 4usize) { 1 } else { 0 })
        + (if 5 < levels && free_level(words, cell, 5usize) { 1 } else { 0 })
        + (if 6 < levels && free_level(words, cell, 6usize) { 1 } else { 0 })
        + (if 7 < levels && free_level(words, cell, 7usize) { 1 } else { 0 })
    }
}

#[erasure(super::coverage::free_count)]
#[bitwise_proof]
#[requires(cell < 256usize)]
#[ensures(result@ == free_prefix(words@, cell, 8))]
#[ensures(result <= 8usize)]
fn free_count_checked(words: [u64; 8], cell: usize) -> usize {
    let mut result = 0;
    #[invariant(produced.len() <= 8)]
    #[invariant(result@ == free_prefix(words@, cell, produced.len()))]
    #[invariant(result@ <= produced.len())]
    for level in 0..8 {
        let bit = coverage::LEVEL_STARTS[level] + (cell >> level);
        result += (words[bit / 64] & (1 << (bit % 64)) != 0) as usize;
    }
    result
}

#[check(terminates)]
#[erasure(super::largest_order)]
#[bitwise_proof]
#[ensures(result == if available == 0u8 { 8usize }
    else if available >= 128u8 { 7usize } else if available >= 64u8 { 6usize }
    else if available >= 32u8 { 5usize } else if available >= 16u8 { 4usize }
    else if available >= 8u8 { 3usize } else if available >= 4u8 { 2usize }
    else if available >= 2u8 { 1usize } else { 0usize })]
fn largest_order_proof(available: u8) -> usize {
    if available == 0 { ORDERS }
    else { (u8::BITS - 1 - available.leading_zeros()) as usize }
}

#[logic(open(self))]
fn pending(offset: usize, order: usize, cell: usize) -> Int {
    pearlite! { if offset@ / 256 <= cell@ && cell@ < offset@ / 256 + width(order)@ / 256 { 1 } else { 0 } }
}
#[logic(open(self))]
fn bit_is_set(words: creusot_std::logic::Seq<u64>, offset: usize, order: usize) -> bool {
    pearlite! { words[(packed_bit(offset, order) >> 6usize)@] & (1u64 << (packed_bit(offset, order) & 63usize)) != 0u64 }
}
#[logic(open(self))]
fn clear_effect(before: creusot_std::logic::Seq<u64>, after: creusot_std::logic::Seq<u64>, offset: usize, order: usize) -> bool {
    pearlite! { before.len() == 8 && after.len() == 8
        && forall<i> 0 <= i && i < 8 ==> after[i] == if i == (packed_bit(offset, order) >> 6usize)@ {
            before[i] & !(1u64 << (packed_bit(offset, order) & 63usize))
        } else { before[i] } }
}
#[logic(open(self))]
fn set_effect(before: creusot_std::logic::Seq<u64>, after: creusot_std::logic::Seq<u64>, offset: usize, order: usize) -> bool {
    pearlite! { before.len() == 8 && after.len() == 8
        && forall<i> 0 <= i && i < 8 ==> after[i] == if i == (packed_bit(offset, order) >> 6usize)@ {
            before[i] | (1u64 << (packed_bit(offset, order) & 63usize))
        } else { before[i] } }
}
