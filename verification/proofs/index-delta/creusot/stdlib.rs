// Explicit external laws: these do not prove BTreeSet internals or allocation.
use super::*;
use std::{alloc::Allocator, borrow::Borrow, collections::BTreeSet};
#[trusted]
#[logic(opaque)]
pub fn contents<T: DeepModel, A: Allocator + std::clone::Clone>(_set: BTreeSet<T,A>) -> FSet<T::DeepModelTy> { dead }
#[logic(open)]
pub fn injective<T: DeepModel>() -> bool {
    pearlite! { forall<x: T, y: T> x.deep_model() == y.deep_model() ==> x == y }
}
extern_spec! {
    impl<T: DeepModel> BTreeSet<T> {
        #[check(ghost)]
        #[ensures(contents(result) == FSet::empty())]
        fn new() -> BTreeSet<T>;
    }
    impl<T: Ord + DeepModel<DeepModelTy: OrdLogic>, A: Allocator + std::clone::Clone> BTreeSet<T,A> {
        #[requires(injective::<T>())]
        #[ensures(contents(^self) == contents(*self).insert(value.deep_model()))]
        fn insert(&mut self, value: T) -> bool;
        #[requires(injective::<T>())]
        #[ensures(contents(^self) == contents(*self).remove(value.deep_model()))]
        fn remove<Q: ?Sized + Ord + DeepModel<DeepModelTy = T::DeepModelTy>>(&mut self, value: &Q) -> bool where T: Borrow<Q>;
    }
}
