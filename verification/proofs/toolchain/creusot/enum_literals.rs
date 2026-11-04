//! Exact erasure of literal enum constructors, including zero-sized variants.
use creusot_std::prelude::*;

#[derive(DeepModel)]
#[repr(u8)]
enum Tag { Runtime = 1, Store = 2, Control = 3, AfterControl }

#[trusted]
fn literal_control() -> u8 { Tag::Control as u8 }

#[trusted]
fn literal_is_control(value: u8) -> bool { value == Tag::Control as u8 }

#[trusted]
fn literal_after_control() -> u8 { Tag::AfterControl as u8 }

mod proof {
    use super::*;

    #[erasure(super::literal_control)]
    #[ensures(result == 3u8)]
    fn checked_literal_control() -> u8 { Tag::Control as u8 }

    #[erasure(super::literal_is_control)]
    #[ensures(result == (value == 3u8))]
    fn checked_literal_is_control(value: u8) -> bool { value == Tag::Control as u8 }

    #[erasure(super::literal_after_control)]
    #[ensures(result == 4u8)]
    fn checked_literal_after_control() -> u8 { Tag::AfterControl as u8 }
}
