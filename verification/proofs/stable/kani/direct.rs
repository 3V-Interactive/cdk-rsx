include!("model.rs");

#[kani::proof]
fn actual_constructor_full_domain() {
    let pages = kani::any();
    let observed = StableCapacity::new(pages).map(|capacity| capacity.byte_len());
    assert!(constructor_matches(pages, observed));
    kani::cover!(pages == MAX_PAGES && observed.is_some(), "direct maximum cache");
    kani::cover!(pages == u64::MAX && observed.is_none(), "direct full u64 overflow");
}

#[kani::proof]
fn actual_growth_full_domain() {
    let old = kani::any();
    kani::assume(old <= MAX_PAGES);
    let request = kani::any();
    let response = kani::any();
    let o = observe_growth(old, request, response);
    assert!(transition_matches(o, old, request, response));
    assert!(o.1 % PAGE == 0 && o.1 >= old * PAGE);
    if o.0 == 0 { assert!(o.1 >= request); } else { assert!(o.1 == old * PAGE); }
    kani::cover!(o.0 == 0 && o.2 == 0, "direct no redundant growth");
    kani::cover!(o.0 == 0 && o.2 == 1 && o.3 == MAX_PAGES, "direct maximum page delta");
    kani::cover!(o.0 == 1 && request == u64::MAX, "direct overflow before callback");
    kani::cover!(o.0 == 2, "direct exhaustion");
    kani::cover!(o.0 == 3 && response == Some(u64::MAX), "direct full u64 lease mismatch");
}
