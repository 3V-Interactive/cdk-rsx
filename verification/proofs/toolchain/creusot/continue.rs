//! Exact-body erasure fixtures for continue kind, nesting and loop targets.
use creusot_std::prelude::*;

#[trusted]
fn simple(n: usize) -> usize {
    let mut i = 0;
    let mut total = 0;
    while i < n {
        i += 1;
        if i % 2 == 0 { continue; }
        total += 1;
    }
    total
}

#[trusted]
fn nested(n: usize) -> usize {
    let mut i = 0;
    let mut total = 0;
    'outer: while i < n {
        i += 1;
        let mut j = 0usize;
        'inner: while j < 2 {
            j += 1;
            if j == 1 { continue 'inner; }
            if i % 2 == 0 { continue 'outer; }
            total += 1;
        }
    }
    total
}

mod proof {
    use super::*;

    #[erasure(super::simple)]
    #[check(terminates)]
    #[ensures(result <= n)]
    fn checked_simple(n: usize) -> usize {
        let mut i = 0;
        let mut total = 0;
        #[invariant(total <= i && i <= n)]
        #[variant(n@ - i@)]
        while i < n {
            i += 1;
            if i % 2 == 0 { continue; }
            total += 1;
        }
        total
    }

    // Renaming both labels must still pass the existing alpha correspondence.
    #[erasure(super::nested)]
    #[check(terminates)]
    #[ensures(result <= n)]
    fn checked_nested(n: usize) -> usize {
        let mut i = 0;
        let mut total = 0;
        #[invariant(total <= i && i <= n)]
        #[variant(n@ - i@)]
        'rounds: while i < n {
            i += 1;
            let mut j = 0usize;
            #[invariant(j <= 2usize && total <= i)]
            #[invariant(j < 2usize ==> total < i)]
            #[variant(2 - j@)]
            'attempts: while j < 2 {
                j += 1;
                if j == 1 { continue 'attempts; }
                if i % 2 == 0 { continue 'rounds; }
                total += 1;
            }
        }
        total
    }
}
