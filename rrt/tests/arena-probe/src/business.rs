//! Deliberately outside all frozen memory/allocator contracts.
pub fn revision() -> u32 {
    if cfg!(feature = "business-two") { 2 } else { 1 }
}
