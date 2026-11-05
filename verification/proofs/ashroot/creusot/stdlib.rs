// Explicit conditional collection laws. These are specification leaves, not
// verified BTreeSet internals or physical allocation/ownership producers.
use super::*;
use creusot_std::logic::FSet;
use std::{borrow::Borrow, collections::TryReserveError};

#[trusted]
#[logic(opaque)]
pub fn contents<T>(set: BTreeSet<T>) -> FSet<T> { dead }

extern_spec! {
    impl<T: Ord> BTreeSet<T> {
        #[check(terminates)]
        #[ensures(result == contents(*self).contains(*value))]
        fn contains(&self, value: &T) -> bool;

        #[check(terminates)]
        #[ensures(contents(^self) == contents(*self).insert(value))]
        #[ensures(result == !contents(*self).contains(value))]
        fn insert(&mut self, value: T) -> bool;
    }
    impl<T> Vec<T> {
        #[check(terminates)]
        #[ensures((^self)@ == self@)]
        fn try_reserve(&mut self, additional: usize) -> core::result::Result<(), TryReserveError>;
    }
    impl<T, E> core::result::Result<T, E> {
        #[requires(forall<e: E> self == Err(e) ==> op.precondition((e,)))]
        #[ensures(match self {
            Ok(value) => result == Ok(value) && resolve(op),
            Err(error) => exists<mapped> result == Err(mapped) && op.postcondition_once((error,), mapped),
        })]
        fn map_err<F, O: FnOnce(E) -> F>(self, op: O) -> core::result::Result<T, F>;
    }
}
