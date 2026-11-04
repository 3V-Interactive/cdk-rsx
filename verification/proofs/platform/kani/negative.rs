use super::*;
use page_pool::Backing;

#[kani::proof]
fn negative_success_need_not_grow() {
    primitive::reset(profile::INITIAL_MEMORY / profile::WASM_PAGE, false);
    let mut backing = large::backing();
    let before = backing.pages();
    let success = backing.grow_to(before);
    assert!(success);
    assert!(backing.pages() > before, "NEGATIVE_CONTROL_GROWTH_STRICTLY_INCREASES");
}
