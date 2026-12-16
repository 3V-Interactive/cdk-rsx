use super::*;
use page_pool::Backing;

#[kani::proof]
fn negative_success_need_not_grow() {
    primitive::reset(profile::INITIAL_MEMORY / profile::WASM_PAGE, false);
    let mut backing = large::backing();
    // Reach both imported primitives. The second successful request must
    // observe the new capacity without asking the VM to grow again.
    let initial = backing.pages();
    assert!(backing.grow_to(initial + 1));
    let before = backing.pages();
    assert!(before == initial + 1);
    let success = backing.grow_to(before);
    assert!(success);
    let (_, calls, delta) = primitive::observation();
    assert!(calls == 1 && delta == 1);
    assert!(backing.pages() > before, "NEGATIVE_CONTROL_GROWTH_STRICTLY_INCREASES");
}
