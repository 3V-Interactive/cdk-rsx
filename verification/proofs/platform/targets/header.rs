//! Executed target witness over the complete production generic Pool algorithm.
//! The backing is the original native VecBacking, compiled for each target;
//! this is not the built-in WasmBacking or an IC startup/KEEP proof.
use super::*;

pub fn report() -> [u8; 6] {
    let pages = profile::BOOTSTRAP_PAGE + profile::BOOTSTRAP_PAGES;
    assert!(pages == 225);
    let mut bytes = vec![0u8; pages * page_pool::PAGE_BYTES];
    {
        let pool = unsafe { page_pool::Pool::initialize(VecBacking(&mut bytes), POOL_CONFIG) }.unwrap();
        assert!(pool.validate().is_ok());
    }
    let canonical = {
        let pool = unsafe { page_pool::Pool::attach(VecBacking(&mut bytes), POOL_CONFIG) };
        (pool.committed_pages() == pages, pool.validate().is_ok())
    };
    let raw = pages as u64 | (1u64 << 32);
    bytes[page_pool::HEADER_OFFSET..page_pool::HEADER_OFFSET + 8].copy_from_slice(&raw.to_ne_bytes());
    let high_word = {
        let pool = unsafe { page_pool::Pool::attach(VecBacking(&mut bytes), POOL_CONFIG) };
        (pool.committed_pages() as u64 == raw, pool.validate().is_ok())
    };
    bytes[page_pool::HEADER_OFFSET + 8..page_pool::HEADER_OFFSET + 16]
        .copy_from_slice(&(!(pages as u64 - 1)).to_ne_bytes());
    let bad_complement = {
        let pool = unsafe { page_pool::Pool::attach(VecBacking(&mut bytes), POOL_CONFIG) };
        pool.validate() == Err(page_pool::PoolError::Corrupt)
    };
    [usize::BITS as u8, canonical.0 as u8, canonical.1 as u8,
        high_word.0 as u8, high_word.1 as u8, bad_complement as u8]
}
