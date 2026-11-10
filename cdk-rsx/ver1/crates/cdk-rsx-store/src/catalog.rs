//! Complete catalogs for the ordinary Store root and its module tree.
use cdk_rsx_memory_abi::{Physical, RootedCatalog, physical, physical_type};

const DIRECTORY: Physical = physical::<crate::PhysicalDirectory>();
const HEAP: Physical = physical_type(cdk_rsx_engine_nyxus::allocator_layout_types()[0]);
const SLAB: Physical = physical_type(cdk_rsx_engine_nyxus::allocator_layout_types()[1]);
const PAGE: Physical = physical_type(cdk_rsx_engine_nyxus::allocator_layout_types()[2]);

/// A complete statically compiled module tree plus the Store/allocator kernel.
/// Build with `const CATALOG: Catalog = catalog::<root::memory::current::Memory>();`.
pub struct Catalog(RootedCatalog);
impl Catalog {
    pub fn module_count(&self) -> usize {
        self.0.module_count()
    }
    /// Include interpretation policies of external containers/custom code.
    /// The Store/allocator policies and all Nyxus/Hylix module contracts are
    /// automatic. This reads only freshly compiled metadata, never saved state.
    pub fn digest(&self, policies: &[[u8; 32]]) -> [u8; 32] {
        // Framing a separately composed kernel policy avoids a temporary Vec.
        let policy = cdk_rsx_memory_abi::catalog_digest(
            &[],
            &[],
            &[cdk_rsx_engine_nyxus::ALLOCATOR_POLICY, crate::MODULE_POLICY],
        );
        self.0.digest(
            &[&DIRECTORY, &HEAP, &SLAB, &PAGE],
            &[
                policy,
                cdk_rsx_memory_abi::catalog_digest(&[], &[], policies),
            ],
        )
    }
}

/// Compile the closed module graph from a generated root declaration.
#[rustc_comptime]
pub fn catalog<M: cdk_rsx_memory_abi::CatalogSpec>() -> Catalog {
    Catalog(cdk_rsx_memory_abi::rooted::<M>())
}
