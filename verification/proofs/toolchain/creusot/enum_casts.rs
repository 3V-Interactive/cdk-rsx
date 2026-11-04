//! Regression fixture for the verifier's restricted repr(u8) enum support.
//! The expected values are independent literals, deliberately not ordinals.
use creusot_std::prelude::*;

#[derive(::core::clone::Clone, Copy, DeepModel)]
#[repr(u8)]
pub enum Tag { Zero = 0, Last = 255, Middle = 17, AfterMiddle }

#[trusted]
#[creusot_std::prelude::constant(eval)]
const _: () = {
    assert!(Tag::Zero as u8 == 0 && Tag::Middle as u8 == 17 && Tag::Last as u8 == 255 && Tag::AfterMiddle as u8 == 18);
    assert!(Tag::Zero as u64 == 0 && Tag::Middle as u64 == 17 && Tag::Last as u64 == 255 && Tag::AfterMiddle as u64 == 18);
    assert!(Tag::Zero as usize == 0 && Tag::Middle as usize == 17 && Tag::Last as usize == 255 && Tag::AfterMiddle as usize == 18);
};

// Unverified source-body erasure targets, never proof callees.
#[trusted]
fn byte(tag: Tag) -> u8 { tag as u8 }
#[trusted]
fn wide(tag: Tag) -> u64 { tag as u64 }
#[trusted]
fn native(tag: Tag) -> usize { tag as usize }

mod proof {
    use super::*;

    #[logic(open(self))]
    fn expected_byte(tag: Tag) -> u8 {
        match tag { Tag::Zero => 0u8, Tag::Middle => 17u8, Tag::Last => 255u8, Tag::AfterMiddle => 18u8 }
    }
    #[logic(open(self))]
    fn expected_wide(tag: Tag) -> u64 {
        match tag { Tag::Zero => 0u64, Tag::Middle => 17u64, Tag::Last => 255u64, Tag::AfterMiddle => 18u64 }
    }
    #[logic(open(self))]
    fn expected_native(tag: Tag) -> usize {
        match tag { Tag::Zero => 0usize, Tag::Middle => 17usize, Tag::Last => 255usize, Tag::AfterMiddle => 18usize }
    }

    #[erasure(super::byte)]
    #[ensures(result == expected_byte(tag))]
    fn checked_byte(tag: Tag) -> u8 { tag as u8 }

    #[bitwise_proof]
    #[erasure(super::byte)]
    #[ensures(result == expected_byte(tag))]
    fn checked_byte_bv(tag: Tag) -> u8 { tag as u8 }

    #[erasure(super::wide)]
    #[ensures(result == expected_wide(tag))]
    fn checked_wide(tag: Tag) -> u64 { tag as u64 }

    #[bitwise_proof]
    #[erasure(super::wide)]
    #[ensures(result == expected_wide(tag))]
    fn checked_wide_bv(tag: Tag) -> u64 { tag as u64 }

    #[erasure(super::native)]
    #[ensures(result == expected_native(tag))]
    fn checked_native(tag: Tag) -> usize { tag as usize }

    #[bitwise_proof]
    #[erasure(super::native)]
    #[ensures(result == expected_native(tag))]
    fn checked_native_bv(tag: Tag) -> usize { tag as usize }

    #[logic(open(self))]
    #[ensures(result == expected_byte(tag))]
    fn logical_byte(tag: Tag) -> u8 { tag as u8 }
    #[logic(open(self))]
    #[ensures(result == expected_wide(tag))]
    fn logical_wide(tag: Tag) -> u64 { tag as u64 }
    #[logic(open(self))]
    #[ensures(result == expected_native(tag))]
    fn logical_native(tag: Tag) -> usize { tag as usize }

    #[check(ghost)]
    fn logic_context(tag: Tag) {
        proof_assert!(logical_byte(tag) == expected_byte(tag));
        proof_assert!(logical_wide(tag) == expected_wide(tag));
        proof_assert!(logical_native(tag) == expected_native(tag));
        proof_assert!((tag as u8) == expected_byte(tag));
        proof_assert!((tag as u64) == expected_wide(tag));
        proof_assert!((tag as usize) == expected_native(tag));
    }

    #[check(ghost)]
    #[bitwise_proof]
    fn logic_context_bv(tag: Tag) {
        proof_assert!((tag as u8) == expected_byte(tag));
        proof_assert!((tag as u64) == expected_wide(tag));
        proof_assert!((tag as usize) == expected_native(tag));
    }

    #[check(ghost)]
    fn ghost_program_context(tag: Tag) {
        let byte = tag as u8;
        let wide = tag as u64;
        let native = tag as usize;
        proof_assert!(byte == expected_byte(tag));
        proof_assert!(wide == expected_wide(tag));
        proof_assert!(native == expected_native(tag));
    }

    #[check(ghost)]
    #[bitwise_proof]
    fn ghost_program_context_bv(tag: Tag) {
        let byte = tag as u8;
        let wide = tag as u64;
        let native = tag as usize;
        proof_assert!(byte == expected_byte(tag));
        proof_assert!(wide == expected_wide(tag));
        proof_assert!(native == expected_native(tag));
    }
}
