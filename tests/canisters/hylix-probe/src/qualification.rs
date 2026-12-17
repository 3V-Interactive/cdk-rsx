//! Deliberate failures belong outside root composition and production services.
#[cfg(all(target_family = "wasm", not(feature = "bulk-upgrade")))]
pub(crate) mod publication;

#[cfg(feature = "bulk-upgrade")]
thread_local! {
    // Diagnostic only: no heap backing or persisted application state.
    static BULK_INSTRUCTIONS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

pub(crate) fn bulk_instructions() -> u64 {
    #[cfg(feature = "bulk-upgrade")]
    {
        BULK_INSTRUCTIONS.get()
    }
    #[cfg(not(feature = "bulk-upgrade"))]
    {
        0
    }
}

pub(crate) fn clear() {
    #[cfg(feature = "bulk-upgrade")]
    BULK_INSTRUCTIONS.set(0);
}

#[cfg(all(feature = "bulk-upgrade", target_family = "wasm"))]
pub(crate) fn bulk_restore() {
    let start = cdk_rsx::api::performance_counter(0);
    crate::root::with(|app| app.records().compact());
    BULK_INSTRUCTIONS.set(cdk_rsx::api::performance_counter(0) - start);
    #[cfg(feature = "bulk-trap")]
    cdk_rsx::trap("intentional bulk conversion rollback");
}

pub(crate) fn trap_update() -> ! {
    crate::root::with(|app| {
        app.counter().change_and_remove()?;
        app.records().clear()
    });
    cdk_rsx::trap("intentional stable and attachment rollback");
}

pub(crate) fn retire_buffered_record() -> [u64; 2] {
    let (original, replacement) =
        crate::root::with(|app| app.records().retire_buffered_temporary());
    crate::root::with(|_| {
        let counts = [original.strong_count(), replacement.strong_count()];
        assert_eq!(counts, [1, 1]);
        assert_eq!(*original.read().read(), 0);
        assert_eq!(*replacement.read().read(), 73);
        cdk_rsx_collections::hylix::retire(original);
        cdk_rsx_collections::hylix::retire(replacement);
        Ok(counts)
    })
}

/// One accepted pair of edits followed by a second, fallible business decision.
/// A normal refusal preserves the first pair and the temporary owner's retirement.
#[cfg(not(feature = "bulk-upgrade"))]
pub(crate) fn publish(ceiling: u64, fail_flush: bool) -> Result<u64, u64> {
    let (result, (original, replacement)) = crate::root::with(|app| {
        app.counter().add(1)?;
        let value = app.counter().stats()?.value;
        app.records().replace(50, value.to_le_bytes().to_vec())?;
        let owners = app.records().retire_buffered_temporary()?;
        let result = if value + 2 > ceiling {
            Err(value)
        } else {
            app.counter().add(2)?;
            Ok(value + 2)
        };
        if fail_flush {
            #[cfg(target_family = "wasm")]
            publication::arm();
            #[cfg(not(target_family = "wasm"))]
            panic!("publication failure requires IC rollback");
        }
        Ok((result, owners))
    });
    assert!(!fail_flush, "did not reach a second dirty segment");
    crate::root::with(|_| {
        assert_eq!(
            [original.strong_count(), replacement.strong_count()],
            [1, 1]
        );
        cdk_rsx_collections::hylix::retire(original);
        cdk_rsx_collections::hylix::retire(replacement);
        Ok(())
    });
    result
}
#[cfg(feature = "trap-upgrade")]
pub(crate) fn trap_restore() -> ! {
    crate::root::with(|app| {
        app.counter().change_and_remove()?;
        app.records().clear()
    });
    cdk_rsx::trap("intentional stable conversion rollback");
}
