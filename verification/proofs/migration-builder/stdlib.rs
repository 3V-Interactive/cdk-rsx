//! Explicit standard integer leaves. These are not builder/shape axioms.
use creusot_std::prelude::*;
extern_spec! {
    impl u128 {
        #[requires(0 <= super::model::power(self@,exp@) && super::model::power(self@,exp@) <= u128::MAX@)]
        #[ensures(result@ == super::model::power(self@,exp@))]
        const fn pow(self, exp: u32) -> u128;
        #[requires(0u128 < rhs)]
        #[ensures(result@ == (self@ + rhs@ - 1) / rhs@)]
        const fn div_ceil(self, rhs: u128) -> u128;
    }
}
