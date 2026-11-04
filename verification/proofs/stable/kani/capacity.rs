include!("model.rs");

#[kani::ensures(|result: &Option<u64>| constructor_matches(pages, *result))]
fn construct(pages: u64) -> Option<u64> {
    StableCapacity::new(pages).map(|capacity| capacity.byte_len())
}

#[kani::requires(old <= MAX_PAGES)]
#[kani::ensures(|result: &Observation| transition_matches(*result, old, request, response))]
fn growth(old: u64, request: u64, response: Option<u64>) -> Observation {
    observe_growth(old, request, response)
}

#[kani::proof_for_contract(construct)]
fn constructor_contract() {
    let pages = kani::any();
    let bytes = construct(pages);
    assert!(constructor_matches(pages, bytes));
    kani::cover!(pages == 0 && bytes == Some(0), "empty cache is admitted");
    kani::cover!(pages == MAX_PAGES && bytes.is_some(), "maximum reachable cache is admitted");
    kani::cover!(pages == MAX_PAGES + 1 && bytes.is_none(), "constructor rejects first overflow");
    kani::cover!(pages == u64::MAX && bytes.is_none(), "full u64 constructor domain");
}

#[kani::proof_for_contract(growth)]
fn growth_contract() {
    let old = kani::any();
    kani::assume(old <= MAX_PAGES);
    let request = kani::any();
    let response = kani::any();
    let o = growth(old, request, response);
    assert!(transition_matches(o, old, request, response));
    kani::cover!(o.0 == 0 && o.2 == 0 && old == MAX_PAGES, "sufficient cache never grows");
    kani::cover!(o.0 == 0 && o.2 == 1 && o.3 == MAX_PAGES, "maximum delta growth");
    kani::cover!(o.0 == 1 && request == u64::MAX, "overflow rejects before callback");
    kani::cover!(o.0 == 2, "grow exhaustion preserves cache");
    kani::cover!(o.0 == 3 && response == Some(u64::MAX), "full u64 mismatch is admitted");
}

#[kani::proof]
#[kani::stub_verified(construct)]
#[kani::stub_verified(growth)]
fn cache_client_uses_checked_contracts() {
    let pages: u64 = kani::any();
    let Some(before) = construct(pages) else { return; };
    assert!(pages <= MAX_PAGES);
    assert!(before == pages * PAGE);
    let request = kani::any();
    let o = growth(before / PAGE, request, kani::any());
    assert!(o.1 % PAGE == 0);
    assert!(o.1 >= before);
    assert!(o.1 / PAGE <= MAX_PAGES);
    if o.0 == 0 { assert!(o.1 >= request); } else { assert!(o.1 == before); }
    if o.2 == 1 { assert!(o.3 > 0 && o.3 <= MAX_PAGES && o.3 <= i64::MAX as u64); }
    // A second operation establishes closure without a bounded-history premise.
    let again = growth(o.1 / PAGE, o.1, None);
    assert!(again == (0, o.1, 0, 0));
    kani::cover!(o.0 == 0 && o.2 == 1, "verified caller can grow");
    kani::cover!(o.0 == 3, "verified caller can reject stale lease");
}
