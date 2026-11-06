#[kani::proof]
#[kani::unwind(36)]
fn negative_source_binding_survives_conversion() {
    let (_directory, store) = fixture_store(31);
    scope::execute_write(&store, |scope| {
        let ticket = create(scope, 7);
        let old = ticket.reference();
        let next = scope.cx.fixture_convert(ticket, &OLD, &NEW, convert_data, no_children)?;
        assert!(scope.cx.resolve(old).is_ok(), "NEGATIVE_CONTROL_CONVERSION_OLD_BINDING");
        std::mem::forget(next);
        Ok(())
    }).unwrap();
}

#[kani::proof]
#[kani::unwind(36)]
fn negative_error_skips_target_retirement() {
    let (_directory, store) = fixture_store(31);
    let result: Result<()> = scope::execute_write(&store, |scope| {
        let ticket = create(scope, 7);
        let next = scope.cx.fixture_convert(ticket, &OLD, &NEW, convert_data, no_children)?;
        std::mem::forget(next);
        Err(Error::Conversion)
    });
    assert!(result == Err(Error::Conversion), "ordinary error result remains reachable");
    assert!(NEW_DROPS.get() == 0, "NEGATIVE_CONTROL_CONVERSION_ERR_ORPHAN");
}
