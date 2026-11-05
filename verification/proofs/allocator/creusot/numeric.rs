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
