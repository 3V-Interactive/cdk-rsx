//! Explicit native64 scalar/library leaves absent from the pinned metadata.
//! as_ptr has NO origin, address, dereference, aliasing or permission guarantee.
//! The root-only branch never reads the pointer or provider metadata.
use creusot_std::prelude::*;

extern_spec! {
    impl<T, A: std::alloc::Allocator> Vec<T, A> {
        #[check(ghost)]
        fn as_ptr(&self) -> *const T;
    }

    impl core::convert::TryFrom<u64> for usize {
        #[ensures(match result { Ok(value) => value@ == input@, Err(_) => false })]
        fn try_from(input: u64) -> core::result::Result<usize, core::num::TryFromIntError>;
    }

    // Same law as the already explicit Ashroot map_err declaration. It remains
    // a standard-library specification leaf, not a verified generic body.
    impl<T, E> core::result::Result<T, E> {
        #[requires(forall<e: E> self == Err(e) ==> op.precondition((e,)))]
        #[ensures(match self {
            Ok(value) => result == Ok(value) && resolve(op),
            Err(error) => exists<mapped> result == Err(mapped) && op.postcondition_once((error,), mapped),
        })]
        fn map_err<F, O: FnOnce(E) -> F>(self, op: O) -> core::result::Result<T, F>;
    }
}
