//! Explicit denominator64 numeric stdlib leaf, refreshed by native Kani producer.
use creusot_std::prelude::*;

extern_spec! {
    impl usize {
        #[check(terminates)]
        #[requires(rhs == 64usize)]
        #[ensures(result@ == (self@ + 63) / 64)]
        #[ensures(self <= 256usize ==> result <= 4usize)]
        fn div_ceil(self, rhs: usize) -> usize;
    }
}

// Existing library ordering has no termination qualification on this method.
// Fresh native proofs gate the exact usize-only functional/termination leaf.
#[trusted]
#[check(terminates)]
#[erasure(<usize as Ord>::min)]
#[ensures(result == if left <= right { left } else { right })]
pub(super) fn minimum(left: usize, right: usize) -> usize { left.min(right) }
