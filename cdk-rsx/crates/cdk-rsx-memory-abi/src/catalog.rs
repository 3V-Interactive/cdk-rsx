//! Closed source/target catalogs checked before native-pointer interpretation.
use crate::Physical;
#[cfg(target_family = "wasm")]
use cdk_rsx_platform::profile::{BOOTSTRAP_BASE, ROOT_CATALOG_OFFSET};
use sha2::{Digest, Sha256};

include!(concat!(env!("OUT_DIR"), "/compiler_class.rs"));

/// Source qualification and physical compatibility are independent inputs.
///
/// List the actual allocator roots (including arithmetic-only headers), physical
/// directory and every module cell that this root version may admit. Semantic
/// entries freeze each memory version/interpretation contract. Policy entries
/// const-hash allocator/provider arithmetic and configuration sources. Ordering
/// is part of this compiled catalog; no runtime registration/discovery occurs.
///
/// This routine allocates nothing. Invoke only after new static replay, before
/// opening the retained allocator/directory or casting module state pointers.
pub fn catalog_digest(
    physical: &[&Physical],
    semantic: &[[u8; 32]],
    policy: &[[u8; 32]],
) -> [u8; 32] {
    let mut hash = Sha256::new();
    hash.update(b"cdk-rsx-closed-catalog\0");
    hash.update(COMPILER_SOURCE_CLASS);
    hash.update((physical.len() as u64).to_le_bytes());
    for layout in physical {
        hash.update(layout.digest());
        hash.update(layout.interpretation_digest());
    }
    hash.update((semantic.len() as u64).to_le_bytes());
    for contract in semantic {
        hash.update(contract);
    }
    hash.update((policy.len() as u64).to_le_bytes());
    for source in policy {
        hash.update(source);
    }
    hash.finalize().into()
}

/// Read only the fixed raw anchor, not an allocator/module pointer.
///
/// # Safety
/// The canonical bootstrap guard has validated the matching target profile and
/// retained memory bounds before static replay and this call.
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
pub unsafe fn read_saved_digest() -> [u8; 32] {
    let mut digest = [0u8; 32];
    unsafe {
        core::ptr::copy_nonoverlapping(
            (BOOTSTRAP_BASE + ROOT_CATALOG_OFFSET) as *const u8,
            digest.as_mut_ptr(),
            32,
        );
    }
    digest
}

/// Publish the activated root's catalog only after successful conversion.
///
/// # Safety
/// Own the root lifecycle. The fixed bootstrap profile is validated, and all
/// native state now satisfies this catalog. IC rollback covers a later failure.
#[cfg(any(target_arch = "wasm32", target_arch = "wasm64"))]
pub unsafe fn write_saved_digest(digest: [u8; 32]) {
    unsafe {
        core::ptr::copy_nonoverlapping(
            digest.as_ptr(),
            (BOOTSTRAP_BASE + ROOT_CATALOG_OFFSET) as *mut u8,
            32,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{physical, semantic_source};
    const LAYOUT: Physical = physical::<std::vec::Vec<u64>>();
    #[test]
    fn each_catalog_dimension_is_framed_and_checked() {
        let schema = semantic_source("owner::memory::v1", &["Key(u64)"]);
        let changed = semantic_source("owner::memory::v1", &["Key(u64); reversed Ord"]);
        let a = catalog_digest(&[&LAYOUT], &[schema], &[[1; 32]]);
        assert_ne!(a, catalog_digest(&[&LAYOUT], &[changed], &[[1; 32]]));
        assert_ne!(a, catalog_digest(&[&LAYOUT], &[schema], &[[2; 32]]));
        assert_ne!(
            a,
            catalog_digest(&[&LAYOUT, &LAYOUT], &[schema], &[[1; 32]])
        );
        assert_ne!(COMPILER_SOURCE_CLASS, [0; 32]);
    }
}
