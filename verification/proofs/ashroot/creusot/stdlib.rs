// Explicit conditional collection laws. These are specification leaves, not
// verified BTreeSet internals or physical allocation/ownership producers.
// Domain: Eq and Ord are pure, deterministic, total and agree with the pinned
// Creusot cmp.rs contracts: eq iff deep models equal, and cmp equals cmp_log.
// Borrow<Q> preserves that ordering (the ordinary BTreeSet borrowed-key law).
// OrdLogic supplies total-order laws. These behavioral premises are trusted;
// the injective identity premise below is explicit at each collection call.
use super::*;
use creusot_std::logic::FSet;
use std::{alloc::Allocator, borrow::Borrow, collections::TryReserveError};

#[trusted]
#[logic(opaque)]
pub fn contents<T: DeepModel, A: Allocator + std::clone::Clone>(_set: BTreeSet<T, A>) -> FSet<T::DeepModelTy> { dead }

#[logic(open)]
pub fn model_injective<T: DeepModel>() -> bool {
    pearlite! { forall<left: T, right: T> left.deep_model() == right.deep_model() ==> left == right }
}

extern_spec! {
    impl<T: DeepModel> BTreeSet<T> {
        // Empty construction has no membership, comparison or allocation claim.
        #[check(ghost)]
        #[ensures(contents(result) == FSet::empty())]
        fn new() -> BTreeSet<T>;
    }
    impl<T: Ord + DeepModel<DeepModelTy: OrdLogic>, A: Allocator + std::clone::Clone> BTreeSet<T, A> {
        #[check(terminates)]
        #[requires(model_injective::<T>())]
        #[ensures(result == contents(*self).contains(value.deep_model()))]
        fn contains<Q: ?Sized + Ord + DeepModel<DeepModelTy = T::DeepModelTy>>(&self, value: &Q) -> bool where T: Borrow<Q>;

        #[check(terminates)]
        #[requires(model_injective::<T>())]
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
