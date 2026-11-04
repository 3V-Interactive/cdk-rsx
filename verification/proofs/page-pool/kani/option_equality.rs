// Actual core Option<Run> equality, including the instantiated Run comparison.
use super::Run;

const _: [(); 64] = [(); usize::BITS as usize];

fn any_option() -> Option<Run> {
    if kani::any() {
        Some(Run { start: kani::any(), count: kani::any() })
    } else {
        None
    }
}

#[kani::proof]
fn option_run_eq_ne_contract() {
    let left = any_option();
    let other = any_option();
    let alias: bool = kani::any();
    let right = if alias { &left } else { &other };
    let expected = match (left, *right) {
        (None, None) => true,
        (Some(a), Some(b)) => a.start == b.start && a.count == b.count,
        _ => false,
    };
    assert!(<Option<Run> as core::cmp::PartialEq>::eq(&left, right) == expected);
    assert!(<Option<Run> as core::cmp::PartialEq>::ne(&left, right) == !expected);
    kani::cover!(alias, "option aliased references");
    kani::cover!(!alias, "option distinct references");
    kani::cover!(matches!((left, *right), (None, None)), "None / None");
    kani::cover!(matches!((left, *right), (None, Some(_))), "None / Some");
    kani::cover!(matches!((left, *right), (Some(_), None)), "Some / None");
    kani::cover!(matches!((left, *right), (Some(a), Some(b)) if a.start == b.start && a.count == b.count),
        "Some / equal Some");
    kani::cover!(matches!((left, *right), (Some(a), Some(b)) if a.start == b.start && a.count != b.count),
        "Some / different count");
    kani::cover!(matches!((left, *right), (Some(a), Some(b)) if a.start != b.start && a.count == b.count),
        "Some / different start");
    kani::cover!(matches!(left, Some(a) if a.start == usize::MAX && a.count == usize::MAX),
        "full native word domain");
}
