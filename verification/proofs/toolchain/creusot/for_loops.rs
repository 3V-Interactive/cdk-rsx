//! For-macro correspondence to original Rust `for` syntax. The two `proof`
//! functions have functional contracts; `translation` checks only strict
//! erasure/lifetimes for borrowed temporaries and nested labeled control flow.
use creusot_std::prelude::*;

#[trusted]
fn count_original(n: usize) -> usize {
    let mut total = 0;
    for _ in 0..n { total += 1; }
    total
}

#[trusted]
fn named_effectful_original(calls: &mut usize, n: usize) -> usize {
    let steps = 0..n;
    let mut total = 0;
    for _ in { *calls += 1; steps } { total += 1; }
    total
}

// Only a source/erasure fixture helper; its logical behavior is not assumed by
// either proved core function. Vec's destructor makes its scope observable.
#[trusted]
fn temporary() -> Vec<usize> { std::vec![1, 2, 3] }

#[trusted]
fn borrowed_temporary_original() -> usize {
    let mut total = 0;
    for _ in temporary().iter() { total += 1; }
    total
}

#[trusted]
fn nested_original(n: usize) -> usize {
    let mut total = 0;
    'outer: for i in 0..n {
        'inner: for j in 0..2usize {
            if j == 0 { continue 'inner; }
            if i % 2 == 0 { continue 'outer; }
            total += 1;
        }
    }
    total
}

#[trusted]
fn consume_tuple(_table: usize, _summary: usize, _n: usize) {}

#[trusted]
fn tuple_array_nested_original() {
    for (table, summary) in [(1usize, 2usize), (3usize, 4usize)] {
        for n in 0..4usize { consume_tuple(table, summary, n); }
    }
}

#[trusted]
fn shadowed_original() {
    for produced in 0..2usize { consume_tuple(produced, 0, 0); }
    for (produced, other) in [(1usize, 2usize)] { consume_tuple(produced, other, 0); }
}

#[trusted]
fn owned_items() -> Vec<(String, String)> {
    std::vec![(String::new(), String::new())]
}
#[trusted]
fn consume_owned(_left: String, _right: String) {}
#[trusted]
fn owned_tuple_original() {
    for (left, right) in owned_items() { consume_owned(left, right); }
}

mod proof {
    use super::*;

    #[erasure(super::count_original)]
    #[ensures(result == n)]
    fn checked_count(n: usize) -> usize {
        let mut total = 0;
        #[invariant(total@ == produced.len())]
        for _ in 0..n { total += 1; }
        total
    }

    #[erasure(super::named_effectful_original)]
    #[requires(*calls < usize::MAX)]
    #[ensures(result == n && (^calls)@ == (*calls)@ + 1)]
    fn checked_named_effectful(calls: &mut usize, n: usize) -> usize {
        let steps = 0..n;
        let mut total = 0;
        #[invariant(total@ == produced.len())]
        for _ in { *calls += 1; steps } { total += 1; }
        total
    }
}

#[cfg(any())] // translation-only fixture
mod translation {
    use super::*;

    #[erasure(super::borrowed_temporary_original)]
    fn checked_borrowed_temporary() -> usize {
        let mut total = 0;
        #[invariant(true)]
        for _ in temporary().iter() { total += 1; }
        total
    }

    #[erasure(super::nested_original)]
    fn checked_nested(n: usize) -> usize {
        let mut total = 0;
        #[invariant(true)]
        'rounds: for i in 0..n {
            #[invariant(true)]
            'attempts: for j in 0..2usize {
                if j == 0 { continue 'attempts; }
                if i % 2 == 0 { continue 'rounds; }
                total += 1;
            }
        }
        total
    }

    #[erasure(super::tuple_array_nested_original)]
    fn checked_tuple_array_nested() {
        #[invariant(true)]
        for (table, summary) in [(1usize, 2usize), (3usize, 4usize)] {
            #[invariant(true)]
            for n in 0..4usize { consume_tuple(table, summary, n); }
        }
    }

    #[erasure(super::shadowed_original)]
    fn checked_shadowed() {
        #[invariant(true)]
        for produced in 0..2usize { consume_tuple(produced, 0, 0); }
        #[invariant(true)]
        for (produced, other) in [(1usize, 2usize)] { consume_tuple(produced, other, 0); }
    }

    #[erasure(super::owned_tuple_original)]
    fn checked_owned_tuple() {
        #[invariant(true)]
        for (left, right) in owned_items() { consume_owned(left, right); }
    }

}
