//! Persisted physical contract shared by the page provider and Wasm startup.
//! Runtime and Store claim pages on demand under one platform address limit.

/// Physical profile interpretation used by Store.
#[cfg(feature = "source-policy")]
#[doc(hidden)]
pub const __PROFILE_POLICY: [u8; 32] = cdk_rsx_source_policy::source_policy!("profile.rs");

/// Lend the package's physical profile recipe to the ABI build host.
#[doc(hidden)]
#[cfg(not(target_family = "wasm"))]
pub const __ABI_RECIPE: [(&str, &[u8]); 2] = [
    ("Cargo.toml", include_bytes!("../Cargo.toml")),
    ("src/profile.rs", include_bytes!("profile.rs")),
];

/// Preserve the full 1 MiB stack and add a 32 KiB top slice. Small ordinary
/// frames can share a tracked 64 KiB region with the first linked statics.
/// This controls placement, not an upper bound on an application's live frames.
pub const STACK_SIZE: usize = 1024 * 1024 + 32 * 1024;
/// Only SDK-owned transient startup/control headers occupy this gap. Ordinary
/// linker statics and all allocator payloads start outside it.
pub const HOT_CONTROL_BASE: usize = STACK_SIZE;
pub const HOT_CONTROL_BYTES: usize = 4096;
pub const HOT_CONTROL_ALIGNMENT: usize = 16;
/// Build-defined disjoint SDK header budgets, never allocator payload regions.
pub const HOT_EXECUTOR_BASE: usize = HOT_CONTROL_BASE;
pub const HOT_EXECUTOR_BYTES: usize = 1024;
pub const HOT_RUNTIME_BASE: usize = HOT_EXECUTOR_BASE + HOT_EXECUTOR_BYTES;
pub const HOT_RUNTIME_BYTES: usize = 1344;
pub const HOT_HYLIX_BYTES: usize = 128;
pub const HOT_HYLIX_BASE: usize = HOT_CONTROL_BASE + HOT_CONTROL_BYTES - HOT_HYLIX_BYTES;
pub const HOT_ROOT_BASE: usize = HOT_RUNTIME_BASE + HOT_RUNTIME_BYTES;
pub const HOT_ROOT_BYTES: usize = HOT_HYLIX_BASE - HOT_ROOT_BASE;
pub const STATIC_DATA_BASE: usize = HOT_CONTROL_BASE + HOT_CONTROL_BYTES;
/// Fixed headroom for linked statics; unused bytes are not reset at startup.
/// Growing within this reservation never moves retained allocations.
pub const STATIC_LIMIT: usize = 16 * 1024 * 1024;
pub const WASM_PAGE: usize = 65536;
/// Store root prefix and compact page authority share this page.
pub const CONTROL_BASE: usize = STATIC_LIMIT;
pub const STORE_ROOT_BYTES: usize = 512;
pub const BOOTSTRAP_BASE: usize = CONTROL_BASE + 14 * 1024 * 1024;
/// Old-code teardown publishes this protected word before KEEP replacement.
pub const ROOT_CLEAN_MARKER_OFFSET: usize = 80;
pub const ROOT_CLEAN_MARKER_MAGIC: u64 = 0x334e_4145_4c43_5453;
/// The admitted actor-root catalog occupies 32 bytes in the bootstrap page.
pub const ROOT_CATALOG_OFFSET: usize = 128;
pub const ANCHOR_SIZE: usize = 64;
pub const PROVIDER_HEADER: usize = CONTROL_BASE + 576;
pub const PROVIDER_METADATA_END: usize = 50560;
/// Physical initial floor through the protected anchor. Intervening pages are
/// shared free capacity, with no runtime or Store payload quota.
pub const INITIAL_MEMORY: usize = BOOTSTRAP_BASE + WASM_PAGE;
/// Native representation and address geometry of one canister artifact.
/// Host tools select this from the module, independently of their own target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryProfile {
    Wasm32,
    Wasm64,
}
impl MemoryProfile {
    pub const fn pointer_width(self) -> u32 {
        match self {
            Self::Wasm32 => 32,
            Self::Wasm64 => 64,
        }
    }
    pub const fn address_limit(self) -> u64 {
        match self {
            // Keep every exclusive address representable in usize, too.
            Self::Wasm32 => (1u64 << 32) - WASM_PAGE as u64,
            Self::Wasm64 => 6u64 << 30,
        }
    }
    pub const fn platform_format(self) -> u64 {
        match self {
            Self::Wasm32 => 33,
            Self::Wasm64 => 4,
        }
    }
    pub const fn pool_max_pages(self) -> usize {
        ((self.address_limit() - CONTROL_BASE as u64) / WASM_PAGE as u64) as usize
    }
    /// Fixed words checked before startup resets statics or invokes Rust code.
    /// Words16/24 contain the Store address high-water and its complement.
    pub const fn anchor_words(self) -> [(usize, u64); 6] {
        [
            (0, u64::from_le_bytes(*b"ICRMPAG1")),
            (8, ANCHOR_SIZE as u64),
            (32, CONTROL_BASE as u64),
            (40, self.address_limit()),
            (48, WASM_PAGE as u64),
            (56, self.platform_format()),
        ]
    }
    /// Fixed provider header facts checked by raw startup and Rust reopen.
    pub const fn provider_words(self) -> [(usize, u64); 4] {
        [
            (32, self.pool_max_pages() as u64),
            (40, PROVIDER_METADATA_END as u64),
            (48, POOL_RESERVED_PAGES as u64),
            (56, (CONTROL_BASE / WASM_PAGE) as u64),
        ]
    }
}
/// Runtime geometry follows the compiled Wasm target. Native tests retain their
/// existing geometry; artifact tools must use the module's MemoryProfile.
#[cfg(target_arch = "wasm32")]
pub const COMPILED_PROFILE: MemoryProfile = MemoryProfile::Wasm32;
#[cfg(not(target_arch = "wasm32"))]
pub const COMPILED_PROFILE: MemoryProfile = MemoryProfile::Wasm64;
/// Shared exclusive address limit; this does not instruct memory.grow to claim it.
pub const ARENA_LIMIT: u64 = COMPILED_PROFILE.address_limit();
pub const PLATFORM_FORMAT: u64 = COMPILED_PROFILE.platform_format();
pub const SCRATCH_BASE: usize = BOOTSTRAP_BASE + WASM_PAGE;
pub const PROFILE_BOOTSTRAP_PAGES: usize = 2 + cdk_rsx_page_profile::SCRATCH_LEN / WASM_PAGE;
#[cfg(feature = "page-profile")]
pub const BOOTSTRAP_PAGES: usize = PROFILE_BOOTSTRAP_PAGES;
#[cfg(not(feature = "page-profile"))]
pub const BOOTSTRAP_PAGES: usize = 1;
pub const POOL_RESERVED_PAGES: usize = 1;
pub const BOOTSTRAP_PAGE: usize = (BOOTSTRAP_BASE - CONTROL_BASE) / WASM_PAGE;
pub const POOL_MAX_PAGES: usize = COMPILED_PROFILE.pool_max_pages();

/// Fixed words checked before startup resets statics or invokes Rust code.
/// Words16/24 contain the Store address high-water and its complement.
pub const ANCHOR_WORDS: [(usize, u64); 6] = COMPILED_PROFILE.anchor_words();
/// Fixed saved provider header facts checked by both raw startup and Rust reopen.
pub const PROVIDER_WORDS: [(usize, u64); 4] = COMPILED_PROFILE.provider_words();

const _: () = {
    assert!(STACK_SIZE >= 1024 * 1024);
    assert!(STACK_SIZE.is_multiple_of(16));
    assert!(STACK_SIZE <= STATIC_LIMIT);
    assert!(HOT_CONTROL_BASE == STACK_SIZE);
    assert!(HOT_CONTROL_BASE.is_multiple_of(HOT_CONTROL_ALIGNMENT));
    assert!(HOT_EXECUTOR_BASE == HOT_CONTROL_BASE);
    assert!(HOT_EXECUTOR_BASE + HOT_EXECUTOR_BYTES == HOT_RUNTIME_BASE);
    assert!(HOT_RUNTIME_BASE + HOT_RUNTIME_BYTES == HOT_ROOT_BASE);
    assert!(HOT_ROOT_BASE + HOT_ROOT_BYTES == HOT_HYLIX_BASE);
    assert!(HOT_HYLIX_BASE + HOT_HYLIX_BYTES == STATIC_DATA_BASE);
    assert!(HOT_ROOT_BASE.is_multiple_of(HOT_CONTROL_ALIGNMENT));
    assert!(HOT_RUNTIME_BASE.is_multiple_of(HOT_CONTROL_ALIGNMENT));
    assert!(HOT_HYLIX_BASE.is_multiple_of(HOT_CONTROL_ALIGNMENT));
    assert!(HOT_ROOT_BYTES.is_multiple_of(HOT_CONTROL_ALIGNMENT));
    assert!(STATIC_DATA_BASE <= STATIC_LIMIT);
    assert!(HOT_CONTROL_BASE / WASM_PAGE == (STATIC_DATA_BASE - 1) / WASM_PAGE);
    assert!(STATIC_LIMIT.is_multiple_of(WASM_PAGE));
    assert!(BOOTSTRAP_BASE - CONTROL_BASE == 14 * 1024 * 1024);
    assert!(BOOTSTRAP_BASE.is_multiple_of(WASM_PAGE));
    assert!(BOOTSTRAP_PAGE == 224);
    assert!(INITIAL_MEMORY == CONTROL_BASE + (BOOTSTRAP_PAGE + 1) * WASM_PAGE);
    assert!(PROVIDER_HEADER - CONTROL_BASE == 576);
    assert!(PROVIDER_METADATA_END <= WASM_PAGE);
    assert!(INITIAL_MEMORY as u64 <= ARENA_LIMIT);
    assert!(ARENA_LIMIT.is_multiple_of(WASM_PAGE as u64));
    assert!(cdk_rsx_page_profile::SCRATCH_LEN.is_multiple_of(WASM_PAGE));
};

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profiles_keep_distinct_admission_and_bounded_shared_tables() {
        for (profile, limit, format, pages) in [
            (MemoryProfile::Wasm32, 4_294_901_760, 33, 65_279),
            (MemoryProfile::Wasm64, 6_442_450_944, 4, 98_048),
        ] {
            assert_eq!(profile.address_limit(), limit);
            assert_eq!(profile.platform_format(), format);
            assert_eq!(profile.pool_max_pages(), pages);
            assert_eq!(profile.anchor_words()[3], (40, limit));
            assert_eq!(profile.anchor_words()[5], (56, format));
            assert_eq!(profile.provider_words()[0], (32, pages as u64));
            assert!(pages <= crate::memory::page_pool::MAX_PAGES);
        }
    }
    #[test]
    fn initial_memory_reserves_controls_without_a_payload_quota() {
        assert_eq!(INITIAL_MEMORY, 481 * WASM_PAGE);
        assert_eq!(BOOTSTRAP_BASE, 30 * 1024 * 1024);
        assert_eq!(ROOT_CLEAN_MARKER_OFFSET, 80);
        assert_eq!(ROOT_CLEAN_MARKER_MAGIC, 0x334e_4145_4c43_5453);
        assert_eq!(ROOT_CATALOG_OFFSET, 128);
        assert_eq!(ANCHOR_WORDS[0].1, u64::from_le_bytes(*b"ICRMPAG1"));
        assert_eq!(
            POOL_MAX_PAGES * WASM_PAGE + CONTROL_BASE,
            ARENA_LIMIT as usize
        );
    }
    #[test]
    fn stack_reservation_has_the_extended_bound() {
        assert_eq!(STACK_SIZE, 1024 * 1024 + 32 * 1024);
        assert_eq!(STATIC_DATA_BASE, 1085440);
        // Disjoint live byte ranges can occupy one tracked region. This is
        // geometry only: actual frame sizes and hot-static addresses are
        // properties of each linked application and must be profiled there.
        assert_eq!((STACK_SIZE - 1) / WASM_PAGE, STACK_SIZE / WASM_PAGE);
        assert_eq!((STACK_SIZE - 4096) / WASM_PAGE, STACK_SIZE / WASM_PAGE);
        assert_eq!(STATIC_LIMIT, 16 * 1024 * 1024);
        assert_eq!(CONTROL_BASE, STATIC_LIMIT);
    }
    #[test]
    fn sdk_header_partitions_cover_only_the_startup_reset_gap() {
        assert_eq!(HOT_EXECUTOR_BASE, STACK_SIZE);
        assert_eq!(HOT_ROOT_BYTES, 1600);
        assert_eq!(
            HOT_EXECUTOR_BYTES + HOT_RUNTIME_BYTES + HOT_ROOT_BYTES + HOT_HYLIX_BYTES,
            HOT_CONTROL_BYTES
        );
        assert_eq!(HOT_HYLIX_BASE + HOT_HYLIX_BYTES, STATIC_DATA_BASE);
    }
    #[cfg(feature = "page-profile")]
    #[test]
    fn profile_scratch_is_in_reserved_pages_with_two_guards() {
        assert_eq!(SCRATCH_BASE % cdk_rsx_page_profile::SCRATCH_ALIGN, 0);
        assert_eq!(SCRATCH_BASE, BOOTSTRAP_BASE + WASM_PAGE);
        assert_eq!(
            BOOTSTRAP_BASE + BOOTSTRAP_PAGES * WASM_PAGE
                - (SCRATCH_BASE + cdk_rsx_page_profile::SCRATCH_LEN),
            WASM_PAGE
        );
    }
}
