//! Quiescent teardown of this thread's codec caches.
//!
//! The SDK invokes the registered provider after application, timer and executor
//! teardown. No builder, deserializer, type-export operation or library work may
//! be active. Other owners must drop their own header/type aliases; clearing a
//! cache never force-frees them. Owned decoded values and output bytes remain valid.
use cdk_rsx_executor::lifecycle::CleanupProvider;

thread_local! {
    static CACHES: CleanupProvider = const {
        CleanupProvider::new("Candid caches", reset_caches, caches_are_empty)
    };
}

pub(crate) fn register() {
    CleanupProvider::register(&CACHES);
}

/// Drop every cache owner after releasing each TLS borrow. Reusable and idempotent;
/// type-name disambiguation restarts from a fresh runtime on subsequent use.
pub fn reset_caches() {
    crate::de::clear_header_cache();
    crate::ser::clear_header_cache();
    crate::types::internal::reset_caches();
}

/// Pure allocation-free inspection, including both type-name maps.
pub fn caches_are_empty() -> bool {
    cache_stats() == CacheStats::default()
}

/// Cache ownership counts, excluding graph sizes and aliases held by other owners.
#[doc(hidden)]
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct CacheStats {
    pub encoded_headers: usize,
    pub decoded_header: bool,
    pub types: usize,
    pub docs: usize,
    pub type_ids: usize,
    pub type_names: usize,
    pub name_indices: usize,
}

#[doc(hidden)]
pub fn cache_stats() -> CacheStats {
    let [types, docs, type_ids, type_names, name_indices] = crate::types::internal::cache_sizes();
    CacheStats {
        encoded_headers: crate::ser::header_cache_len(),
        decoded_header: !crate::de::header_cache_is_empty(),
        types,
        docs,
        type_ids,
        type_names,
        name_indices,
    }
}
