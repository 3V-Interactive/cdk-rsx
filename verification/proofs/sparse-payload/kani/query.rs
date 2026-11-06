//! Query-only compact metadata prefix. This is not a five-page payload owner.
//! Complete original VecBounds/Pool methods execute against actual initialized
//! native metadata words; no payload reference is made from this descriptor.
use super::*;
#[kani::proof]
#[kani::unwind(4)]
fn actual_query_prefix_policy() {
    let mut words = [0u64; 81];
    words[72] = 5;
    words[80] = 155;
    let view = VecBounds { pointer: words.as_mut_ptr().cast::<u8>(), pages: 5 };
    let start: usize = kani::any();
    let end: usize = kani::any();
    let page = page_pool::PAGE_BYTES;
    let expected = start <= end && end <= 5 * page
        && (end <= page_pool::ROOT_BYTES || (start >= page
            && ((start == end && start % page == 0)
                || (start / page == 1 && end <= 2 * page)
                || (start / page == 3 && end <= 4 * page))));
    let actual = view.contains(start..end);
    assert!(actual == expected, "actual query preserves Store/Runtime/free/control/empty policy");
    let index: usize = kani::any(); kani::assume(index < words.len());
    assert!(words[index] == if index == 72 { 5 } else if index == 80 { 155 } else { 0 }, "query leaves actual metadata bytes unchanged");
    kani::cover!(start == page + 7 && end == page + 8 && actual, "non-root Store query is reachable");
    kani::cover!(start == 2*page && end == 2*page && actual, "empty Runtime page boundary query is reachable");
    kani::cover!(start == 2*page+1 && end == start && !actual, "empty Runtime interior refusal is reachable");
    kani::cover!(start == 4*page+1 && end == start && !actual, "empty free interior refusal is reachable");
    kani::cover!(start == 5*page && end == start && actual, "one-past empty query is reachable");
    kani::cover!(start == usize::MAX && end == 0 && !actual, "reversed full-width query refusal is reachable");
}

#[kani::proof]
fn negative_query_admits_runtime() {
    let mut words = [0u64;81]; words[72]=5; words[80]=155;
    let view = VecBounds { pointer: words.as_mut_ptr().cast::<u8>(), pages:5 };
    assert!(view.contains(2*page_pool::PAGE_BYTES..2*page_pool::PAGE_BYTES+1), "NEGATIVE_SPARSE_PAYLOAD_RUNTIME_QUERY_ADMITTED");
}
