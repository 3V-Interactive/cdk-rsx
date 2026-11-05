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
#[trusted]
fn read_after_index(mut words: [u64; 1]) -> u64 {
    words[{ words[0] = 1; 0usize }]
}
#[trusted]
fn nested_read_effect(words: &[[u64; 1]; 1], row: usize, calls: &mut usize) -> u64 {
    words[row][{ *calls += 1; 0usize }]
}
#[trusted]
fn nested_write_effect(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
    words[row][{ *calls += 1; 0usize }] = 7;
}
#[trusted]
fn nested_compound_effect(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
    words[row][{ *calls += 1; 0usize }] |= 7;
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

    // No precondition: the mutation is in bounds and the later read sees it.
    #[erasure(super::read_after_index)]
    #[ensures(result == 1u64)]
    fn checked_read_after_index(mut words: [u64; 1]) -> u64 {
        words[{ words[0] = 1; 0usize }]
    }

    #[erasure(super::read_after_index)]
    #[ensures(result == 1u64)]
    fn checked_read_after_index_spelled(mut words: [u64; 1]) -> u64 {
        let index = { words[0] = 1; 0usize };
        words[index]
    }

    fn read_after_index_client() {
        let first_result = checked_read_after_index([99u64]);
        assert!(first_result == 1u64);
        let spelled_result = checked_read_after_index_spelled([99u64]);
        assert!(spelled_result == 1u64);
    }

    #[erasure(super::nested_read_effect)]
    #[requires(row < 1usize && *calls < usize::MAX)]
    #[ensures(result == words@[row@]@[0])]
    #[ensures((^calls)@ == (*calls)@ + 1)]
    fn checked_nested_read_effect(words: &[[u64; 1]; 1], row: usize, calls: &mut usize) -> u64 {
        words[row][{ *calls += 1; 0usize }]
    }

    #[erasure(super::nested_write_effect)]
    #[requires(row < 1usize && *calls < usize::MAX)]
    #[ensures((^words)@[0]@[0] == 7u64)]
    #[ensures((^calls)@ == (*calls)@ + 1)]
    fn checked_nested_write_effect(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
        words[row][{ *calls += 1; 0usize }] = 7;
    }

    #[erasure(super::nested_compound_effect)]
    #[requires(row < 1usize && *calls < usize::MAX)]
    #[ensures((^words)@[0]@[0] == words@[0]@[0] | 7u64)]
    #[ensures((^calls)@ == (*calls)@ + 1)]
    fn checked_nested_compound_effect(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
        words[row][{ *calls += 1; 0usize }] |= 7;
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

#[cfg(any())] // translation-only fixture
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

#[cfg(any())] // translation-only fixture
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

// These checks exercise ordinary overloaded calls, not builtin Index nodes.
struct Indexed { words: [u64; 1] }
impl core::ops::Index<usize> for Indexed {
    type Output = u64;
    #[trusted]
    fn index(&self, index: usize) -> &u64 { &self.words[index] }
}
impl core::ops::IndexMut<usize> for Indexed {
    #[trusted]
    fn index_mut(&mut self, index: usize) -> &mut u64 { &mut self.words[index] }
}
#[trusted]
fn overloaded_read(words: &Indexed, index: usize) -> u64 { words[index] }
#[trusted]
fn overloaded_write(words: &mut Indexed, index: usize, value: u64) { words[index] = value; }
#[cfg(any())] // translation-only fixture
mod overload_translation {
    use super::*;
    #[requires(false)]
    #[erasure(super::overloaded_read)]
    fn checked_overloaded_read(words: &Indexed, index: usize) -> u64 { words[index] }
    #[requires(false)]
    #[erasure(super::overloaded_write)]
    fn checked_overloaded_write(words: &mut Indexed, index: usize, value: u64) { words[index] = value; }
}
