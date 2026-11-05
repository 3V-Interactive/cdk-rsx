//! Source-linked buddy geometry and permission-aware metadata operations.
use super::*;
use creusot_std::{ghost::Perm, prelude::*};
#[path="numeric.rs"] mod numeric;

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
