//! Builtin indexing erasure fixtures; no allocator or pointer ownership claim.
use creusot_std::prelude::*;

#[trusted]
fn read(words: &[u64; 8], index: usize) -> u64 { words[index] }
#[trusted]
fn write(words: &mut [u64; 8], index: usize, value: u64) { words[index] = value; }
#[trusted]
fn combine(words: &mut [u64; 8], index: usize, value: u64) { words[index] |= value; }
#[trusted]
fn nested(words: &[[u64; 8]; 2], row: usize, column: usize) -> u64 { words[row][column] }
#[trusted]
fn selected_array(left: &mut [u64; 8], _right: &mut [u64; 8], index: usize, value: u64) {
    left[index] = value;
}

mod proof {
    use super::*;
    #[erasure(super::read)]
    #[requires(index < 8usize)]
    #[ensures(result == words@[index@])]
    fn checked_read(words: &[u64; 8], index: usize) -> u64 { words[index] }

    #[erasure(super::write)]
    #[requires(index < 8usize)]
    #[ensures((^words)@ == words@.set(index@, value))]
    fn checked_write(words: &mut [u64; 8], index: usize, value: u64) { words[index] = value; }

    #[erasure(super::combine)]
    #[requires(index < 8usize)]
    #[ensures((^words)@[index@] == words@[index@] | value)]
    #[ensures(forall<j: usize> j < 8usize && j != index ==> (^words)@[j@] == words@[j@])]
    fn checked_combine(words: &mut [u64; 8], index: usize, value: u64) { words[index] |= value; }

    #[erasure(super::nested)]
    #[requires(row < 2usize && column < 8usize)]
    #[ensures(result == words@[row@]@[column@])]
    fn checked_nested(words: &[[u64; 8]; 2], row: usize, column: usize) -> u64 { words[row][column] }

    #[erasure(super::selected_array)]
    #[requires(index < 8usize)]
    #[ensures((^left)@ == left@.set(index@, value))]
    #[ensures(^right == *right)]
    fn checked_selected_array(left: &mut [u64; 8], right: &mut [u64; 8], index: usize, value: u64) {
        left[index] = value;
    }
}

// Effects and out-of-bounds behavior are checked for structural correspondence,
// not logically proved. Their false precondition is restricted to this module.
#[trusted]
fn advance(calls: &mut usize, index: usize) -> usize { *calls += 1; index }
#[trusted]
fn mark(trace: &mut usize, tag: usize) -> usize { *trace = *trace * 10 + tag; 0 }
#[trusted]
fn effectful(words: &mut [u64; 8], calls: &mut usize, index: usize, value: u64) {
    words[advance(calls, index)] |= value;
}
#[trusted]
fn ordered(words: &[u64; 8], trace: &mut usize) -> u64 {
    words[mark(trace, 1)] + words[mark(trace, 2)]
}
#[trusted]
fn unchecked_read(words: &[u64; 8], index: usize) -> u64 { words[index] }

mod translation {
    use super::*;
    #[requires(false)]
    #[erasure(super::effectful)]
    fn checked_effectful(words: &mut [u64; 8], calls: &mut usize, index: usize, value: u64) {
        words[advance(calls, index)] |= value;
    }
    #[requires(false)]
    #[erasure(super::ordered)]
    fn checked_ordered(words: &[u64; 8], trace: &mut usize) -> u64 {
        words[mark(trace, 1)] + words[mark(trace, 2)]
    }
    #[requires(false)]
    #[erasure(super::unchecked_read)]
    fn checked_unchecked(words: &[u64; 8], index: usize) -> u64 { words[index] }
}

#[trusted]
fn receiver<'a>(words: &'a [u64; 8], trace: &mut usize) -> &'a [u64; 8] {
    *trace = *trace * 10 + 1;
    words
}
#[trusted]
fn receiver_order(words: &[u64; 8], trace: &mut usize) -> u64 { receiver(words, trace)[mark(trace, 2)] }
#[trusted]
fn assignment_order(words: &mut [u64; 8], trace: &mut usize) { words[mark(trace, 1)] = mark(trace, 2) as u64; }

#[trusted]
fn compound_order(words: &mut [u64; 8], trace: &mut usize) { words[mark(trace, 1)] |= mark(trace, 2) as u64; }

mod order_translation {
    use super::*;
    #[requires(false)]
    #[erasure(super::receiver_order)]
    fn checked_receiver(words: &[u64; 8], trace: &mut usize) -> u64 { receiver(words, trace)[mark(trace, 2)] }
    #[requires(false)]
    #[erasure(super::assignment_order)]
    fn checked_assignment_order(words: &mut [u64; 8], trace: &mut usize) { words[mark(trace, 1)] = mark(trace, 2) as u64; }
    #[requires(false)]
    #[erasure(super::assignment_order)]
    fn checked_assignment_rhs_first(words: &mut [u64; 8], trace: &mut usize) {
        let value = mark(trace, 2) as u64;
        words[mark(trace, 1)] = value;
    }
    #[requires(false)]
    #[erasure(super::compound_order)]
    fn checked_compound_order(words: &mut [u64; 8], trace: &mut usize) { words[mark(trace, 1)] |= mark(trace, 2) as u64; }
    #[requires(false)]
    #[erasure(super::compound_order)]
    fn checked_compound_rhs_first(words: &mut [u64; 8], trace: &mut usize) {
        let value = mark(trace, 2) as u64;
        words[mark(trace, 1)] |= value;
    }
}
