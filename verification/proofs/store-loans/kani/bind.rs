use super::*;

#[kani::proof]
#[kani::unwind(36)]
fn actual_bind_checks_preserve_order_without_granting_physical_permission() {
    let pointer: usize = kani::any();
    let bad_semantic: bool = kani::any();
    let bad_physical: bool = kani::any();
    let converting: bool = kani::any();
    let contained: bool = kani::any();
    let id = Identity { namespace: 31, slot: 0, generation: 1 };
    let slot = Slot { generation: 1, pointer, binding_epoch: 1,
        semantic: if bad_semantic { [9; 32] } else { M::CONTRACT },
        physical: if bad_physical { [9; 32] } else { M::physical_contract() },
        parent: Identity::NONE, state: if converting { CONVERTING } else { DETACHED } };
    let calls = Cell::new(0u8);
    let observed_start = Cell::new(0usize);
    let observed_end = Cell::new(0usize);
    let result = selected_bind::<M>(Ok(slot), id, |range| {
        calls.set(calls.get() + 1);
        observed_start.set(range.start);
        observed_end.set(range.end);
        contained
    });
    let end = pointer.checked_add(std::mem::size_of::<PhysicalModule<M>>());
    let aligned = pointer.is_multiple_of(std::mem::align_of::<PhysicalModule<M>>());
    let expected = if bad_semantic { Err(Error::WrongContract) }
        else if bad_physical { Err(Error::WrongPhysical) }
        else if converting { Err(Error::Borrowed) }
        else if end.is_none() || !aligned || !contained { Err(Error::WrongPhysical) }
        else { Ok(pointer) };
    assert!(result.as_ref().map(|r| r.pointer).map_err(|e| *e) == expected, "complete bind decision matches ordered source checks");
    let queried = !bad_semantic && !bad_physical && !converting && end.is_some() && aligned;
    assert!(calls.get() == u8::from(queried), "containment is reached only after contracts state overflow and alignment");
    assert!(!queried || (observed_start.get() == pointer && Some(observed_end.get()) == end), "containment receives exact typed extent");
    assert!((result.is_err() || result.as_ref().is_ok_and(|r| r.identity == id && r.binding_epoch == 1)), "accepted binding retains canonical identity and epoch");
    kani::cover!(bad_semantic && result.is_err(), "semantic refusal reached");
    kani::cover!(!bad_semantic && bad_physical && result.is_err(), "physical refusal reached");
    kani::cover!(!bad_semantic && !bad_physical && converting && result.is_err(), "converting refusal reached");
    kani::cover!(!bad_semantic && !bad_physical && !converting && end.is_none(), "extent overflow refusal reached");
    kani::cover!(!bad_semantic && !bad_physical && !converting && end.is_some() && !aligned, "alignment refusal reached");
    kani::cover!(queried && !contained, "range refusal reached");
    kani::cover!(result.is_ok(), "conditional nonowning binding reached");
}

#[kani::proof]
fn actual_bind_propagates_failed_lookup_before_containment() {
    let selected = kani::any::<u8>() % 3;
    let error = match selected { 0 => Error::WrongNamespace, 1 => Error::Stale, _ => Error::Poisoned };
    let calls = Cell::new(0usize);
    let result = selected_bind::<M>(Err(error), Identity::NONE, |_| { calls.set(calls.get()+1); true });
    assert!(matches!(result, Err(e) if e == error), "slot lookup refusal is propagated unchanged");
    assert!(calls.get() == 0, "failed lookup calls no physical containment primitive");
    kani::cover!(selected == 2, "poisoned lookup refusal reached");
}
