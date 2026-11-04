use super::*;

// The checked contract is an exported logical interface for this proof crate.
// The executable body calls the production helper, rather than a model of it.
#[kani::requires(class < CLASSES)]
#[kani::ensures(|result: &usize| result.is_power_of_two()
    && *result >= MIN_BLOCK && *result <= PAGE / 2)]
fn span_contract(class: usize) -> usize {
    span_bytes(class)
}

#[kani::proof_for_contract(span_contract)]
fn prove_span_contract() {
    let class: usize = kani::any();
    span_contract(class);
}

// Kani replaces the already checked callee with its contract here. This proves
// only the caller's use of that interface; the runner must verify both harnesses.
#[kani::proof]
#[kani::stub_verified(span_contract)]
fn span_contract_composes_into_placement() {
    let class: usize = kani::any();
    kani::assume(class < CLASSES);
    let span = span_contract(class);
    assert!(span.is_power_of_two());
    assert!((PAGE / 2).is_multiple_of(span));
    assert!(PAGE / 2 + span <= PAGE);
    kani::cover!(class == CLASSES - 1, "contract caller admits final class");
}
