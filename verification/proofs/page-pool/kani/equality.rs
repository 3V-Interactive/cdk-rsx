// Actual compiler-derived equality, without stubbing either eq or ne.
use super::{Owner, Run};

const _: [(); 64] = [(); usize::BITS as usize];

fn any_owner() -> Owner {
    match kani::any::<u8>() % 3 {
        0 => Owner::Runtime,
        1 => Owner::Store,
        _ => Owner::Control,
    }
}

fn same_variant(left: Owner, right: Owner) -> bool {
    matches!((left, right),
        (Owner::Runtime, Owner::Runtime)
        | (Owner::Store, Owner::Store)
        | (Owner::Control, Owner::Control))
}

#[kani::proof]
fn owner_eq_ne_contract() {
    let left = any_owner();
    let other = any_owner();
    let alias: bool = kani::any();
    let right = if alias { &left } else { &other };
    let expected = same_variant(left, *right);
    assert!(<Owner as core::cmp::PartialEq>::eq(&left, right) == expected);
    assert!(<Owner as core::cmp::PartialEq>::ne(&left, right) == !expected);
    kani::cover!(alias, "owner aliased references");
    kani::cover!(!alias, "owner distinct references");
    kani::cover!(matches!((left, *right), (Owner::Runtime, Owner::Runtime)), "Runtime / Runtime");
    kani::cover!(matches!((left, *right), (Owner::Runtime, Owner::Store)), "Runtime / Store");
    kani::cover!(matches!((left, *right), (Owner::Runtime, Owner::Control)), "Runtime / Control");
    kani::cover!(matches!((left, *right), (Owner::Store, Owner::Runtime)), "Store / Runtime");
    kani::cover!(matches!((left, *right), (Owner::Store, Owner::Store)), "Store / Store");
    kani::cover!(matches!((left, *right), (Owner::Store, Owner::Control)), "Store / Control");
    kani::cover!(matches!((left, *right), (Owner::Control, Owner::Runtime)), "Control / Runtime");
    kani::cover!(matches!((left, *right), (Owner::Control, Owner::Store)), "Control / Store");
    kani::cover!(matches!((left, *right), (Owner::Control, Owner::Control)), "Control / Control");
}

#[kani::proof]
fn run_eq_ne_contract() {
    // Equality admits every valid Rust record, without page-geometry assumptions.
    let left = Run { start: kani::any(), count: kani::any() };
    let other = Run { start: kani::any(), count: kani::any() };
    let alias: bool = kani::any();
    let right = if alias { &left } else { &other };
    let expected = left.start == right.start && left.count == right.count;
    assert!(<Run as core::cmp::PartialEq>::eq(&left, right) == expected);
    assert!(<Run as core::cmp::PartialEq>::ne(&left, right) == !expected);
    kani::cover!(alias, "run aliased references");
    kani::cover!(!alias, "run distinct references");
    kani::cover!(expected, "same run identity");
    kani::cover!(left.start != right.start && left.count == right.count, "different start");
    kani::cover!(left.start == right.start && left.count != right.count, "different count");
    kani::cover!(left.start == usize::MAX && left.count == usize::MAX,
        "full native word domain");
}
