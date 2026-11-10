//! A data-only admission contract, independent of physical upgrade certificates.
use core::{marker::PhantomData, num::*};

/// Data whose owned allocations all remain in Nyxus's persistent-heap domain.
///
/// This does not certify Rust layouts across binaries or semantic compatibility.
/// The separately compiled ABI/schema guard and module contract do that before
/// any saved pointer is interpreted. There are deliberately no implementations
/// for Global Vec/String/Rc/Box, references (including static references), raw
/// pointers, callbacks, trait objects, futures, guards or arbitrary opaque types.
/// Derive checks every record/variant field; unions are unsupported.
///
/// # Safety
/// Every reachable owned allocation must use the permanent retained authority;
/// every application field must satisfy this contract. Shared access must not
/// permit logical data mutation without a write capability; approved collection
/// internals may keep private allocator/count metadata. No value carries a vtable,
/// code/static address, transient allocation/reference, active loan or hidden
/// owning module attachment. Implementations for opaque infrastructure must be
/// reviewed and included in the separate compiled ABI/semantic contracts.
/// The required own interpretation policy covers opaque implementation, Drop,
/// helper and encoded generic contracts. Derives capture the selected declaration;
/// custom comparator/Drop/serializer bodies and active configuration remain
/// explicit inputs of the frozen memory owner. Do not recursively evaluate child
/// policies: compiled admission metadata follows physical typed edges with a
/// visited set. Encoded retained carriers separately qualify their codec payloads;
/// an unused Codec API is not part of a native interpretation policy.
/// Ordinary Rust strong cycles/forgotten values remain ordinary leaks.
/// This recursive contract is also the retained-to-Runtime exclusion proof used
/// when a quiescent KEEP startup discards old Runtime page runs. An unsafe impl
/// must audit opaque kernel edges as well as application fields; matching ABI
/// layouts alone do not prove that exclusion. Invalid unsafe impls or raw codec
/// escapes are outside this contract. No recovery guesses a forgotten retained
/// Rc count or calls an unreachable destructor.
///
/// Global-owned values are rejected even when their lifetime is static:
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { bytes: std::vec::Vec<u8> }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { callback: fn(u64) -> u64 }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { text: &'static str }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { text: std::string::String }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { value: std::rc::Rc<u64> }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { value: std::boxed::Box<u64> }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { pointer: *const u64 }
/// ```
/// Recursion does not admit Global owners hidden inside inline wrappers:
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { nested: Option<[std::vec::Vec<u8>; 2]> }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { nested: Result<std::boxed::Box<u64>, u64> }
/// ```
/// A raw Runtime address cannot acquire admission by being wrapped:
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { runtime: Option<*mut u8> }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { borrowed: Option<&'static [u8]> }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { code: [Option<fn(u64) -> u64>; 2] }
/// ```
/// Interior-mutability cells would permit writes through a read-only data view:
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { value: std::cell::Cell<u64> }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { value: std::cell::RefCell<u64> }
/// ```
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// #[derive(NyxusData)]
/// struct Bad { value: std::cell::UnsafeCell<u64> }
/// ```
/// The associated constant intentionally prevents a dyn-compatible marker:
/// ```compile_fail
/// use cdk_rsx_engine_nyxus::NyxusData;
/// use std::rc::Rc;
/// fn bad(_: Rc<dyn NyxusData>) {}
/// ```
pub unsafe trait NyxusData: 'static {
    /// This type's own interpretation recipe, without recursively evaluating
    /// child policies. The compiled ABI walk collects those children once.
    /// Opaque implementations must cover their implementation, Drop and helpers.
    #[doc(hidden)]
    const __NYXUS_POLICY: [u8; 32];
    #[doc(hidden)]
    const __NYXUS_DATA: () = ();
}
/// Metadata-only bridge. No receiver is dereferenced and no data is accessed.
#[doc(hidden)]
pub trait Interpretation: interpretation_sealed::Sealed {
    fn policy(self: *const Self) -> [u8; 32];
}
mod interpretation_sealed {
    pub trait Sealed {}
    impl<T: super::NyxusData + ?Sized> Sealed for T {}
}
impl<T: NyxusData + ?Sized> Interpretation for T {
    fn policy(self: *const Self) -> [u8; 32] {
        T::__NYXUS_POLICY
    }
}
macro_rules! scalar {
    ($($t:ty),* $(,)?) => {$(
        // SAFETY: these scalar values contain no references or allocations.
        unsafe impl NyxusData for $t { const __NYXUS_POLICY: [u8; 32] = [0; 32]; }
    )*};
}
scalar!(
    (),
    bool,
    char,
    u8,
    u16,
    u32,
    u64,
    u128,
    usize,
    i8,
    i16,
    i32,
    i64,
    i128,
    isize,
    f32,
    f64,
    NonZeroU8,
    NonZeroU16,
    NonZeroU32,
    NonZeroU64,
    NonZeroU128,
    NonZeroUsize,
    NonZeroI8,
    NonZeroI16,
    NonZeroI32,
    NonZeroI64,
    NonZeroI128,
    NonZeroIsize
);
// SAFETY: these inline aggregate/data wrappers own only admitted element data.
unsafe impl<T: NyxusData, const N: usize> NyxusData for [T; N] {
    const __NYXUS_POLICY: [u8; 32] = [0; 32];
}
unsafe impl<T: NyxusData> NyxusData for [T] {
    const __NYXUS_POLICY: [u8; 32] = [0; 32];
}
unsafe impl NyxusData for str {
    const __NYXUS_POLICY: [u8; 32] = [0; 32];
}
unsafe impl<T: NyxusData> NyxusData for Option<T> {
    const __NYXUS_POLICY: [u8; 32] = [0; 32];
}
unsafe impl<T: NyxusData, E: NyxusData> NyxusData for Result<T, E> {
    const __NYXUS_POLICY: [u8; 32] = [0; 32];
}
unsafe impl<T: NyxusData + ?Sized> NyxusData for PhantomData<T> {
    const __NYXUS_POLICY: [u8; 32] = [0; 32];
}
macro_rules! tuple {
    ($($t:ident),+) => {
        // SAFETY: all tuple components satisfy the recursive data contract.
        unsafe impl<$($t: NyxusData),+> NyxusData for ($($t,)+) { const __NYXUS_POLICY: [u8; 32] = [0; 32]; }
    };
}
tuple!(A);
tuple!(A, B);
tuple!(A, B, C);
tuple!(A, B, C, D);
tuple!(A, B, C, D, E);
tuple!(A, B, C, D, E, F);
tuple!(A, B, C, D, E, F, G);
tuple!(A, B, C, D, E, F, G, H);

// SAFETY: pinned ic_principal0.1.5 Principal is an inline Copy record containing
// only len:u8 and bytes:[u8;29]. Its constructors maintain len<=29. It owns no
// allocation, cell, code/static address or borrowed pointer. The exact external
// physical layout/semantic schema still belongs in the separate ABI certificate.
unsafe impl NyxusData for ic_principal::Principal {
    const __NYXUS_POLICY: [u8; 32] = [0; 32];
}
