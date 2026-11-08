//! Collections selected explicitly by their storage engine.
//! Nyxus carriers use persistent heap allocation; Hylix carriers use stable bytes.
//! Module ownership and lifecycle belong to Store.
#![feature(allocator_ext, btreemap_alloc)]
#![deny(unsafe_op_in_unsafe_fn)]
pub mod hylix;
pub mod nyxus;

/// Trust boundary, enforced at build time: bytes from a request can never become
/// a stable identity. `Block` and every Hylix carrier lack `Deserialize`, so no
/// Wire endpoint type can contain one. Decoding a `Codec` from stored bytes is
/// for the developer's own records and is never applied to caller input.
///
/// ```
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<(u64, std::string::String)>();
/// ```
/// ```compile_fail,E0277
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<cdk_rsx_engine_hylix::Block>();
/// ```
/// ```compile_fail,E0277
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<cdk_rsx_collections::hylix::Blob>();
/// ```
/// ```compile_fail,E0277
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<cdk_rsx_collections::hylix::Map<u64, u64>>();
/// ```
/// ```compile_fail,E0277
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<cdk_rsx_collections::hylix::Queue<u64>>();
/// ```
/// ```compile_fail,E0277
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<cdk_rsx_collections::hylix::Vec<u64>>();
/// ```
/// ```compile_fail,E0277
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<cdk_rsx_collections::hylix::Shared<cdk_rsx_collections::hylix::Blob>>();
/// ```
/// ```compile_fail,E0277
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<cdk_rsx_collections::hylix::String>();
/// ```
/// ```compile_fail,E0277
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<cdk_rsx_collections::hylix::Set<u64>>();
/// ```
/// ```compile_fail,E0277
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<cdk_rsx_collections::hylix::Cell<u64>>();
/// ```
/// ```compile_fail,E0277
/// fn wire<T: serde::de::DeserializeOwned>() {}
/// wire::<cdk_rsx_collections::hylix::SharedCell<u64>>();
/// ```
#[doc(hidden)]
pub mod identity_boundary {}
