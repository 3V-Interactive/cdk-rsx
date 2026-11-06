//! Explicit pinned standard arithmetic leaf; no power law is assumed.
use creusot_std::prelude::*;
extern_spec! {
    impl u128 {
        #[requires(0u128 < rhs)]
        #[ensures(result@ == (self@ + rhs@ - 1) / rhs@)]
        const fn div_ceil(self, rhs: u128) -> u128;
    }
}
