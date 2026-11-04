include!("capacity.rs");

// Deliberately broken producer: it lies about the actual cache after exhaustion.
// The same specification used by the real producer must reject this body.
#[kani::requires(old <= MAX_PAGES)]
#[kani::ensures(|result: &Observation| transition_matches(*result, old, request, response))]
fn wrong_growth(old: u64, request: u64, response: Option<u64>) -> Observation {
    let mut observed = observe_growth(old, request, response);
    if observed.0 == 2 { observed.1 = request; }
    observed
}

#[kani::proof_for_contract(wrong_growth)]
fn negative_bad_producer() {
    let result = wrong_growth(0, PAGE, None);
    assert!(result.0 == 2);
}
