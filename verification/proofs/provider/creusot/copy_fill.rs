//! Explicit standard Copy-slice fill boundary, shared by native zero checks.
use creusot_std::prelude::*;

// Standard-library TCB: u8 fill writes exactly its borrowed slice. This is not
// a proof of core::slice's specialization or its compiled memset.
extern_spec! {
    impl<T: Copy> [T] {
        #[ensures((^self)@.len() == self@.len())]
        #[ensures(forall<i> 0 <= i && i < self@.len() ==> (^self)@[i] == value)]
        fn fill(&mut self, value: T);
    }
}

