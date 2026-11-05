// Explicit conditional collection laws. These are specification leaves, not
// verified BTreeSet internals or physical allocation/ownership producers.
use super::*;
use creusot_std::logic::FSet;
use std::{alloc::Allocator, borrow::Borrow, collections::TryReserveError};

#[trusted]
#[logic(opaque)]
pub fn contents<T: DeepModel, A: Allocator + std::clone::Clone>(_set: BTreeSet<T, A>) -> FSet<T::DeepModelTy> { dead }

extern_spec! {
    impl<T: Ord + DeepModel, A: Allocator + std::clone::Clone> BTreeSet<T, A> {
        #[check(terminates)]
        #[ensures(result == contents(*self).contains(value.deep_model()))]
        fn contains<Q: ?Sized + Ord + DeepModel<DeepModelTy = T::DeepModelTy>>(&self, value: &Q) -> bool where T: Borrow<Q>;

        #[check(terminates)]
        #[ensures(contents(^self) == contents(*self).insert(value.deep_model()))]
        #[ensures(result == !contents(*self).contains(value.deep_model()))]
        fn insert(&mut self, value: T) -> bool;
    }
    impl<T, A: Allocator> Vec<T, A> {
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
