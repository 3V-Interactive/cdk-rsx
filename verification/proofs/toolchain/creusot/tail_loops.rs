//! Never-to-value loop coercions retain exact nested control-flow targets.
use creusot_std::prelude::*;

#[trusted]
fn tail(mut n: usize) -> usize {
    loop {
        if n == 0 { return n; }
        n -= 1;
        continue;
    }
}

#[trusted]
fn nested(mut n: usize) -> usize {
    'outer: loop {
        if n == 0 { return 0; }
        n -= 1;
        let mut m = 2usize;
        'inner: loop {
            if m == 0 { continue 'outer; }
            m -= 1;
            if m == 1 { continue 'inner; }
            if n == 0 { return 0; }
        }
    }
}

mod proof {
    use super::*;

    #[erasure(super::tail)]
    #[check(terminates)]
    #[ensures(result == 0usize)]
    fn checked_tail(mut n: usize) -> usize {
        #[variant(n@)]
        loop {
            if n == 0 { return n; }
            n -= 1;
            continue;
        }
    }

    #[erasure(super::nested)]
    #[ensures(result == 0usize)]
    fn checked_nested(mut n: usize) -> usize {
        #[invariant(true)]
        'rounds: loop {
            if n == 0 { return 0; }
            n -= 1;
            let mut m = 2usize;
            #[invariant(m <= 2usize)]
            'attempts: loop {
                if m == 0 { continue 'rounds; }
                m -= 1;
                if m == 1 { continue 'attempts; }
                if n == 0 { return 0; }
            }
        }
    }
}
