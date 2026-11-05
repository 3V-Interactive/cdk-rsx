//! Native evaluation-order witnesses for the strict-erasure index controls.
//! Compile with the pinned production compiler; no verifier or allocator claim.
use std::panic::{catch_unwind, AssertUnwindSafe};

fn read_after_index(mut words: [u64; 1]) -> u64 {
    words[{ words[0] = 1; 0usize }]
}
fn copied_before_index(mut words: [u64; 1]) -> u64 {
    let saved = words;
    saved[{ words[0] = 1; 0usize }]
}
fn read_after_index_spelled(mut words: [u64; 1]) -> u64 {
    let index = { words[0] = 1; 0usize };
    words[index]
}
fn nested_read_effect(words: &[[u64; 1]; 1], row: usize, calls: &mut usize) -> u64 {
    words[row][{ *calls += 1; 0usize }]
}
fn hoisted_nested_read(words: &[[u64; 1]; 1], row: usize, calls: &mut usize) -> u64 {
    let column = { *calls += 1; 0usize };
    words[row][column]
}
fn nested_write_effect(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
    words[row][{ *calls += 1; 0usize }] = 7;
}
fn hoisted_nested_write(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
    let column = { *calls += 1; 0usize };
    words[row][column] = 7;
}
fn nested_compound_effect(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
    words[row][{ *calls += 1; 0usize }] |= 7;
}
fn hoisted_nested_compound(words: &mut [[u64; 1]; 1], row: usize, calls: &mut usize) {
    let column = { *calls += 1; 0usize };
    words[row][column] |= 7;
}
fn mark(trace: &mut usize, tag: usize) -> usize {
    *trace = *trace * 10 + tag;
    0
}

fn main() {
    assert_eq!(read_after_index([99]), 1);
    assert_eq!(copied_before_index([99]), 99);
    assert_eq!(read_after_index_spelled([99]), 1);

    // Catching the panic makes the ordering difference observable. Each direct
    // form checks the outer row before the inner effect; each hoist reverses it.
    let mut calls = 0;
    assert!(catch_unwind(AssertUnwindSafe(|| nested_read_effect(&[[0]], 1, &mut calls))).is_err());
    assert_eq!(calls, 0);
    assert!(catch_unwind(AssertUnwindSafe(|| hoisted_nested_read(&[[0]], 1, &mut calls))).is_err());
    assert_eq!(calls, 1);
    for (direct, hoisted) in [
        (nested_write_effect as fn(&mut [[u64; 1]; 1], usize, &mut usize),
         hoisted_nested_write as fn(&mut [[u64; 1]; 1], usize, &mut usize)),
        (nested_compound_effect as fn(&mut [[u64; 1]; 1], usize, &mut usize),
         hoisted_nested_compound as fn(&mut [[u64; 1]; 1], usize, &mut usize)),
    ] {
        let mut words = [[8]];
        let mut calls = 0;
        assert!(catch_unwind(AssertUnwindSafe(|| direct(&mut words, 1, &mut calls))).is_err());
        assert_eq!((calls, words), (0, [[8]]));
        assert!(catch_unwind(AssertUnwindSafe(|| hoisted(&mut words, 1, &mut calls))).is_err());
        assert_eq!((calls, words), (1, [[8]]));
    }

    let mut words = [[8]];
    let mut calls = 0;
    assert_eq!(nested_read_effect(&words, 0, &mut calls), 8);
    assert_eq!(calls, 1);
    nested_write_effect(&mut words, 0, &mut calls);
    assert_eq!((calls, words), (2, [[7]]));
    nested_compound_effect(&mut words, 0, &mut calls);
    assert_eq!((calls, words), (3, [[7]]));

    let mut trace = 0;
    let mut array = [0u64];
    array[mark(&mut trace, 1)] = mark(&mut trace, 2) as u64;
    assert_eq!(trace, 21);
    trace = 0;
    array[mark(&mut trace, 1)] |= mark(&mut trace, 2) as u64;
    assert_eq!(trace, 21);
    println!("INDEX_READ_AFTER_EFFECT; EACH_BOUNDS_CHECK_BEFORE_NEXT_INDEX; ASSIGNMENT_RHS_FIRST");
}
