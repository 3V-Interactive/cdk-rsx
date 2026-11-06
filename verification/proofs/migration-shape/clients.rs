use creusot_std::prelude::*;

#[requires(4usize <= fanout && fanout <= 32usize && fanout@ % 2 == 0)]
#[requires(min_child <= max_child && max_child <= 18446744073709551615u128)]
#[requires(2 * (min_child@ + 1) <= max_child@ + 1)]
#[requires(count@ + 1 <= fanout@ * (max_child@ + 1))]
#[requires(if root { max_child@ < count@ } else { fanout@ / 2 * (min_child@ + 1) <= count@ + 1 })]
#[ensures(result@ == count@)]
pub fn sum_with_separators(fanout:usize, count:u64, root:bool, min_child:u128, max_child:u128) -> u128 {
    let children = checked(fanout, count, root, min_child, max_child);
    let count_children = children.len();
    let payload = count - (count_children as u64 - 1);
    let base = payload / count_children as u64;
    let extra = payload % count_children as u64;
    let mut index = 0usize;
    let mut sum = 0u128;
    #[invariant(index <= count_children)]
    #[invariant(sum@ == base@ * index@ + (if index@ < extra@ { index@ } else { extra@ }))]
    #[variant(count_children@ - index@)]
    while index < count_children {
        sum += u128::from(children[index]);
        index += 1;
    }
    sum + count_children as u128 - 1
}

/// Construct real outputs on both sides of the root/nonroot distinction,
/// including a maximum-width count. No caller premise is assumed here.
#[ensures(result == (4u128, 18446744073709551615u128, 255u128))]
pub fn reachable_cases() -> (u128,u128,u128) {
    let uneven = sum_with_separators(4, 4, true, 1, 3);
    let full_width = sum_with_separators(4, u64::MAX, true, 2147483647, 4611686018427387903);
    let nonroot = sum_with_separators(32, 255, false, 15, 31);
    (uneven, full_width, nonroot)
}
