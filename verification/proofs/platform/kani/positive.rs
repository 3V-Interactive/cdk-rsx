use super::*;
use page_pool::Backing;

const _: [(); 64] = [(); usize::BITS as usize];

#[kani::proof]
fn actual_run_byte_geometry() {
    let start: usize = kani::any();
    let count: usize = kani::any();
    kani::assume(start <= page_pool::MAX_PAGES);
    kani::assume(count <= page_pool::MAX_PAGES - start);
    let run = page_pool::Run { start, count };
    // Wider literal arithmetic is independent of the production usize
    // multiplication. This proves numeric extents, not pointer validity.
    assert!(run.address() as u128 == start as u128 * 65_536);
    assert!(run.bytes() as u128 == count as u128 * 65_536);
    assert!(run.address() as u128 + run.bytes() as u128 <= 6_442_450_944);
    kani::cover!(start == 0 && count == page_pool::MAX_PAGES, "full-capacity numeric extent");
    kani::cover!(start == page_pool::MAX_PAGES && count == 0, "empty extent at final endpoint");
}

fn ensure_contract<const SMALL: bool>() {
    let limit = if SMALL { profile::MemoryProfile::Wasm32 } else { profile::MemoryProfile::Wasm64 }
        .address_limit();
    let old: usize = kani::any();
    kani::assume(old >= profile::CONTROL_BASE / profile::WASM_PAGE);
    kani::assume(old <= (limit / profile::WASM_PAGE as u64) as usize);
    let fail: bool = kani::any();
    let bytes: u64 = kani::any();
    primitive::reset(old, fail);
    let result = if SMALL { small::call_ensure(bytes) } else { large::call_ensure(bytes) };
    // Independent wider arithmetic includes the entire u64 request domain.
    let requested = (bytes as u128 + 65_535) / 65_536;
    let expected = bytes <= limit && (requested <= old as u128 || !fail);
    assert!(result.is_ok() == expected);
    if !expected { assert!(result == Err(error::MemoryError::Capacity)); }
    let (after, calls, delta) = primitive::observation();
    assert!(after == if expected { old.max(requested as usize) } else { old });
    let needs_grow = bytes <= limit && requested > old as u128;
    assert!(calls == usize::from(needs_grow));
    assert!(delta == if needs_grow { requested as usize - old } else { 0 });
    if SMALL && bytes <= limit {
        assert!(bytes <= u32::MAX as u64);
        assert!(requested * 65_536 <= u32::MAX as u128);
    }
    kani::cover!(bytes == 0 && result.is_ok(), "zero request already satisfied");
    kani::cover!(bytes > limit && !result.is_ok(), "capacity rejects without growth");
    kani::cover!(needs_grow && fail && !result.is_ok(), "primitive failure leaves old page count");
    kani::cover!(needs_grow && !fail && result.is_ok(), "growth succeeds exactly");
    kani::cover!(bytes == limit && result.is_ok(), "exclusive address limit accepted");
}

fn backing_contract<const SMALL: bool>() {
    let p = if SMALL { profile::MemoryProfile::Wasm32 } else { profile::MemoryProfile::Wasm64 };
    let old: usize = kani::any();
    kani::assume(old >= profile::CONTROL_BASE / profile::WASM_PAGE);
    kani::assume(old <= (p.address_limit() / profile::WASM_PAGE as u64) as usize);
    let request: usize = kani::any();
    let fail: bool = kani::any();
    primitive::reset(old, fail);
    let before = if SMALL { small::backing().pages() } else { large::backing().pages() };
    assert!(before == old - profile::CONTROL_BASE / profile::WASM_PAGE);
    let bytes = if SMALL { small::call_bytes() } else { large::call_bytes() };
    assert!(bytes as u128 == old as u128 * 65_536);
    let result = if SMALL { small::backing().grow_to(request) } else { large::backing().grow_to(request) };
    let after = if SMALL { small::backing().pages() } else { large::backing().pages() };
    let expected = request <= p.pool_max_pages() && (request <= before || !fail);
    assert!(result == expected);
    assert!(after == if result { before.max(request) } else { before });
    let (_, calls, delta) = primitive::observation();
    let grows = request <= p.pool_max_pages() && request > before;
    assert!(calls == usize::from(grows));
    assert!(delta == if grows { request - before } else { 0 });
    if SMALL && request <= p.pool_max_pages() {
        assert!(request as u128 * 65_536 + profile::CONTROL_BASE as u128 <= u32::MAX as u128);
    }
    kani::cover!(request == usize::MAX && !result, "checked multiplication rejects overflow");
    kani::cover!(request == p.pool_max_pages() + 1 && !result, "provider profile bound rejects excess");
    kani::cover!(request <= before && result, "already sufficient backing succeeds");
    kani::cover!(grows && fail && !result, "failed growth is count atomic");
    kani::cover!(grows && !fail && result, "successful backing growth is exact");
}

#[kani::proof]
fn wasm32_profile_ensure() { ensure_contract::<true>(); }
#[kani::proof]
fn wasm64_profile_ensure() { ensure_contract::<false>(); }
#[kani::proof]
fn wasm32_profile_backing() { backing_contract::<true>(); }
#[kani::proof]
fn wasm64_profile_backing() { backing_contract::<false>(); }

#[kani::proof]
fn actual_profiles_and_saved_constants_agree() {
    let small: bool = kani::any();
    let p = if small { profile::MemoryProfile::Wasm32 } else { profile::MemoryProfile::Wasm64 };
    assert!(p.pointer_width() == if small { 32 } else { 64 });
    assert!(p.address_limit() == if small { 4_294_901_760 } else { 6_442_450_944 });
    assert!(p.platform_format() == if small { 33 } else { 4 });
    assert!(p.pool_max_pages() == if small { 65_279 } else { 98_048 });
    assert!(p.pool_max_pages() <= page_pool::MAX_PAGES);
    assert!(p.pool_max_pages() as u128 * 65_536 + profile::CONTROL_BASE as u128 == p.address_limit() as u128);
    assert!(p.anchor_words() == [
        (0, u64::from_le_bytes(*b"ICRMPAG1")), (8, 64), (32, 16_777_216),
        (40, p.address_limit()), (48, 65_536), (56, p.platform_format()),
    ]);
    assert!(p.provider_words() == [(32, p.pool_max_pages() as u64), (40, 50_560), (48, 1), (56, 256)]);
    assert!(profile::BOOTSTRAP_PAGE == 224);
    assert!(profile::INITIAL_MEMORY == 481 * 65_536);
    assert!(profile::PROVIDER_METADATA_END == page_pool::METADATA_END);
    kani::cover!(small, "Wasm32 profile reached");
    kani::cover!(!small, "Wasm64 profile reached");
}

#[kani::proof]
fn actual_vec_bounds_is_read_only() {
    let pages: usize = kani::any();
    let pointer = kani::any::<usize>() as *mut u8;
    let mut backing = VecBounds { pointer, pages };
    let request: usize = kani::any();
    assert!(backing.pages() == pages);
    assert!(backing.control_ptr() == pointer);
    assert!(!backing.grow_to(request));
    assert!(backing.pages() == pages);
    assert!(backing.control_ptr() == pointer);
    kani::cover!(pages == 0 && request > 0, "empty query backing cannot grow");
    kani::cover!(pages > 0 && request == 0, "nonempty query backing still cannot grow");
}

#[kani::proof]
#[kani::unwind(2)]
fn actual_empty_vec_backing_nonallocating_paths() {
    let mut image = Vec::new();
    let mut backing = VecBacking(&mut image);
    let before = backing.control_ptr();
    let request: usize = kani::any();
    kani::assume(request == 0 || request > usize::MAX / page_pool::PAGE_BYTES);
    let result = backing.grow_to(request);
    assert!(result == (request == 0));
    assert!(backing.pages() == 0);
    assert!(backing.control_ptr() == before);
    kani::cover!(request == 0 && result, "empty image already satisfies zero growth");
    kani::cover!(request > usize::MAX / page_pool::PAGE_BYTES && !result, "overflow does not allocate or relocate");
}
